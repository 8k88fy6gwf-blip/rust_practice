/*
 * Parallel benchmark: odd-even transposition bubble sort vs merge sort.
 *
 * Readable mirror of sort_parallel.c: identical algorithms, constants, NEON
 * kernels, memory layout and benchmark behavior — only clang-formatted,
 * organized into documented sections, and annotated with small comments.
 *
 * Complexity is intentionally unchanged:
 *   - bubble: O(n^2) work, parallelized as odd-even transposition over chunks
 *   - merge:  O(n log n) work, chunk sorting + parallel merge-path merge tree
 *
 * Sections:
 *   1. Environment / affinity / timing helpers
 *   2. Parallel bubble sort: P=8 interleaved NEON odd-even kernel
 *   3. Parallel merge sort: sorting networks, bitonic merges, merge paths
 *   4. Persistent worker pool + balanced parallel merge tree
 *   5. File I/O and benchmark entry point (main)
 *
 * Compile: gcc -O3 -march=native -funroll-loops -pthread -Wall -Wextra \
 *          -o sort_parallel_readable sort_parallel_readable.c
 * Usage:   ./sort_parallel_readable [numbers.bin] [threads]
 */

#define _GNU_SOURCE
#include <errno.h>
#include <pthread.h>
#include <sched.h>
#include <stdint.h>
#include <stdatomic.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>
#include <unistd.h>
#ifdef __GLIBC__
#include <malloc.h>
#endif
#include <sys/mman.h>

#define MAX_THREADS 64      /* hard cap on worker threads / pool tasks */
#define MERGE_PAR_MIN 32768 /* retained constant (merge policy lives below) */

/* ==========================================================================
 * 1. Environment / affinity / timing helpers
 * ======================================================================== */

static int g_cpus[1024];
static int g_ncpus = 0;

/* Populate g_cpus/g_ncpus from the process CPU affinity mask; fall back to sysconf. */
static void init_cpu_list(void) {
    cpu_set_t set;
    CPU_ZERO(&set);
    if (sched_getaffinity(0, sizeof set, &set) == 0) {
        for (int i = 0; i < CPU_SETSIZE && g_ncpus < 1024; i++) {
            if (CPU_ISSET(i, &set))
                g_cpus[g_ncpus++] = i;
        }
    }
    if (g_ncpus == 0) {
        long n = sysconf(_SC_NPROCESSORS_ONLN);
        if (n < 1)
            n = 1;
        if (n > 1024)
            n = 1024;
        for (int i = 0; i < n; i++)
            g_cpus[i] = i;
        g_ncpus = (int)n;
    }
}

/* Pin the calling thread to CPU slot modulo g_ncpus. */
static void set_self_affinity_slot(int slot) {
    if (g_ncpus <= 0)
        return;
    cpu_set_t set;
    CPU_ZERO(&set);
    CPU_SET(g_cpus[slot % g_ncpus], &set);
    (void)pthread_setaffinity_np(pthread_self(), sizeof set, &set);
}

/* Pin a worker pthread to CPU slot modulo g_ncpus. */
static void set_thread_affinity_slot(pthread_t th, int slot) {
    if (g_ncpus <= 0)
        return;
    cpu_set_t set;
    CPU_ZERO(&set);
    CPU_SET(g_cpus[slot % g_ncpus], &set);
    (void)pthread_setaffinity_np(th, sizeof set, &set);
}

/* Restore the calling thread affinity mask to all discovered CPUs. */
static void reset_self_affinity(void) {
    if (g_ncpus <= 0)
        return;
    cpu_set_t set;
    CPU_ZERO(&set);
    for (int i = 0; i < g_ncpus; i++)
        CPU_SET(g_cpus[i], &set);
    (void)pthread_setaffinity_np(pthread_self(), sizeof set, &set);
}

/* Monotonic wall-clock time in seconds (CLOCK_MONOTONIC). */
static double now_seconds(void) {
    struct timespec ts;
    clock_gettime(CLOCK_MONOTONIC, &ts);
    return (double)ts.tv_sec + (double)ts.tv_nsec / 1e9;
}

/* Return 1 iff the array is nondecreasing (correctness check). */
static int is_sorted(const int32_t *a, size_t n) {
    for (size_t i = 1; i < n; i++) {
        if (a[i - 1] > a[i])
            return 0;
    }
    return 1;
}

/* ==========================================================================
 * 2. Parallel bubble sort: P=8 interleaved NEON odd-even kernel
 *    Each chunk is transposed into 8 streams so compare-exchanges become
 *    lane-wise NEON min/max operations; each chunk is then merged globally.
 * ======================================================================== */

/* Defined with the merge machinery below. */
static void merge_sorted_runs_parallel(int32_t *a, size_t n, int k, const size_t *bounds_in,
                                       int32_t *tmp);

#include <arm_neon.h>

/* Multi-stream odd-even transposition kernel.
 *
 * The chunk is laid out as P=8 interleaved streams: stream p holds elements at
 * positions p, p+8, p+16, ... grouped in 4-group SIMD vectors of int32.
 * A group of 8 consecutive elements is one lane across the 8 stream vectors;
 * one vector block stores 8 stream vectors = 4 groups = 32 elements, laid out
 * contiguously as [S0 lanes0..3][S1 lanes0..3]...[S7 lanes0..3].
 *
 * One odd-even cycle is:
 *   even phase: compare (2q,2q+1) inside every group, aligned lane-wise
 *   odd phase:  compare (2q+1,2q+2) inside group and the cross-group pair
 *               (S7 of group i, S0 of group i+1)
 * Only the boundary pair and the S0 alignment need a lane shift (vext), so
 * the shift cost is amortised over P=8 streams instead of 2. BK cycles are
 * fused in a software-pipelined streaming pass over memory.
 */
#define BP 8
#define BBK 2

/* Streaming P=8 odd-even transposition kernel: BBK cycles per memory pass.
 * Keeps BBK blocks + halo registers in flight so NEON min/max pipelines stay full. */
static __attribute__((noinline)) void
bubble_kernel_p8(int32_t *restrict base, size_t V, long passes) {
    const int32x4_t vmin = vdupq_n_s32(INT32_MIN);
/* AVEC(v, p): address of stream vector p inside vector block v.
 * Block layout is [S0 lanes0..3][S1 lanes0..3]...[S7 lanes0..3]. */
#define AVEC(v, p) (base + (((size_t)(v) * BP + (p)) * 4))
    for (long pass = 0; pass < passes; pass++) {
        int32x4_t EV[BBK][BP];
        int32x4_t Hp[BBK + 1];
        for (int c = 0; c < BBK; c++)
            for (int p = 0; p < BP; p++)
                EV[c][p] = vmin;
        for (int c = 0; c <= BBK; c++)
            Hp[c] = vmin;
/* DO_STEP(LD, ST, DO_STORE): advance the fused software pipeline by one block.
 *   LD       - block index to load from the transposed layout
 *   ST       - block index to store to (only when DO_STORE is true)
 *   DO_STORE - false while priming/handling the final partial block
 * EV/Hp carry vector state between steps so only boundary lanes need vextq. */
#define DO_STEP(LD, ST, DO_STORE)                                                   \
    do {                                                                            \
        /* Load one vector block (8 streams) for the even phase. */                 \
        int32x4_t in[BP];                                                           \
        _Pragma("GCC unroll 16")                                                    \
        for (int p = 0; p < BP; p++) {                                              \
            in[p] = vld1q_s32(AVEC((LD), p));                                       \
        }                                                                           \
                                                                                    \
        /* Even phase: compare aligned lane pairs (2q, 2q+1) inside a group. */     \
        int32x4_t new0[BP];                                                         \
        _Pragma("GCC unroll 16")                                                    \
        for (int q = 0; q < BP / 2; q++) {                                          \
            int32x4_t a = in[2 * q], b = in[2 * q + 1];                             \
            new0[2 * q] = vminq_s32(a, b);                                          \
            new0[2 * q + 1] = vmaxq_s32(a, b);                                      \
        }                                                                           \
                                                                                    \
        /* Shift vector pipeline: previous EV[0] becomes B, insert new block. */    \
        int32x4_t B[BP];                                                            \
        _Pragma("GCC unroll 16")                                                    \
        for (int p = 0; p < BP; p++) {                                              \
            B[p] = EV[0][p];                                                        \
            EV[0][p] = new0[p];                                                     \
        }                                                                           \
        int32x4_t ne = new0[0];                                                     \
                                                                                    \
        /* Remaining fused cycles propagate across the BBK-stage pipeline. */       \
        _Pragma("GCC unroll 8")                                                     \
        for (int c = 1; c <= BBK; c++) {                                            \
            /* Odd phase inside a group. */                                         \
            int32x4_t C[BP];                                                        \
            _Pragma("GCC unroll 16")                                                \
            for (int q = 1; q + 1 <= BP - 2; q += 2) {                              \
                C[q] = vminq_s32(B[q], B[q + 1]);                                   \
                C[q + 1] = vmaxq_s32(B[q], B[q + 1]);                               \
            }                                                                       \
                                                                                    \
            /* Cross-group boundary pair (S7 of group i, S0 of group i+1). */      \
            int32x4_t shL = vextq_s32(B[0], ne, 1);                                 \
            C[BP - 1] = vminq_s32(B[BP - 1], shL);                                  \
            int32x4_t H0new = vmaxq_s32(B[BP - 1], shL);                            \
            if (c < BBK) {                                                          \
                int32x4_t Ec = vextq_s32(Hp[c], H0new, 3);                          \
                Hp[c] = H0new;                                                      \
                int32x4_t nb[BP];                                                   \
                {                                                                   \
                    int32x4_t a = Ec, b = C[1];                                     \
                    nb[0] = vminq_s32(a, b);                                        \
                    nb[1] = vmaxq_s32(a, b);                                        \
                }                                                                   \
                _Pragma("GCC unroll 16")                                            \
                for (int q = 2; q + 1 <= BP - 1; q += 2) {                          \
                    nb[q] = vminq_s32(C[q], C[q + 1]);                              \
                    nb[q + 1] = vmaxq_s32(C[q], C[q + 1]);                          \
                }                                                                   \
                int32x4_t Bn[BP];                                                   \
                _Pragma("GCC unroll 16")                                            \
                for (int p = 0; p < BP; p++) {                                      \
                    Bn[p] = EV[c][p];                                               \
                    EV[c][p] = nb[p];                                               \
                    B[p] = Bn[p];                                                   \
                }                                                                   \
                ne = nb[0];                                                         \
            } else {                                                                \
                int32x4_t out0 = vextq_s32(Hp[BBK], H0new, 3);                      \
                Hp[BBK] = H0new;                                                    \
                if (DO_STORE) {                                                     \
                    vst1q_s32(AVEC((ST), 0), out0);                                 \
                    _Pragma("GCC unroll 16")                                        \
                    for (int p = 1; p < BP; p++) {                                  \
                        vst1q_s32(AVEC((ST), p), C[p]);                             \
                    }                                                               \
                }                                                                   \
            }                                                                       \
        }                                                                           \
    } while (0)
        /* Prime the software pipeline without storing. */
        for (int n = 0; n < BBK; n++)
            DO_STEP(n, 0, 0);
        /* Stream through all blocks, storing each finished block. */
        _Pragma("GCC unroll 8")
        for (size_t i = 0; i < V; i++)
            DO_STEP((int)(i + BBK), (int)i, 1);
#undef DO_STEP
    }
#undef AVEC
}

/* Scatter a chunk into padded P=8 blocks, run the kernel, then gather values back. */
static void bubble_sort_p8_chunk(int32_t *src, size_t len, int32_t *base) {
    if (len < 2)
        return;
    size_t G = (len + BP - 1) / BP;
    if (G < 4)
        G = 4;
    size_t V = (G + 3) / 4;
    size_t blocks = V + BBK + 4;
    size_t totints = blocks * BP * 4;
    /* Fill with INT32_MAX so padded lanes sort to the end. */
    for (size_t i = 0; i < totints; i++)
        base[i] = INT32_MAX;
    /* Scatter source elements into the transposed [block][stream][lane] layout. */
    size_t pos = 0;
    for (size_t v = 0; v < V && pos < len; v++) {
        int32_t *blk = base + v * (BP * 4);
        for (int l = 0; l < 4; l++) {
            size_t bp = v * (BP * 4) + (size_t)l * BP;
            if (bp >= len)
                break;
            for (int p = 0; p < BP; p++) {
                size_t q = bp + (size_t)p;
                blk[p * 4 + l] = (q < len) ? src[q] : INT32_MAX;
            }
            pos = bp + BP;
        }
    }
    long cyc = (long)((len + 1) / 2);
    long passes = (cyc + BBK - 1) / BBK;
    if (passes < 1)
        passes = 1;
    bubble_kernel_p8(base, V, passes);
    /* Gather sorted values back into the original contiguous order. */
    for (size_t v = 0; v < V; v++) {
        int32_t *blk = base + v * (BP * 4);
        size_t vbase = v * (BP * 4);
        if (vbase >= len)
            break;
        for (int l = 0; l < 4; l++) {
            size_t bp = vbase + (size_t)l * BP;
            if (bp >= len)
                break;
            for (int p = 0; p < BP; p++) {
                size_t q = bp + (size_t)p;
                if (q < len)
                    src[q] = blk[p * 4 + l];
            }
        }
    }
}

/*
 * Parallel bubble sort:
 *   1. Split into T chunks and bubble-sort each chunk on its own thread
 *      (odd-even transposition, O((n/T)^2) comparisons each, O(n^2/T) total).
 *   2. Merge the T sorted runs in parallel.
 */

/* Forward declarations for the persistent worker pool (defined below). */
/* One work item executed by the persistent pool.
 * type: 0 = merge, 1 = copy/keep odd run, 2 = sort chunk, 3 = bubble chunk. */
typedef struct {
    int type; /* 0 = merge, 1 = copy, 2 = chunk sort, 3 = bubble chunk */
    const int32_t *src;
    int32_t *dst;
    size_t a0, a1, b0, b1, out0;
    int32_t *be, *bo;
} pool_task_t;

#define MAX_POOL_TASKS (MAX_THREADS + 4)

/* Task queue and chunk-sort pointers shared by all pool participants.
 * ntasks is written before the epoch Release bump; workers read after Acquire. */
typedef struct {
    pool_task_t tasks[MAX_POOL_TASKS];
    int ntasks;
    int nworkers;
    _Atomic int epoch;
    _Atomic int next_task;
    _Atomic int completed;
    _Atomic int stop;
    _Atomic int ready;
    int32_t *chunk_a;
    int32_t *chunk_scratch;
    int32_t *chunk_out;
} thread_pool_t;

static thread_pool_t g_pool;
static void pool_ensure(int nworkers);
static void pool_submit(thread_pool_t *p, int ntasks);

/* Parallel bubble sort: mmap aligned chunk buffers, sort chunks via pool, merge runs. */
static void bubble_sort_parallel(int32_t *a, size_t n, int nthreads) {
    if (n < 2)
        return;
    if (nthreads < 1)
        nthreads = 1;
    if (nthreads > MAX_THREADS)
        nthreads = MAX_THREADS;
    int k = nthreads;
    if ((size_t)k > n)
        k = (int)n;

    size_t bounds[MAX_THREADS + 1];
    /* Equal-sized chunks; each gets its own aligned mmap'd transposition buffer. */
    for (int i = 0; i <= k; i++)
        bounds[i] = n * (size_t)i / (size_t)k;

    void *maps[MAX_THREADS];
    size_t maplen[MAX_THREADS];
    pool_ensure(k - 1);
    set_self_affinity_slot(0);
    thread_pool_t *pool = &g_pool;
    for (int i = 0; i < k; i++) {
        size_t len = bounds[i + 1] - bounds[i];
        size_t G = (len + BP - 1) / BP;
        if (G < 4)
            G = 4;
        size_t V = (G + 3) / 4;
        size_t blocks = V + BBK + 4;
        size_t ints = blocks * BP * 4;
        size_t bytes = ints * sizeof(int32_t) + 64;
        bytes = (bytes + 4095) & ~(size_t)4095;
        void *mp = mmap(NULL, bytes, PROT_READ | PROT_WRITE, MAP_PRIVATE | MAP_ANONYMOUS, -1, 0);
        if (mp == MAP_FAILED) {
            fprintf(stderr, "out of memory\n");
            exit(EXIT_FAILURE);
        }
        maps[i] = mp;
        maplen[i] = bytes;
        uintptr_t base = ((uintptr_t)mp + 63) & ~(uintptr_t)63;
        int32_t *Eb = (int32_t *)base;
        pool_task_t *tk = &pool->tasks[i];
        tk->type = 3;
        tk->src = a + bounds[i];
        tk->dst = NULL;
        tk->a0 = len;
        tk->a1 = 0;
        tk->be = Eb;
        tk->bo = NULL;
        tk->b0 = tk->b1 = tk->out0 = 0;
    }
    /* Sort all chunks in parallel, then merge the k sorted runs. */
    pool_submit(pool, k);

    int32_t *tmp = malloc(n * sizeof(int32_t));
    if (!tmp) {
        fprintf(stderr, "out of memory\n");
        exit(EXIT_FAILURE);
    }
    merge_sorted_runs_parallel(a, n, k, bounds, tmp);
    free(tmp);
    for (int i = 0; i < k; i++)
        munmap(maps[i], maplen[i]);
}

/* ==========================================================================
 * 3. Parallel merge sort: sorting networks, bitonic merges, merge paths
 *    Small bases -> SIMD sorting networks; medium/large merges -> bitonic
 *    vector networks and interleaved scalar merges split by merge paths.
 * ======================================================================== */

#define MERGE_INSERTION_RUN 16

/* Insertion sort for leftover tails shorter than one 16-element base run. */
static void insertion_sort(int32_t *a, size_t lo, size_t hi) {
    for (size_t i = lo + 1; i < hi; i++) {
        int32_t v = a[i];
        size_t j = i;
        while (j > lo && a[j - 1] > v) {
            a[j] = a[j - 1];
            j--;
        }
        a[j] = v;
    }
}

/* Branchless NEON sorting network for 8 int32 values (base runs). */
/* Lane-selection masks and table-permute indices for the 4-lane networks. */
static const uint32x4_t NET_M_ALT = {0, 0xffffffffu, 0, 0xffffffffu};
static const uint32x4_t NET_M_HI2 = {0, 0, 0xffffffffu, 0xffffffffu};
static const uint32x4_t NET_M_L1 = {0, 0xffffffffu, 0, 0};
static const uint8x16_t NET_IDX_0213 = {0, 1, 2, 3, 8, 9, 10, 11, 4, 5, 6, 7, 12, 13, 14, 15};

/* Sort four i32 lanes ascending (two compare-exchange stages + table permute). */
static inline int32x4_t sort4_asc(int32x4_t v) {
    int32x4_t t = vrev64q_s32(v);
    int32x4_t mn = vminq_s32(v, t);
    int32x4_t mx = vmaxq_s32(v, t);
    v = vbslq_s32(NET_M_ALT, mx, mn);
    t = vextq_s32(v, v, 2);
    mn = vminq_s32(v, t);
    mx = vmaxq_s32(v, t);
    v = vbslq_s32(NET_M_HI2, mx, mn);
    t = vreinterpretq_s32_u8(vqtbl1q_u8(vreinterpretq_u8_s32(v), NET_IDX_0213));
    mn = vminq_s32(v, t);
    mx = vmaxq_s32(v, t);
    v = vbslq_s32(NET_M_L1, mn, mx);
    return v;
}

/* Bitonic-merge a 4-lane vector into ascending order. */
static inline void bitonic_merge4_asc(int32x4_t *p) {
    int32x4_t v = *p;
    int32x4_t t = vextq_s32(v, v, 2);
    int32x4_t mn = vminq_s32(v, t);
    int32x4_t mx = vmaxq_s32(v, t);
    v = vbslq_s32(NET_M_HI2, mx, mn);
    t = vrev64q_s32(v);
    mn = vminq_s32(v, t);
    mx = vmaxq_s32(v, t);
    v = vbslq_s32(NET_M_ALT, mx, mn);
    *p = v;
}

static const uint8x16_t BM4_IDX_LO = {0, 1, 2, 3, 16, 17, 18, 19, 8, 9, 10, 11, 24, 25, 26, 27};
static const uint8x16_t BM4_IDX_HI = {4, 5, 6, 7, 20, 21, 22, 23, 12, 13, 14, 15, 28, 29, 30, 31};
/* Bitonic-merge two 4-lane vectors (8 values) into a sorted pair. */
static inline void bitonic_merge4_pair_asc(int32x4_t *pa, int32x4_t *pb) {
    int32x4_t a = *pa;
    int32x4_t b = *pb;
    uint64x2_t ad = vreinterpretq_u64_s32(a), bd = vreinterpretq_u64_s32(b);
    int32x4_t p = vreinterpretq_s32_u64(vtrn1q_u64(ad, bd));
    int32x4_t q = vreinterpretq_s32_u64(vtrn2q_u64(ad, bd));
    int32x4_t mn = vminq_s32(p, q);
    int32x4_t mx = vmaxq_s32(p, q);
    int32x4_t pp = vuzp1q_s32(mn, mx);
    int32x4_t qq = vuzp2q_s32(mn, mx);
    mn = vminq_s32(pp, qq);
    mx = vmaxq_s32(pp, qq);
    uint8x16x2_t tv;
    tv.val[0] = vreinterpretq_u8_s32(mn);
    tv.val[1] = vreinterpretq_u8_s32(mx);
    *pa = vreinterpretq_s32_u8(vqtbl2q_u8(tv, BM4_IDX_LO));
    *pb = vreinterpretq_s32_u8(vqtbl2q_u8(tv, BM4_IDX_HI));
}

/* Sort 8 values held as two 4-lane vectors using SIMD compare-exchanges. */
static inline void sort4_pair_asc(int32x4_t *pa, int32x4_t *pb) {
    int32x4_t a = *pa;
    int32x4_t b = *pb;
    int32x4_t pp = vuzp1q_s32(a, b);
    int32x4_t qq = vuzp2q_s32(a, b);
    int32x4_t mn = vminq_s32(pp, qq);
    int32x4_t mx = vmaxq_s32(pp, qq);
    a = vzip1q_s32(mn, mx);
    b = vzip2q_s32(mn, mx);
    uint64x2_t ad = vreinterpretq_u64_s32(a), bd = vreinterpretq_u64_s32(b);
    pp = vreinterpretq_s32_u64(vtrn1q_u64(ad, bd));
    qq = vreinterpretq_s32_u64(vtrn2q_u64(ad, bd));
    mn = vminq_s32(pp, qq);
    mx = vmaxq_s32(pp, qq);
    uint64x2_t mnd = vreinterpretq_u64_s32(mn), mxd = vreinterpretq_u64_s32(mx);
    a = vreinterpretq_s32_u64(vtrn1q_u64(mnd, mxd));
    b = vreinterpretq_s32_u64(vtrn2q_u64(mnd, mxd));
    int32x4_t ta = vreinterpretq_s32_u8(vqtbl1q_u8(vreinterpretq_u8_s32(a), NET_IDX_0213));
    mn = vminq_s32(a, ta);
    mx = vmaxq_s32(a, ta);
    *pa = vbslq_s32(NET_M_L1, mn, mx);
    int32x4_t tb = vreinterpretq_s32_u8(vqtbl1q_u8(vreinterpretq_u8_s32(b), NET_IDX_0213));
    mn = vminq_s32(b, tb);
    mx = vmaxq_s32(b, tb);
    *pb = vbslq_s32(NET_M_L1, mn, mx);
}

/* 8-element scalar sorting network (dst may equal src). */
static inline void sort8_network_to(int32_t *dst, const int32_t *p) {
    int v0 = p[0];
    int v1 = p[1];
    int v2 = p[2];
    int v3 = p[3];
    int v4 = p[4];
    int v5 = p[5];
    int v6 = p[6];
    int v7 = p[7];
/* Branchless scalar compare-exchange: smaller in X, larger in Y. */
#define CS(X, Y)                                                                                   \
    do {                                                                                           \
        int _a = (X), _b = (Y);                                                                    \
        (X) = _a < _b ? _a : _b;                                                                   \
        (Y) = _a < _b ? _b : _a;                                                                   \
    } while (0)
    CS(v0, v1);
    CS(v2, v3);
    CS(v4, v5);
    CS(v6, v7);
    CS(v0, v2);
    CS(v1, v3);
    CS(v4, v6);
    CS(v5, v7);
    CS(v1, v2);
    CS(v5, v6);
    CS(v0, v4);
    CS(v1, v5);
    CS(v2, v6);
    CS(v3, v7);
    CS(v2, v4);
    CS(v3, v5);
    CS(v1, v2);
    CS(v3, v4);
    CS(v5, v6);
#undef CS
    dst[0] = v0;
    dst[1] = v1;
    dst[2] = v2;
    dst[3] = v3;
    dst[4] = v4;
    dst[5] = v5;
    dst[6] = v6;
    dst[7] = v7;
}

/* In-place wrapper for the 8-element sorting network. */
static inline void sort8_network(int32_t *p) {
    sort8_network_to(p, p);
}

/* 16-element sorting network: two 8-element halves then cross exchanges. */
static inline void sort16_network_to(int32_t *dst, const int32_t *p) {
    int32_t v[16];
    for (int i = 0; i < 16; i++)
        v[i] = p[i];
/* 16-element network compare-exchange macro (operates on local array v[16]). */
#define CS16(X, Y)                                                                                 \
    do {                                                                                           \
        int32_t _a = (X), _b = (Y);                                                                \
        (X) = _a < _b ? _a : _b;                                                                   \
        (Y) = _a < _b ? _b : _a;                                                                   \
    } while (0)
    CS16(v[0], v[1]);
    CS16(v[2], v[3]);
    CS16(v[0], v[2]);
    CS16(v[1], v[3]);
    CS16(v[1], v[2]);
    CS16(v[4], v[5]);
    CS16(v[6], v[7]);
    CS16(v[4], v[6]);
    CS16(v[5], v[7]);
    CS16(v[5], v[6]);
    CS16(v[0], v[4]);
    CS16(v[2], v[6]);
    CS16(v[2], v[4]);
    CS16(v[1], v[5]);
    CS16(v[3], v[7]);
    CS16(v[3], v[5]);
    CS16(v[1], v[2]);
    CS16(v[3], v[4]);
    CS16(v[5], v[6]);
    CS16(v[8], v[9]);
    CS16(v[10], v[11]);
    CS16(v[8], v[10]);
    CS16(v[9], v[11]);
    CS16(v[9], v[10]);
    CS16(v[12], v[13]);
    CS16(v[14], v[15]);
    CS16(v[12], v[14]);
    CS16(v[13], v[15]);
    CS16(v[13], v[14]);
    CS16(v[8], v[12]);
    CS16(v[10], v[14]);
    CS16(v[10], v[12]);
    CS16(v[9], v[13]);
    CS16(v[11], v[15]);
    CS16(v[11], v[13]);
    CS16(v[9], v[10]);
    CS16(v[11], v[12]);
    CS16(v[13], v[14]);
    CS16(v[0], v[8]);
    CS16(v[4], v[12]);
    CS16(v[4], v[8]);
    CS16(v[2], v[10]);
    CS16(v[6], v[14]);
    CS16(v[6], v[10]);
    CS16(v[2], v[4]);
    CS16(v[6], v[8]);
    CS16(v[10], v[12]);
    CS16(v[1], v[9]);
    CS16(v[5], v[13]);
    CS16(v[5], v[9]);
    CS16(v[3], v[11]);
    CS16(v[7], v[15]);
    CS16(v[7], v[11]);
    CS16(v[3], v[5]);
    CS16(v[7], v[9]);
    CS16(v[11], v[13]);
    CS16(v[1], v[2]);
    CS16(v[3], v[4]);
    CS16(v[5], v[6]);
    CS16(v[7], v[8]);
    CS16(v[9], v[10]);
    CS16(v[11], v[12]);
    CS16(v[13], v[14]);
#undef CS16
    for (int i = 0; i < 16; i++)
        dst[i] = v[i];
}

/* Reverse the four i32 lanes in a vector. */
static inline int32x4_t rev4_lanes(int32x4_t v) {
    v = vrev64q_s32(v);
    return vextq_s32(v, v, 2);
}

/* Bitonic-merge four 4-lane vectors (16 values) into ascending order. */
static inline void bitonic_merge16_regs(int32x4_t *v0, int32x4_t *v1, int32x4_t *v2,
                                        int32x4_t *v3) {
    int32x4_t a = *v0;
    int32x4_t b = *v1;
    int32x4_t c = *v2;
    int32x4_t d = *v3;
    int32x4_t t0 = vminq_s32(a, c);
    int32x4_t t2 = vmaxq_s32(a, c);
    int32x4_t t1 = vminq_s32(b, d);
    int32x4_t t3 = vmaxq_s32(b, d);
    int32x4_t u0 = vminq_s32(t0, t1);
    int32x4_t u1 = vmaxq_s32(t0, t1);
    int32x4_t u2 = vminq_s32(t2, t3);
    int32x4_t u3 = vmaxq_s32(t2, t3);
    bitonic_merge4_pair_asc(&u0, &u1);
    bitonic_merge4_pair_asc(&u2, &u3);
    *v0 = u0;
    *v1 = u1;
    *v2 = u2;
    *v3 = u3;
}

/* Merge two sorted 8-element runs into a sorted 16-element block. */
static inline void merge16_vec(int32_t *dst, const int32_t *a, const int32_t *b) {
    int32x4_t a0 = vld1q_s32(a);
    int32x4_t a1 = vld1q_s32(a + 4);
    int32x4_t b0 = vld1q_s32(b);
    int32x4_t b1 = vld1q_s32(b + 4);
    int32x4_t rb0 = rev4_lanes(b1);
    int32x4_t rb1 = rev4_lanes(b0);
    int32x4_t l0 = vminq_s32(a0, rb0);
    int32x4_t h0 = vmaxq_s32(a0, rb0);
    int32x4_t l1 = vminq_s32(a1, rb1);
    int32x4_t h1 = vmaxq_s32(a1, rb1);
    int32x4_t t0 = vminq_s32(l0, l1);
    int32x4_t t1 = vmaxq_s32(l0, l1);
    bitonic_merge4_pair_asc(&t0, &t1);
    int32x4_t u0 = vminq_s32(h0, h1);
    int32x4_t u1 = vmaxq_s32(h0, h1);
    bitonic_merge4_pair_asc(&u0, &u1);
    vst1q_s32(dst, t0);
    vst1q_s32(dst + 4, t1);
    vst1q_s32(dst + 8, u0);
    vst1q_s32(dst + 12, u1);
}

/* Merge two sorted 16-element runs into a sorted 32-element block. */
static inline void merge32_vec(int32_t *dst, const int32_t *a, const int32_t *b) {
    int32x4_t a0 = vld1q_s32(a);
    int32x4_t a1 = vld1q_s32(a + 4);
    int32x4_t a2 = vld1q_s32(a + 8);
    int32x4_t a3 = vld1q_s32(a + 12);
    int32x4_t b0 = vld1q_s32(b);
    int32x4_t b1 = vld1q_s32(b + 4);
    int32x4_t b2 = vld1q_s32(b + 8);
    int32x4_t b3 = vld1q_s32(b + 12);
    int32x4_t rb0 = rev4_lanes(b3);
    int32x4_t rb1 = rev4_lanes(b2);
    int32x4_t rb2 = rev4_lanes(b1);
    int32x4_t rb3 = rev4_lanes(b0);
    int32x4_t l0 = vminq_s32(a0, rb0);
    int32x4_t h0 = vmaxq_s32(a0, rb0);
    int32x4_t l1 = vminq_s32(a1, rb1);
    int32x4_t h1 = vmaxq_s32(a1, rb1);
    int32x4_t l2 = vminq_s32(a2, rb2);
    int32x4_t h2 = vmaxq_s32(a2, rb2);
    int32x4_t l3 = vminq_s32(a3, rb3);
    int32x4_t h3 = vmaxq_s32(a3, rb3);
    bitonic_merge16_regs(&l0, &l1, &l2, &l3);
    bitonic_merge16_regs(&h0, &h1, &h2, &h3);
    vst1q_s32(dst, l0);
    vst1q_s32(dst + 4, l1);
    vst1q_s32(dst + 8, l2);
    vst1q_s32(dst + 12, l3);
    vst1q_s32(dst + 16, h0);
    vst1q_s32(dst + 20, h1);
    vst1q_s32(dst + 24, h2);
    vst1q_s32(dst + 28, h3);
}

/* Compare-exchange two 4-lane vectors: a gets lane-wise min, b gets max. */
#define CMPXCHG_V(a, b)                                                                            \
    do {                                                                                           \
        int32x4_t _lo = vminq_s32(a, b);                                                           \
        b = vmaxq_s32(a, b);                                                                       \
        a = _lo;                                                                                   \
    } while (0)

/* 32-element bitonic merge (eight 4-lane vectors): compare-exchange stages
 * followed by four pair merges. */
#define BITONIC_MERGE32(v0, v1, v2, v3, v4, v5, v6, v7)                                            \
    do {                                                                                           \
        CMPXCHG_V(v0, v4);                                                                         \
        CMPXCHG_V(v1, v5);                                                                         \
        CMPXCHG_V(v2, v6);                                                                         \
        CMPXCHG_V(v3, v7);                                                                         \
        CMPXCHG_V(v0, v2);                                                                         \
        CMPXCHG_V(v1, v3);                                                                         \
        CMPXCHG_V(v4, v6);                                                                         \
        CMPXCHG_V(v5, v7);                                                                         \
        CMPXCHG_V(v0, v1);                                                                         \
        CMPXCHG_V(v2, v3);                                                                         \
        CMPXCHG_V(v4, v5);                                                                         \
        CMPXCHG_V(v6, v7);                                                                         \
        bitonic_merge4_pair_asc(&v0, &v1);                                                         \
        bitonic_merge4_pair_asc(&v2, &v3);                                                         \
        bitonic_merge4_pair_asc(&v4, &v5);                                                         \
        bitonic_merge4_pair_asc(&v6, &v7);                                                         \
    } while (0)

/* Bitonic merge of two sorted 32-element runs into a sorted 64-element block. */
static __attribute__((aligned(64))) inline void merge64_vec(int32_t *dst, const int32_t *a,
                                                            const int32_t *b) {
    int32x4_t a0 = vld1q_s32(a);
    int32x4_t a1 = vld1q_s32(a + 4);
    int32x4_t a2 = vld1q_s32(a + 8);
    int32x4_t a3 = vld1q_s32(a + 12);
    int32x4_t a4 = vld1q_s32(a + 16);
    int32x4_t a5 = vld1q_s32(a + 20);
    int32x4_t a6 = vld1q_s32(a + 24);
    int32x4_t a7 = vld1q_s32(a + 28);
    int32x4_t b0 = rev4_lanes(vld1q_s32(b + 28));
    int32x4_t b1 = rev4_lanes(vld1q_s32(b + 24));
    int32x4_t b2 = rev4_lanes(vld1q_s32(b + 20));
    int32x4_t b3 = rev4_lanes(vld1q_s32(b + 16));
    int32x4_t b4 = rev4_lanes(vld1q_s32(b + 12));
    int32x4_t b5 = rev4_lanes(vld1q_s32(b + 8));
    int32x4_t b6 = rev4_lanes(vld1q_s32(b + 4));
    int32x4_t b7 = rev4_lanes(vld1q_s32(b + 0));
    int32x4_t l0 = vminq_s32(a0, b0);
    int32x4_t h0 = vmaxq_s32(a0, b0);
    int32x4_t l1 = vminq_s32(a1, b1);
    int32x4_t h1 = vmaxq_s32(a1, b1);
    int32x4_t l2 = vminq_s32(a2, b2);
    int32x4_t h2 = vmaxq_s32(a2, b2);
    int32x4_t l3 = vminq_s32(a3, b3);
    int32x4_t h3 = vmaxq_s32(a3, b3);
    int32x4_t l4 = vminq_s32(a4, b4);
    int32x4_t h4 = vmaxq_s32(a4, b4);
    int32x4_t l5 = vminq_s32(a5, b5);
    int32x4_t h5 = vmaxq_s32(a5, b5);
    int32x4_t l6 = vminq_s32(a6, b6);
    int32x4_t h6 = vmaxq_s32(a6, b6);
    int32x4_t l7 = vminq_s32(a7, b7);
    int32x4_t h7 = vmaxq_s32(a7, b7);
    BITONIC_MERGE32(l0, l1, l2, l3, l4, l5, l6, l7);
    vst1q_s32(dst, l0);
    vst1q_s32(dst + 4, l1);
    vst1q_s32(dst + 8, l2);
    vst1q_s32(dst + 12, l3);
    vst1q_s32(dst + 16, l4);
    vst1q_s32(dst + 20, l5);
    vst1q_s32(dst + 24, l6);
    vst1q_s32(dst + 28, l7);
    BITONIC_MERGE32(h0, h1, h2, h3, h4, h5, h6, h7);
    vst1q_s32(dst + 32, h0);
    vst1q_s32(dst + 36, h1);
    vst1q_s32(dst + 40, h2);
    vst1q_s32(dst + 44, h3);
    vst1q_s32(dst + 48, h4);
    vst1q_s32(dst + 52, h5);
    vst1q_s32(dst + 56, h6);
    vst1q_s32(dst + 60, h7);
}

/* Bitonic merge of a 64-element bitonic sequence held in p[0..63], in place. */
static __attribute__((aligned(64))) inline void bitonic_merge64_inplace(int32_t *p) {
    int32x4_t v0 = vld1q_s32(p + 0);
    int32x4_t v1 = vld1q_s32(p + 4);
    int32x4_t v2 = vld1q_s32(p + 8);
    int32x4_t v3 = vld1q_s32(p + 12);
    int32x4_t v4 = vld1q_s32(p + 16);
    int32x4_t v5 = vld1q_s32(p + 20);
    int32x4_t v6 = vld1q_s32(p + 24);
    int32x4_t v7 = vld1q_s32(p + 28);
    int32x4_t v8 = vld1q_s32(p + 32);
    int32x4_t v9 = vld1q_s32(p + 36);
    int32x4_t v10 = vld1q_s32(p + 40);
    int32x4_t v11 = vld1q_s32(p + 44);
    int32x4_t v12 = vld1q_s32(p + 48);
    int32x4_t v13 = vld1q_s32(p + 52);
    int32x4_t v14 = vld1q_s32(p + 56);
    int32x4_t v15 = vld1q_s32(p + 60);
    CMPXCHG_V(v0, v8);
    CMPXCHG_V(v1, v9);
    CMPXCHG_V(v2, v10);
    CMPXCHG_V(v3, v11);
    CMPXCHG_V(v4, v12);
    CMPXCHG_V(v5, v13);
    CMPXCHG_V(v6, v14);
    CMPXCHG_V(v7, v15);
    BITONIC_MERGE32(v0, v1, v2, v3, v4, v5, v6, v7);
    BITONIC_MERGE32(v8, v9, v10, v11, v12, v13, v14, v15);
    vst1q_s32(p + 0, v0);
    vst1q_s32(p + 4, v1);
    vst1q_s32(p + 8, v2);
    vst1q_s32(p + 12, v3);
    vst1q_s32(p + 16, v4);
    vst1q_s32(p + 20, v5);
    vst1q_s32(p + 24, v6);
    vst1q_s32(p + 28, v7);
    vst1q_s32(p + 32, v8);
    vst1q_s32(p + 36, v9);
    vst1q_s32(p + 40, v10);
    vst1q_s32(p + 44, v11);
    vst1q_s32(p + 48, v12);
    vst1q_s32(p + 52, v13);
    vst1q_s32(p + 56, v14);
    vst1q_s32(p + 60, v15);
}

/* Bitonic merge of two sorted 64-element runs into a sorted 128-element block. */
static inline void merge128_vec(int32_t *dst, const int32_t *a, const int32_t *b) {
    for (int i = 0; i < 16; i++) {
        int32x4_t av = vld1q_s32(a + 4 * i);
        int32x4_t bv = rev4_lanes(vld1q_s32(b + 4 * (15 - i)));
        vst1q_s32(dst + 4 * i, vminq_s32(av, bv));
        vst1q_s32(dst + 64 + 4 * i, vmaxq_s32(av, bv));
    }
    bitonic_merge64_inplace(dst);
    bitonic_merge64_inplace(dst + 64);
}

/* Bitonic merge of two sorted 128-element runs into a sorted 256-element block. */
static inline void merge256_vec(int32_t *dst, const int32_t *a, const int32_t *b) {
    for (int i = 0; i < 32; i++) {
        int32x4_t av = vld1q_s32(a + 4 * i);
        int32x4_t bv = rev4_lanes(vld1q_s32(b + 4 * (31 - i)));
        vst1q_s32(dst + 4 * i, vminq_s32(av, bv));
        vst1q_s32(dst + 128 + 4 * i, vmaxq_s32(av, bv));
    }
    for (int half = 0; half < 2; half++) {
        int32_t *p = dst + 128 * half;
        for (int i = 0; i < 16; i++) {
            int32x4_t va = vld1q_s32(p + 4 * i);
            int32x4_t vb = vld1q_s32(p + 64 + 4 * i);
            vst1q_s32(p + 4 * i, vminq_s32(va, vb));
            vst1q_s32(p + 64 + 4 * i, vmaxq_s32(va, vb));
        }
        bitonic_merge64_inplace(p);
        bitonic_merge64_inplace(p + 64);
    }
}
#undef BITONIC_MERGE32
#undef CMPXCHG_V

/* Bitonic-merge a bitonic array of n (multiple of 64) in place. */
static inline void bitonic_merge_n_inplace(int32_t *p, size_t n) {
    for (size_t dist = n >> 1; dist >= 64; dist >>= 1) {
        for (size_t base = 0; base < n; base += 2 * dist) {
            for (size_t i = 0; i < dist; i += 4) {
                int32x4_t va = vld1q_s32(p + base + i);
                int32x4_t vb = vld1q_s32(p + base + dist + i);
                vst1q_s32(p + base + i, vminq_s32(va, vb));
                vst1q_s32(p + base + dist + i, vmaxq_s32(va, vb));
            }
        }
    }
    for (size_t b = 0; b < n; b += 64)
        bitonic_merge64_inplace(p + b);
}

/* Merge two sorted runs of length L (multiple of 64) via bitonic stages. */
static inline void merge_vec_n(int32_t *dst, const int32_t *a, const int32_t *b, size_t L) {
    for (size_t i = 0; i < L; i += 4) {
        int32x4_t av = vld1q_s32(a + i);
        int32x4_t bv = rev4_lanes(vld1q_s32(b + L - 4 - i));
        vst1q_s32(dst + i, vminq_s32(av, bv));
        vst1q_s32(dst + L + i, vmaxq_s32(av, bv));
    }
    bitonic_merge_n_inplace(dst, L);
    bitonic_merge_n_inplace(dst + L, L);
}

/* Branchless merge of src[a0..a1) and src[b0..b1) into dst[out0..).
 * For larger merges the output is split via merge path into 2 or 4 equal
 * sub-merges whose independent pointer chains are interleaved, hiding the
 * load-to-use latency that otherwise serialises a scalar merge. */
static inline void merge_range_seq(const int32_t *src, int32_t *dst, size_t a0, size_t a1,
                                   size_t b0, size_t b1, size_t out0) {
    size_t i = a0;
    size_t j = b0;
    size_t k = out0;
    while (i < a1 && j < b1) {
        int take_a = src[i] <= src[j];
        dst[k++] = take_a ? src[i] : src[j];
        i += (size_t)take_a;
        j += (size_t)!take_a;
    }
    while (i < a1)
        dst[k++] = src[i++];
    while (j < b1)
        dst[k++] = src[j++];
}

/* Binary-search the merge path: split first left_total outputs between A and B. */
static inline void merge_path_find(const int32_t *src, size_t a0, size_t a1, size_t b0, size_t b1,
                                   size_t left_total, size_t *xout, size_t *yout) {
    size_t lenA = a1 - a0;
    size_t lenB = b1 - b0;
    size_t low = left_total > lenB ? left_total - lenB : 0;
    size_t high = left_total < lenA ? left_total : lenA;
    while (low < high) {
        size_t x = low + ((high - low) >> 1);
        size_t y = left_total - x;
        int lt = src[a0 + x] < src[b0 + y - 1];
        low = lt ? x + 1 : low;
        high = lt ? high : x;
    }
    *xout = low;
    *yout = left_total - low;
}

/* Two-way interleaved scalar merge: split via merge path so two independent chains hide load-to-use latency.
 */
static __attribute__((noinline)) void merge_seq_2w(const int32_t *src, int32_t *dst, size_t a0,
                                                   size_t a1, size_t b0, size_t b1, size_t out0) {
    size_t total = (a1 - a0) + (b1 - b0);
    size_t half = total / 2;
    size_t x, y;
    merge_path_find(src, a0, a1, b0, b1, half, &x, &y);
    size_t iL = a0;
    size_t aL = a0 + x;
    size_t jL = b0;
    size_t bL = b0 + y;
    size_t kL = out0;
    size_t iR = a0 + x;
    size_t aR = a1;
    size_t jR = b0 + y;
    size_t bR = b1;
    size_t kR = out0 + half;
    while (iL < aL && jL < bL && iR < aR && jR < bR) {
        int t0 = src[iL] <= src[jL];
        dst[kL++] = t0 ? src[iL] : src[jL];
        iL += (size_t)t0;
        jL += (size_t)!t0;
        int t1 = src[iR] <= src[jR];
        dst[kR++] = t1 ? src[iR] : src[jR];
        iR += (size_t)t1;
        jR += (size_t)!t1;
    }
    merge_range_seq(src, dst, iL, aL, jL, bL, kL);
    merge_range_seq(src, dst, iR, aR, jR, bR, kR);
}

/* Threshold (in elements) above which merge_seq_to uses the 4-way vector merge. */
static __thread size_t g_m4_min_total = 128;

/* Adaptive sequential merge: small=scalar, medium=2-way interleaved, large=4-way SIMD-assisted. */
static __attribute__((aligned(64))) void merge_seq_to(const int32_t *src, int32_t *dst, size_t a0,
                                                      size_t a1, size_t b0, size_t b1,
                                                      size_t out0) {
    size_t total = (a1 - a0) + (b1 - b0);
    if (total < 32) {
        merge_range_seq(src, dst, a0, a1, b0, b1, out0);
        return;
    }
    if (total < g_m4_min_total) {
        merge_seq_2w(src, dst, a0, a1, b0, b1, out0);
        return;
    }
    size_t p1 = total / 4;
    size_t p2 = total / 2;
    size_t p3 = total - total / 4;
/* Align 4-way merge-path split points to 4 elements when large enough. */
#define MERGE_SPLIT_ALIGN 4
    if (total >= 4 * MERGE_SPLIT_ALIGN * 4) {
        p1 &= ~(size_t)(MERGE_SPLIT_ALIGN - 1);
        p2 &= ~(size_t)(MERGE_SPLIT_ALIGN - 1);
        p3 &= ~(size_t)(MERGE_SPLIT_ALIGN - 1);
    }
    size_t x1, y1, x2, y2, x3, y3;
    merge_path_find(src, a0, a1, b0, b1, p1, &x1, &y1);
    merge_path_find(src, a0, a1, b0, b1, p2, &x2, &y2);
    merge_path_find(src, a0, a1, b0, b1, p3, &x3, &y3);
    const int32_t *p0a = src + a0, *e0a = src + a0 + x1, *p0b = src + b0, *e0b = src + b0 + y1;
    const int32_t *p1a = e0a, *e1a = src + a0 + x2, *p1b = e0b, *e1b = src + b0 + y2;
    const int32_t *p2a = e1a, *e2a = src + a0 + x3, *p2b = e1b, *e2b = src + b0 + y3;
    const int32_t *p3a = e2a, *e3a = src + a1, *p3b = e2b, *e3b = src + b1;
    int32_t *k0p = dst + out0, *k1p = dst + out0 + p1, *k2p = dst + out0 + p2,
            *k3p = dst + out0 + p3;
    if (e0a - p0a >= 8 && e0b - p0b >= 8 && e1a - p1a >= 8 && e1b - p1b >= 8 && e2a - p2a >= 8 &&
        e2b - p2b >= 8 && e3a - p3a >= 8 && e3b - p3b >= 8) {
        const int32_t *l0a = e0a - 8, *l0b = e0b - 8, *l1a = e1a - 8, *l1b = e1b - 8;
        const int32_t *l2a = e2a - 8, *l2b = e2b - 8, *l3a = e3a - 8, *l3b = e3b - 8;
        for (;;) {
            if (!(p0a <= l0a && p0b <= l0b && p1a <= l1a && p1b <= l1b && p2a <= l2a &&
                  p2b <= l2b && p3a <= l3a && p3b <= l3b))
                break;
/* One 8-element streaming merge step for one interleaved chain:
 * loads 8 A/B elements, bitonic-merges them, stores 8 outputs, and advances
 * the A/B pointers by how many A elements were consumed. */
#define MERGE_STEP(PA, PB, KP)                                              \
    do {                                                                    \
        /* Load 8 A values and 8 B values (two 4-lane vectors each). */     \
        int32x4_t _a0 = vld1q_s32(PA);                                      \
        int32x4_t _a1 = vld1q_s32((PA) + 4);                                \
        int32x4_t _b0 = vld1q_s32(PB);                                      \
        int32x4_t _b1 = vld1q_s32((PB) + 4);                                \
                                                                            \
        /* Pair A against reversed B, then bitonic-merge into 8 outputs. */ \
        int32x4_t _rb0 = rev4_lanes(_b1);                                   \
        int32x4_t _rb1 = rev4_lanes(_b0);                                   \
        int32x4_t _m0 = vminq_s32(_a0, _rb0);                               \
        int32x4_t _m1 = vminq_s32(_a1, _rb1);                               \
        int32x4_t _lo = vminq_s32(_m0, _m1);                                \
        int32x4_t _hi = vmaxq_s32(_m0, _m1);                                \
        bitonic_merge4_pair_asc(&_lo, &_hi);                                \
        vst1q_s32(KP, _lo);                                                 \
        vst1q_s32((KP) + 4, _hi);                                           \
        KP += 8;                                                            \
                                                                            \
        /* Count how many A elements (0..8) were consumed this step. */     \
        uint32x4_t _c0 = vcgeq_s32(_rb0, _a0);                              \
        uint32x4_t _c1 = vcgeq_s32(_rb1, _a1);                              \
        int _nx = vaddvq_s32(vreinterpretq_s32_u32(vaddq_u32(_c0, _c1)));   \
        PA -= _nx;                                                          \
        PB += (8 + _nx);                                                    \
    } while (0)
            MERGE_STEP(p0a, p0b, k0p);
            MERGE_STEP(p1a, p1b, k1p);
            MERGE_STEP(p2a, p2b, k2p);
            MERGE_STEP(p3a, p3b, k3p);
#undef MERGE_STEP
        }
    }
    merge_range_seq(src, dst, (size_t)(p0a - src), (size_t)(e0a - src), (size_t)(p0b - src),
                    (size_t)(e0b - src), (size_t)(k0p - dst));
    merge_range_seq(src, dst, (size_t)(p1a - src), (size_t)(e1a - src), (size_t)(p1b - src),
                    (size_t)(e1b - src), (size_t)(k1p - dst));
    merge_range_seq(src, dst, (size_t)(p2a - src), (size_t)(e2a - src), (size_t)(p2b - src),
                    (size_t)(e2b - src), (size_t)(k2p - dst));
    merge_range_seq(src, dst, (size_t)(p3a - src), (size_t)(e3a - src), (size_t)(p3b - src),
                    (size_t)(e3b - src), (size_t)(k3p - dst));
}

/* Sort one cache-resident block a[lo..lo+blen) into target (a or scratch),
 * using the other buffer as ping-pong partner. */
static void merge_sort_block_to(int32_t *a, int32_t *scratch, size_t lo, size_t blen,
                                int32_t *target) {
    if (blen == 0)
        return;
    if (blen == 1) {
        if (target != a)
            target[lo] = a[lo];
        return;
    }
    int32_t *other = (target == a) ? scratch : a;
    const size_t run = MERGE_INSERTION_RUN;
    int levels = 0;
    /* Count merge-tree levels to pick the ping-pong buffer that lands in target. */
    for (size_t w = run; w < blen; w *= 2)
        levels++;
    int32_t *init = (levels & 1) ? other : target;
    size_t start = 0;
    for (; start + run <= blen; start += run)
        sort16_network_to(init + lo + start, a + lo + start);
    if (start < blen) {
        if (init == a) {
            insertion_sort(a, lo + start, lo + blen);
        } else {
            memcpy(init + lo + start, a + lo + start, (blen - start) * sizeof *a);
            insertion_sort(init, lo + start, lo + blen);
        }
    }
    int32_t *src = init;
    int32_t *dst = (init == target) ? other : target;
    for (size_t width = run; width < blen; width *= 2) {
        size_t left = 0;
        if (width == 8) {
            for (; left + 16 <= blen; left += 16)
                merge16_vec(dst + lo + left, src + lo + left, src + lo + left + 8);
        } else if (width == 16) {
            for (; left + 32 <= blen; left += 32)
                merge32_vec(dst + lo + left, src + lo + left, src + lo + left + 16);
        } else if (width == 32) {
            for (; left + 64 <= blen; left += 64)
                merge64_vec(dst + lo + left, src + lo + left, src + lo + left + 32);
        } else if (width == 64) {
            for (; left + 128 <= blen; left += 128)
                merge128_vec(dst + lo + left, src + lo + left, src + lo + left + 64);
        } else if (width == 128) {
            for (; left + 256 <= blen; left += 256)
                merge256_vec(dst + lo + left, src + lo + left, src + lo + left + 128);
        } else if (width == 256) {
            for (; left + 512 <= blen; left += 512)
                merge_vec_n(dst + lo + left, src + lo + left, src + lo + left + 256, 256);
        } else {
            for (; left < blen; left += 2 * width) {
                size_t mid = left + width < blen ? left + width : blen;
                size_t right = left + 2 * width < blen ? left + 2 * width : blen;
                if (mid >= right) {
                    memcpy(dst + lo + left, src + lo + left, (right - left) * sizeof *src);
                } else {
                    merge_seq_to(src, dst, lo + left, lo + mid, lo + mid, lo + right, lo + left);
                }
            }
        }
        for (; left < blen; left += 2 * width) {
            size_t mid = left + width < blen ? left + width : blen;
            size_t right = left + 2 * width < blen ? left + 2 * width : blen;
            if (mid >= right) {
                memcpy(dst + lo + left, src + lo + left, (right - left) * sizeof *src);
            } else {
                merge_seq_to(src, dst, lo + left, lo + mid, lo + mid, lo + right, lo + left);
            }
        }
        int32_t *swap = src;
        src = dst;
        dst = swap;
    }
    (void)init;
}

/* Sort a whole chunk: split into blocks, pick the ping-pong buffer by merge-tree
 * height, then merge levels with specializations for widths 32..256. */
static __attribute__((aligned(64))) void
merge_sort_chunk_to(int32_t *a, int32_t *scratch, size_t lo, size_t hi,
                    int32_t *outbuf) {
    size_t n = hi - lo;
    if (n < 2) {
        if (outbuf != a && n == 1)
            outbuf[lo] = a[lo];
        return;
    }
    g_m4_min_total = (n <= 50000) ? 64 : 128;
    size_t T0 = 8192;
    if (T0 > n)
        T0 = n;
    int Lt = 0;
    for (size_t w = T0; w < n; w *= 2)
        Lt++;
    int32_t *alt = (outbuf == a) ? scratch : a;
    /* Choose starting ping-pong buffer so the final level ends in outbuf. */
    int32_t *init = (Lt & 1) ? alt : outbuf;
    for (size_t b = 0; b < n; b += T0) {
        size_t blen = n - b < T0 ? n - b : T0;
        merge_sort_block_to(a, scratch, lo + b, blen, init);
    }
    int32_t *src = init;
    int32_t *dst = (init == a) ? scratch : a;
    for (size_t width = T0; width < n; width *= 2) {
        for (size_t left = 0; left < n; left += 2 * width) {
            size_t mid = left + width < n ? left + width : n;
            size_t right = left + 2 * width < n ? left + 2 * width : n;
            if (mid >= right) {
                memcpy(dst + lo + left, src + lo + left, (right - left) * sizeof *src);
            } else if (width == 32 && right - left == 64) {
                merge64_vec(dst + lo + left, src + lo + left, src + lo + mid);
            } else if (width == 64 && right - left == 128) {
                merge128_vec(dst + lo + left, src + lo + left, src + lo + mid);
            } else if (width == 128 && right - left == 256) {
                merge256_vec(dst + lo + left, src + lo + left, src + lo + mid);
            } else if (width == 256 && right - left == 512) {
                merge_vec_n(dst + lo + left, src + lo + left, src + lo + mid, 256);
            } else {
                merge_seq_to(src, dst, lo + left, lo + mid, lo + mid, lo + right, lo + left);
            }
        }
        int32_t *swap = src;
        src = dst;
        dst = swap;
    }
    if (src != outbuf)
        memcpy(outbuf + lo, src + lo, n * sizeof *a);
}
/* Sort a chunk in place (output buffer == input buffer). */
static void merge_sort_chunk(int32_t *a, int32_t *scratch, size_t lo, size_t hi) {
    merge_sort_chunk_to(a, scratch, lo, hi, a);
}

/* ==========================================================================
 * 4. Persistent worker pool + balanced parallel merge tree
 *    Workers spin on an epoch counter; tasks are claimed via an atomic index.
 * ======================================================================== */

/* Dispatch task type: 0=merge, 1=copy, 2=chunk sort, 3=bubble chunk. */
static void pool_run_task(thread_pool_t *p, const pool_task_t *t) {
    if (t->type == 0) {
        merge_seq_to(t->src, t->dst, t->a0, t->a1, t->b0, t->b1, t->out0);
    } else if (t->type == 1) {
        memcpy(t->dst + t->a0, t->src + t->a0, (t->a1 - t->a0) * sizeof(int32_t));
    } else if (t->type == 2) {
        merge_sort_chunk_to(p->chunk_a, p->chunk_scratch, t->a0, t->a1, p->chunk_out);
    } else {
        bubble_sort_p8_chunk((int32_t *)t->src, t->a0, t->be);
    }
}

typedef struct {
    thread_pool_t *p;
    int id;
} pool_worker_arg_t;

/* Claim tasks via atomic fetch_add until the batch is exhausted (caller also helps). */
static void pool_drain(thread_pool_t *p) {
    for (;;) {
        /* Lock-free task claiming; the caller also helps drain. */
        int idx = atomic_fetch_add_explicit(&p->next_task, 1, memory_order_relaxed);
        if (idx >= p->ntasks)
            break;
        pool_run_task(p, &p->tasks[idx]);
    }
}

/* Worker loop: spin for epoch change, drain claimed tasks, release-store completion. */
static void *pool_worker(void *argp) {
    pool_worker_arg_t *a = argp;
    thread_pool_t *p = a->p;
    int id = a->id;
    set_self_affinity_slot(id);
    atomic_fetch_add_explicit(&p->ready, 1, memory_order_release);
    int my_epoch = 0;
    for (;;) {
        /* Wait for pool_submit's Release bump to publish a new task batch. */
        int e;
        while ((e = atomic_load_explicit(&p->epoch, memory_order_acquire)) == my_epoch) {
            if (atomic_load_explicit(&p->stop, memory_order_acquire))
                return NULL;
            __asm__ volatile("yield" ::: "memory");
        }
        my_epoch = e;
        if (atomic_load_explicit(&p->stop, memory_order_acquire))
            return NULL;
        pool_drain(p);
        /* Release pairs with Acquire completion loop in pool_submit. */
        atomic_fetch_add_explicit(&p->completed, 1, memory_order_release);
    }
}

static pthread_t g_pool_th[MAX_THREADS];
static pool_worker_arg_t g_pool_arg[MAX_THREADS];
static int g_pool_inited = 0;

/* Signal all workers to exit and join them. */
static void pool_shutdown(void) {
    if (!g_pool_inited)
        return;
    int nw = g_pool.nworkers;
    atomic_store_explicit(&g_pool.stop, 1, memory_order_release);
    atomic_fetch_add_explicit(&g_pool.epoch, 1, memory_order_release);
    for (int i = 0; i < nw; i++)
        pthread_join(g_pool_th[i], NULL);
    g_pool_inited = 0;
}

/* Start nworkers persistent background threads unless already running with that count. */
static void pool_ensure(int nworkers) {
    if (g_pool_inited && g_pool.nworkers == nworkers)
        return;
    pool_shutdown();
    thread_pool_t *p = &g_pool;
    atomic_init(&p->epoch, 0);
    atomic_init(&p->next_task, 0);
    atomic_init(&p->completed, 0);
    atomic_init(&p->stop, 0);
    atomic_init(&p->ready, 0);
    p->ntasks = 0;
    p->nworkers = nworkers;
    g_pool_inited = 1;
    for (int i = 0; i < nworkers; i++) {
        g_pool_arg[i].p = p;
        g_pool_arg[i].id = i + 1;
        if (pthread_create(&g_pool_th[i], NULL, pool_worker, &g_pool_arg[i]) != 0) {
            fprintf(stderr, "pthread_create failed\n");
            exit(EXIT_FAILURE);
        }
        set_thread_affinity_slot(g_pool_th[i], i + 1);
    }
    while (atomic_load_explicit(&p->ready, memory_order_acquire) < nworkers) {
        __asm__ volatile("yield" ::: "memory");
    }
}

/* Publish a task batch, help drain locally, then wait for every participant to finish. */
static void pool_submit(thread_pool_t *p, int ntasks) {
    /* Publish ntasks/tasks before the Release epoch bump wakes workers. */
    p->ntasks = ntasks;
    atomic_store_explicit(&p->next_task, 0, memory_order_relaxed);
    atomic_store_explicit(&p->completed, 0, memory_order_relaxed);
    atomic_fetch_add_explicit(&p->epoch, 1, memory_order_release);
    /* Submitting thread helps drain, then waits for all participants. */
    pool_drain(p);
    atomic_fetch_add_explicit(&p->completed, 1, memory_order_release);
    int participants = p->nworkers + 1;
    while (atomic_load_explicit(&p->completed, memory_order_acquire) < participants) {
        __asm__ volatile("yield" ::: "memory");
    }
}

/* Merge k sorted runs pairwise using all T threads: each level's pair merges
 * are split into balanced sub-merges via merge-path binary searches and
 * dispatched as independent tasks to the worker pool. */
static void merge_runs_pooled_from(int32_t *a, size_t n, int k0, const size_t *bounds_in,
                                   int32_t *tmp, thread_pool_t *p, int32_t *init_buf) {
    g_m4_min_total = (n <= 250000) ? 64 : 128;
    size_t bounds[MAX_THREADS + 1];
    memcpy(bounds, bounds_in, (size_t)(k0 + 1) * sizeof bounds[0]);
    int T = k0;
    int k = k0;
    if (k <= 1)
        return;
    int32_t *src = init_buf;
    int32_t *dst = (init_buf == a) ? tmp : a;
    while (k > 1) {
        size_t new_bounds[MAX_THREADS + 1];
        int npairs = k / 2;
        int odd = k & 1;
        int have_odd = 0;
        if (odd && bounds[k] > bounds[k - 1])
            have_odd = 1;

        size_t pair_len[MAX_THREADS];
        size_t total_pair_len = 0;
        for (int j = 0; j < npairs; j++) {
            pair_len[j] = bounds[2 * j + 2] - bounds[2 * j];
            total_pair_len += pair_len[j];
        }

        /* Distribute worker slots across pairs proportionally to pair length;
         * leave one slot for copying an odd leftover run. */
        int budget = T - (have_odd ? 1 : 0);
        if (budget < npairs)
            budget = npairs;
        int ntasks = 0;
        int rem_budget = budget;
        size_t rem_len = total_pair_len;

        new_bounds[0] = bounds[0];
        for (int j = 0; j < npairs; j++) {
            size_t lo = bounds[2 * j];
            size_t mid = bounds[2 * j + 1];
            size_t hi = bounds[2 * j + 2];
            new_bounds[j + 1] = hi;
            int pj;
            if (j == npairs - 1) {
                pj = rem_budget;
            } else {
                pj = (int)(((long long)rem_budget * (long long)pair_len[j]) /
                           (long long)(rem_len ? rem_len : 1));
                if (pj < 1)
                    pj = 1;
                int max_for_rest = rem_budget - (npairs - 1 - j);
                if (pj > max_for_rest)
                    pj = max_for_rest;
            }
            /* Avoid over-splitting tiny pairs (~256 elements per task minimum). */
            int cap = (int)(pair_len[j] / 256);
            if (cap < 1)
                cap = 1;
            if (pj > cap)
                pj = cap;
            if (pj > MAX_POOL_TASKS - ntasks - 2)
                pj = MAX_POOL_TASKS - ntasks - 2;
            if (pj < 1)
                pj = 1;
            rem_budget -= pj;
            rem_len -= pair_len[j];

            size_t lenA = mid - lo;
            size_t lenB = hi - mid;
            size_t total = lenA + lenB;
            size_t prev_x = 0;
            size_t prev_y = 0;
            size_t prev_cum = 0;
            for (int t = 1; t <= pj; t++) {
                size_t x, y, cum;
                if (t == pj) {
                    x = lenA;
                    y = lenB;
                    cum = total;
                } else {
                    cum = total * (size_t)t / (size_t)pj;
/* Align pooled merge-path cut points to 4 elements when possible. */
#define MERGE_CUT_ALIGN 4
                    if (total >= (size_t)(pj + 1) * MERGE_CUT_ALIGN * 4)
                        cum &= ~(size_t)(MERGE_CUT_ALIGN - 1);
                    merge_path_find(src, lo, mid, mid, hi, cum, &x, &y);
                }
                pool_task_t *tk = &p->tasks[ntasks++];
                tk->type = 0;
                tk->src = src;
                tk->dst = dst;
                tk->a0 = lo + prev_x;
                tk->a1 = lo + x;
                tk->b0 = mid + prev_y;
                tk->b1 = mid + y;
                tk->out0 = lo + prev_cum;
                prev_x = x;
                prev_y = y;
                prev_cum = cum;
            }
        }
        /* Preserve an odd final run with a copy task into the next buffer. */
        int new_k = npairs;
        if (have_odd) {
            size_t lo = bounds[k - 1];
            size_t hi = bounds[k];
            new_bounds[new_k + 1] = hi;
            new_k++;
            pool_task_t *tk = &p->tasks[ntasks++];
            tk->type = 1;
            tk->src = src;
            tk->dst = dst;
            tk->a0 = lo;
            tk->a1 = hi;
            tk->b0 = tk->b1 = tk->out0 = 0;
        }
        /* Run this level, then swap src/dst ping-pong buffers. */
        pool_submit(p, ntasks);
        k = new_k;
        memcpy(bounds, new_bounds, (size_t)(k + 1) * sizeof bounds[0]);
        int32_t *swap = src;
        src = dst;
        dst = swap;
    }
    if (src != a)
        memcpy(a, src, n * sizeof *a);
}

/* Merge the k sorted runs in parallel using all k threads. */
static void merge_runs_pooled(int32_t *a, size_t n, int k0, const size_t *bounds_in, int32_t *tmp,
                              thread_pool_t *p) {
    merge_runs_pooled_from(a, n, k0, bounds_in, tmp, p, a);
}
static void merge_sorted_runs_parallel(int32_t *a, size_t n, int k, const size_t *bounds_in,
                                       int32_t *tmp) {
    if (k <= 1)
        return;
    pool_ensure(k - 1);
    merge_runs_pooled(a, n, k, bounds_in, tmp, &g_pool);
}

/* Persistent, pre-touched scratch buffer for merge sort.  Avoids repeated
 * mmap/munmap and first-touch page faults inside the timed sort. */
static int32_t *g_merge_scratch = NULL;
static size_t g_merge_scratch_cap = 0;

/* Ensure the reusable merge scratch buffer has capacity for n elements. */
static void merge_prepare(size_t n) {
    if (n <= g_merge_scratch_cap)
        return;
    free(g_merge_scratch);
    g_merge_scratch = malloc(n * sizeof *g_merge_scratch);
    if (!g_merge_scratch) {
        fprintf(stderr, "out of memory\n");
        exit(EXIT_FAILURE);
    }
    g_merge_scratch_cap = n;
}

/* Finer chunking than the thread count gives the work pool enough independent
 * tasks to absorb per-core speed variation and scheduling jitter; total
 * O(n log n) comparison work is unchanged. */
/* (Chunk-count selection constants live in merge_sort_parallel below.) */
#define MERGE_CHUNK_MULT 8

/* Parallel merge sort: choose chunks/bounds, sort chunks via pool, then merge runs pairwise. */
static void merge_sort_parallel(int32_t *a, size_t n, int nthreads) {
    if (n < 2)
        return;
    if (nthreads < 1)
        nthreads = 1;
    if (nthreads > MAX_THREADS)
        nthreads = MAX_THREADS;

    merge_prepare(n);
    int32_t *tmp = g_merge_scratch;

    /* One task per chunk; choose k by input size for enough parallel work. */
    int k;
    if (nthreads == 1) {
        k = 1;
    } else {
        /* Target ~12-16k elements per chunk: fewer merge-tree levels for
         * small inputs, enough independent tasks for dynamic load balancing
         * at large inputs. */
        if (n < 150000)
            k = 8;
        else if (n < 400000)
            k = 16;
        else
            k = 32;
        if (k > MAX_THREADS)
            k = MAX_THREADS;
        if ((size_t)k > n)
            k = (int)n;
    }

    size_t bounds[MAX_THREADS + 1];
/* Align chunk boundaries to 16 elements (one sorting-network width). */
#define MERGE_BND_ALIGN 16
    if (k > 1 && n >= (size_t)k * MERGE_BND_ALIGN * 4) {
        bounds[0] = 0;
        for (int i = 1; i < k; i++) {
            size_t b = (n * (size_t)i / (size_t)k) & ~(size_t)(MERGE_BND_ALIGN - 1);
            if (b <= bounds[i - 1])
                b = bounds[i - 1] + MERGE_BND_ALIGN;
            if (b > n)
                b = n;
            bounds[i] = b;
        }
        bounds[k] = n;
    } else {
        for (int i = 0; i <= k; i++)
            bounds[i] = n * (size_t)i / (size_t)k;
    }

    if (k == 1) {
        merge_sort_chunk(a, tmp, 0, n);
        return;
    }

    int nworkers = (nthreads < k ? nthreads : k) - 1;
    if (nworkers < 0)
        nworkers = 0;
    pool_ensure(nworkers);
    set_self_affinity_slot(0);
    thread_pool_t *pool = &g_pool;
    /* Count merge-tree levels to determine which buffer chunks start in. */
    int levels = 0;
    for (int kk = k; kk > 1; kk = (kk + 1) / 2)
        levels++;
    int32_t *init_buf = (levels & 1) ? tmp : a;
    pool->chunk_a = a;
    pool->chunk_scratch = tmp;
    pool->chunk_out = init_buf;
    for (int i = 0; i < k; i++) {
        pool_task_t *tk = &pool->tasks[i];
        tk->type = 2;
        tk->a0 = bounds[i];
        tk->a1 = bounds[i + 1];
        tk->src = NULL;
        tk->dst = NULL;
        tk->b0 = tk->b1 = tk->out0 = 0;
        tk->be = tk->bo = NULL;
    }
    /* Sort chunks in parallel, then merge the sorted runs pairwise in parallel. */
    pool_submit(pool, k);
    merge_runs_pooled_from(a, n, k, bounds, tmp, pool, init_buf);
}

/* ==========================================================================
 * 5. File I/O and benchmark entry point
 * ======================================================================== */

/* Read raw int32 values from a binary file, validating size is a multiple of 4. */
static int32_t *read_file(const char *path, size_t *count_out) {
    FILE *f = fopen(path, "rb");
    if (!f) {
        fprintf(stderr, "cannot open %s: %s\n", path, strerror(errno));
        exit(EXIT_FAILURE);
    }
    if (fseek(f, 0, SEEK_END) != 0) {
        fprintf(stderr, "cannot seek %s: %s\n", path, strerror(errno));
        exit(EXIT_FAILURE);
    }
    long bytes = ftell(f);
    if (bytes < 0 || bytes % 4 != 0) {
        fprintf(stderr, "%s is not a file of int32 values (size %ld)\n", path, bytes);
        exit(EXIT_FAILURE);
    }
    rewind(f);

    size_t count = (size_t)bytes / 4;
    int32_t *data = malloc(count * sizeof *data);
    if (!data) {
        fprintf(stderr, "out of memory\n");
        exit(EXIT_FAILURE);
    }
    if (fread(data, sizeof *data, count, f) != count) {
        fprintf(stderr, "short read from %s\n", path);
        exit(EXIT_FAILURE);
    }
    fclose(f);
    *count_out = count;
    return data;
}

/* Benchmark driver: warm pool, time merge and bubble sorts on identical copies, verify and summarize.
 */
int main(int argc, char **argv) {
#ifdef __GLIBC__
    /* Prevent glibc from raising the mmap threshold after large frees, so the
     * per-chunk sort buffers stay page-aligned mmap regions (measurably faster
     * than recycled brk-heap memory for this streaming kernel). */
    mallopt(M_MMAP_THRESHOLD, 128 * 1024);
#endif
    init_cpu_list();

    const char *path = (argc > 1) ? argv[1] : "numbers.bin";
    int nthreads = (argc > 2) ? atoi(argv[2]) : g_ncpus;
    if (nthreads < 1)
        nthreads = 1;
    if (nthreads > MAX_THREADS)
        nthreads = MAX_THREADS;

    size_t n = 0;
    int32_t *original = read_file(path, &n);
    printf("Loaded %zu numbers from %s, using %d threads (%d CPUs visible)\n", n, path, nthreads,
           g_ncpus);
    fflush(stdout);

    int32_t *merge_copy = malloc(n * sizeof *merge_copy);
    /* Sort identical copies so both algorithms see exactly the same input. */
    int32_t *bubble_copy = malloc(n * sizeof *bubble_copy);
    if (!merge_copy || !bubble_copy) {
        fprintf(stderr, "out of memory\n");
        return EXIT_FAILURE;
    }
    memcpy(merge_copy, original, n * sizeof *original);
    memcpy(bubble_copy, original, n * sizeof *original);

    /* Warm the persistent worker pool before timing (same convention as Rust). */
    if (n >= 2) {
        int kk = nthreads;
        if ((size_t)kk > n)
            kk = (int)n;
        if (kk > 1)
            pool_ensure(kk - 1);
    }
    /* Time only the sort itself; scratch/pool setup is warmed above. */
    double t0 = now_seconds();
    merge_sort_parallel(merge_copy, n, nthreads);
    double t_merge = now_seconds() - t0;
    int ok_merge = is_sorted(merge_copy, n);
    printf("Parallel merge sort  (%d threads): %10.3f s (%.3f ms)  [%s]\n", nthreads, t_merge,
           t_merge * 1e3, ok_merge ? "sorted OK" : "NOT SORTED");
    fflush(stdout);
    if (g_merge_scratch) {
        free(g_merge_scratch);
        g_merge_scratch = NULL;
        g_merge_scratch_cap = 0;
    }

    /* Bubble sort: separate copy, same thread count, independent timing. */
    t0 = now_seconds();
    bubble_sort_parallel(bubble_copy, n, nthreads);
    double t_bubble = now_seconds() - t0;
    int ok_bubble = is_sorted(bubble_copy, n);
    printf("Parallel bubble sort (%d threads): %10.3f s (%.3f ms)  [%s]\n", nthreads, t_bubble,
           t_bubble * 1e3, ok_bubble ? "sorted OK" : "NOT SORTED");
    fflush(stdout);

    int same = (n == 0 || memcmp(bubble_copy, merge_copy, n * sizeof *bubble_copy) == 0);

    printf("\nSummary for %zu numbers (threads: %d)\n", n, nthreads);
    printf("  Bubble sort: %10.3f s (%.3f ms)  [%s]\n", t_bubble, t_bubble * 1e3,
           ok_bubble ? "sorted OK" : "NOT SORTED");
    printf("  Merge sort:  %10.3f s (%.3f ms)  [%s]\n", t_merge, t_merge * 1e3,
           ok_merge ? "sorted OK" : "NOT SORTED");
    printf("  Outputs match: %s\n", same ? "yes" : "NO");
    if (t_merge > 0.0 && t_bubble > 0.0) {
        printf("  Merge sort is %.0fx faster\n", t_bubble / t_merge);
    }

    pool_shutdown();
    reset_self_affinity();
    free(g_merge_scratch);
    g_merge_scratch = NULL;
    g_merge_scratch_cap = 0;
    free(original);
    free(merge_copy);
    free(bubble_copy);
    return (ok_bubble && ok_merge && same) ? 0 : 1;
}
