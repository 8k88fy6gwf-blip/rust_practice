//! Parallel benchmark: odd-even transposition bubble sort vs merge sort.
//!
//! Readable mirror of `sort_parallel.rs`: **identical algorithms, constants,
//! unsafe blocks, intrinsics and control flow**, only rustfmt-formatted, split
//! into documented sections, and annotated with small comments for study.
//!
//! Contents:
//!   1. FFI / environment helpers (CPU affinity, timing, sortedness check)
//!   2. Parallel bubble sort: P=8 interleaved NEON odd-even kernel
//!   3. Persistent worker pool (lock-free task claiming, epoch barrier)
//!   4. Parallel merge sort: sorting networks, bitonic merges, merge path
//!   5. Parallel merge tree scheduler + benchmark entry point (main)
//!
//! Build: rustc --edition 2021 -C opt-level=3 -C target-cpu=native \
//!        -C codegen-units=1 -C panic=abort \
//!        -o sort_parallel_readable_rs sort_parallel_readable.rs
//! Usage: ./sort_parallel_readable_rs [numbers.bin] [threads]

#![allow(static_mut_refs, dead_code)]

use std::arch::aarch64::*;
use std::cell::UnsafeCell;
use std::ffi::c_void;
use std::io::Write;
use std::ptr;
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicUsize, Ordering};
use std::sync::Mutex;
use std::thread::JoinHandle;
use std::time::Instant;

const MAX_THREADS: usize = 64;
const MERGE_INSERTION_RUN: usize = 16;

// ============================================================================
// 1. FFI / environment helpers
//    Low-level platform calls, CPU affinity slots, timing and validation.
// ============================================================================

extern "C" {
    fn sched_getaffinity(pid: i32, cpusetsize: usize, mask: *mut u8) -> i32;
    fn pthread_self() -> usize;
    fn pthread_setaffinity_np(thread: usize, cpusetsize: usize, cpuset: *const u8) -> i32;
    fn mmap(
        addr: *mut c_void,
        len: usize,
        prot: i32,
        flags: i32,
        fd: i32,
        offset: i64,
    ) -> *mut c_void;
    fn munmap(addr: *mut c_void, len: usize) -> i32;
    fn malloc(size: usize) -> *mut c_void;
    fn free(ptr: *mut c_void);
    fn mallopt(param: i32, value: i32) -> i32;
}

const PROT_READ: i32 = 1;
const PROT_WRITE: i32 = 2;
const MAP_PRIVATE: i32 = 0x02;
const MAP_ANONYMOUS: i32 = 0x20;

static mut G_CPUS: [i32; 1024] = [0; 1024];
static mut G_NCPUS: i32 = 0;

// Populate G_CPUS/G_NCPUS from the process CPU affinity mask; fall back to available_parallelism().
fn init_cpu_list() {
    unsafe {
        let mut set = [0u64; 16];
        if sched_getaffinity(0, 128, set.as_mut_ptr() as *mut u8) == 0 {
            let mut n = 0;
            'outer: for i in 0..1024usize {
                if (set[i / 64] & (1u64 << (i % 64))) != 0 {
                    if n < 1024 {
                        G_CPUS[n] = i as i32;
                        n += 1;
                    }
                    if n >= 1024 {
                        break 'outer;
                    }
                }
            }
            G_NCPUS = n as i32;
        }
        if G_NCPUS == 0 {
            let n = std::thread::available_parallelism()
                .map(|x| x.get())
                .unwrap_or(1);
            let n = n.clamp(1, 1024);
            for i in 0..n {
                G_CPUS[i] = i as i32;
            }
            G_NCPUS = n as i32;
        }
    }
}

// Pin the calling thread to CPU slot modulo the discovered CPU count.
#[inline]
unsafe fn set_self_affinity_slot(slot: i32) {
    if G_NCPUS <= 0 {
        return;
    }
    let ncpu = G_NCPUS as usize;
    let cpu = G_CPUS[(slot as usize) % ncpu] as usize;
    let mut set = [0u64; 16];
    set[cpu / 64] |= 1u64 << (cpu % 64);
    let _ = pthread_setaffinity_np(pthread_self(), 128, set.as_ptr() as *const u8);
}

// Restore the calling thread affinity mask to all discovered CPUs.
#[inline]
unsafe fn reset_self_affinity() {
    if G_NCPUS <= 0 {
        return;
    }
    let mut set = [0u64; 16];
    for i in 0..G_NCPUS as usize {
        let cpu = G_CPUS[i] as usize;
        set[cpu / 64] |= 1u64 << (cpu % 64);
    }
    let _ = pthread_setaffinity_np(pthread_self(), 128, set.as_ptr() as *const u8);
}

// Cooperative spin hint used while waiting on worker-pool barriers.
#[inline(always)]
fn spin_yield() {
    unsafe {
        core::arch::asm!("yield");
    }
}

// Correctness check: verify nondecreasing order in one pass.
fn is_sorted(a: &[i32]) -> bool {
    for i in 1..a.len() {
        if a[i - 1] > a[i] {
            return false;
        }
    }
    true
}

// Copy `count` i32 elements between non-overlapping buffers.
#[inline(always)]
unsafe fn copy_i32(dst: *mut i32, src: *const i32, count: usize) {
    ptr::copy_nonoverlapping(src, dst, count);
}

// ============================================================================
// 2. Parallel bubble sort: P=8 multi-stream NEON odd-even transposition
//    Each chunk is transposed into 8 interleaved streams so one odd-even
//    compare-exchange pass becomes lane-wise NEON min/max operations.
// ============================================================================

// Layout constants for the bubble kernel:
//   BP  = number of interleaved element streams (lanes in a group)
//   BBK = odd-even cycles fused into one streaming pass over memory
const BP: usize = 8;
const BBK: usize = 2;

// Pointer to lane-vector `p` of vector block `v` in the P=8 interleaved layout.
#[inline(always)]
unsafe fn avec(base: *mut i32, v: usize, p: usize) -> *mut i32 {
    base.add((v * BP + p) * 4)
}

// Streaming P=8 odd-even transposition kernel: processes BBK cycles per memory pass.
//   Keeps BBK groups + halo registers in flight so NEON min/max pipelines stay full.
#[inline(never)]
unsafe fn bubble_kernel_p8(base: *mut i32, v_count: usize, passes: i64) {
    let vmin_val = vdupq_n_s32(i32::MIN);
    // Macro arguments:
    //   $ev / $hp : software-pipeline state (previous groups + carry registers)
    //   $ld       : block index to load from the transposed layout
    //   $st       : block index to store to (only when $do_store is true)
    //   $do_store : false while priming/handling the final partial block
    macro_rules! do_step {
        ($ev:ident, $hp:ident, $ld:expr, $st:expr, $do_store:expr) => {{
            // Even phase of one odd-even cycle: compare pairs of streams.
            let mut inp = [vmin_val; BP];
            for p in 0..BP {
                inp[p] = vld1q_s32(avec(base, $ld, p));
            }
            let mut new0 = [vmin_val; BP];
            for q in 0..(BP / 2) {
                let a = inp[2 * q];
                let b = inp[2 * q + 1];
                new0[2 * q] = vminq_s32(a, b);
                new0[2 * q + 1] = vmaxq_s32(a, b);
            }
            // Shift the pipeline: block 0 of EV becomes this step's EV[0];
            // B holds the previous block being carried across loop iterations.
            let mut b_arr = [vmin_val; BP];
            for p in 0..BP {
                b_arr[p] = $ev[0][p];
                $ev[0][p] = new0[p];
            }
            let mut ne = new0[0];
            for c in 1..=BBK {
                // Odd phase inside a group: compare (2q-1, 2q) pairs aligned in lanes.
                let mut cc = [vmin_val; BP];
                let mut q = 1usize;
                while q + 1 <= BP - 2 {
                    cc[q] = vminq_s32(b_arr[q], b_arr[q + 1]);
                    cc[q + 1] = vmaxq_s32(b_arr[q], b_arr[q + 1]);
                    q += 2;
                }
                // Cross-group boundary pair (S7 of group i, S0 of group i+1).
                let sh_l = vextq_s32::<1>(b_arr[0], ne);
                cc[BP - 1] = vminq_s32(b_arr[BP - 1], sh_l);
                let h0new = vmaxq_s32(b_arr[BP - 1], sh_l);
                if c < BBK {
                    let ec = vextq_s32::<3>($hp[c], h0new);
                    $hp[c] = h0new;
                    let mut nb = [vmin_val; BP];
                    {
                        let a = ec;
                        let b = cc[1];
                        nb[0] = vminq_s32(a, b);
                        nb[1] = vmaxq_s32(a, b);
                    }
                    let mut q2 = 2usize;
                    while q2 + 1 <= BP - 1 {
                        nb[q2] = vminq_s32(cc[q2], cc[q2 + 1]);
                        nb[q2 + 1] = vmaxq_s32(cc[q2], cc[q2 + 1]);
                        q2 += 2;
                    }
                    let mut bn = [vmin_val; BP];
                    for p in 0..BP {
                        bn[p] = $ev[c][p];
                        $ev[c][p] = nb[p];
                        b_arr[p] = bn[p];
                    }
                    ne = nb[0];
                } else {
                    let out0 = vextq_s32::<3>($hp[BBK], h0new);
                    $hp[BBK] = h0new;
                    if $do_store {
                        vst1q_s32(avec(base, $st, 0), out0);
                        for p in 1..BP {
                            vst1q_s32(avec(base, $st, p), cc[p]);
                        }
                    }
                }
            }
        }};
    }
    for _pass in 0..passes {
        let mut ev = [[vmin_val; BP]; BBK];
        let mut hp = [vmin_val; BBK + 1];
        // Prime the BBK-stage software pipeline without writing yet.
        for n in 0..BBK {
            do_step!(ev, hp, n, 0, false);
        }
        // Stream through all vector blocks, writing each finished block to index i.
        for i in 0..v_count {
            do_step!(ev, hp, i + BBK, i, true);
        }
    }
}

// Scatter a chunk into padded P=8 blocks, run the kernel, then gather sorted values back.
unsafe fn bubble_sort_p8_chunk(src: *mut i32, len: usize, base: *mut i32) {
    if len < 2 {
        return;
    }
    let mut g = (len + BP - 1) / BP;
    if g < 4 {
        g = 4;
    }
    let v_count = (g + 3) / 4;
    let blocks = v_count + BBK + 4;
    let totints = blocks * BP * 4;
    // Fill with INT32_MAX so padded lanes sort to the end.
    for i in 0..totints {
        *base.add(i) = i32::MAX;
    }
    // Scatter source elements into the transposed [block][stream][lane] layout.
    let mut pos = 0usize;
    let mut v = 0usize;
    while v < v_count && pos < len {
        let blk = base.add(v * (BP * 4));
        let mut l = 0usize;
        while l < 4 {
            let bp = v * (BP * 4) + l * BP;
            if bp >= len {
                break;
            }
            for p in 0..BP {
                let q = bp + p;
                *blk.add(p * 4 + l) = if q < len { *src.add(q) } else { i32::MAX };
            }
            pos = bp + BP;
            l += 1;
        }
        v += 1;
    }
    // Odd-even transposition needs about n/2 cycles; fuse BBK cycles per pass.
    let cyc = ((len + 1) / 2) as i64;
    let mut passes = (cyc + BBK as i64 - 1) / BBK as i64;
    if passes < 1 {
        passes = 1;
    }
    bubble_kernel_p8(base, v_count, passes);
    // Gather sorted values back into the original contiguous order.
    for v in 0..v_count {
        let blk = base.add(v * (BP * 4));
        let vbase = v * (BP * 4);
        if vbase >= len {
            break;
        }
        let mut l = 0usize;
        while l < 4 {
            let bp = vbase + l * BP;
            if bp >= len {
                break;
            }
            for p in 0..BP {
                let q = bp + p;
                if q < len {
                    *src.add(q) = *blk.add(p * 4 + l);
                }
            }
            l += 1;
        }
    }
}

// ============================================================================
// Persistent worker pool (lock-free task claiming, epoch barrier)
// ============================================================================

// One work item executed by the persistent pool.
// typ: 0 = merge task, 1 = copy/keep odd run, 2 = sort chunk, 3 = bubble chunk.
#[derive(Clone, Copy)]
struct PoolTask {
    typ: i32, // 0 merge, 1 copy, 2 chunk sort, 3 bubble chunk
    src: *const i32,
    dst: *mut i32,
    a0: usize,
    a1: usize,
    b0: usize,
    b1: usize,
    out0: usize,
    be: *mut i32,
    bo: *mut i32,
}

const NULL_TASK: PoolTask = PoolTask {
    typ: 0,
    src: ptr::null(),
    dst: ptr::null_mut(),
    a0: 0,
    a1: 0,
    b0: 0,
    b1: 0,
    out0: 0,
    be: ptr::null_mut(),
    bo: ptr::null_mut(),
};

const MAX_POOL_TASKS: usize = MAX_THREADS + 4;

// Task queue and chunk-sort pointers shared between pool participants.
// `ntasks` is written before an epoch bump; workers read it after Acquire.
struct PoolShared {
    tasks: [PoolTask; MAX_POOL_TASKS],
    ntasks: i32,
    nworkers: i32,
    chunk_a: *mut i32,
    chunk_scratch: *mut i32,
    chunk_out: *mut i32,
}

// Pool synchronization state:
// - epoch is bumped to publish a new task batch;
// - next_task hands out task indices lock-free;
// - completed counts participants that finished draining the batch;
// - stop requests worker exit; ready tracks startup handshake.
struct Pool {
    shared: UnsafeCell<PoolShared>,
    epoch: AtomicI32,
    next_task: AtomicI32,
    completed: AtomicI32,
    stop: AtomicI32,
    ready: AtomicI32,
}

struct PoolWrap(UnsafeCell<Pool>);
unsafe impl Sync for PoolWrap {}

static G_POOL: PoolWrap = PoolWrap(UnsafeCell::new(Pool {
    shared: UnsafeCell::new(PoolShared {
        tasks: [NULL_TASK; MAX_POOL_TASKS],
        ntasks: 0,
        nworkers: 0,
        chunk_a: ptr::null_mut(),
        chunk_scratch: ptr::null_mut(),
        chunk_out: ptr::null_mut(),
    }),
    epoch: AtomicI32::new(0),
    next_task: AtomicI32::new(0),
    completed: AtomicI32::new(0),
    stop: AtomicI32::new(0),
    ready: AtomicI32::new(0),
}));

// Shared static worker pool; all access is synchronized via atomics/UnsafeCell.
#[inline(always)]
fn global_pool() -> &'static Pool {
    unsafe { &*G_POOL.0.get() }
}

static POOL_INITED: AtomicBool = AtomicBool::new(false);
static POOL_NWORKERS: AtomicI32 = AtomicI32::new(0);
static POOL_HANDLES: Mutex<Vec<JoinHandle<()>>> = Mutex::new(Vec::new());

// Start `nworkers` persistent background threads unless already running with that count.
fn pool_ensure(nworkers: i32) {
    if POOL_INITED.load(Ordering::Relaxed) && POOL_NWORKERS.load(Ordering::Relaxed) == nworkers {
        return;
    }
    pool_shutdown();
    let pool = global_pool();
    pool.epoch.store(0, Ordering::Relaxed);
    pool.next_task.store(0, Ordering::Relaxed);
    pool.completed.store(0, Ordering::Relaxed);
    pool.stop.store(0, Ordering::Relaxed);
    pool.ready.store(0, Ordering::Relaxed);
    unsafe {
        (*pool.shared.get()).ntasks = 0;
        (*pool.shared.get()).nworkers = nworkers;
    }
    POOL_NWORKERS.store(nworkers, Ordering::Relaxed);
    POOL_INITED.store(true, Ordering::Relaxed);
    // Each worker is assigned affinity slot id = i + 1; main thread keeps slot 0.
    {
        let mut handles = POOL_HANDLES.lock().unwrap();
        for i in 0..nworkers {
            let id = i + 1;
            let h = std::thread::Builder::new()
                .spawn(move || pool_worker(id))
                .expect("pthread_create failed");
            handles.push(h);
        }
    }
    // Wait until every worker has started and published ready.
    while pool.ready.load(Ordering::Acquire) < nworkers {
        spin_yield();
    }
}

// Signal all workers to exit and join them.
fn pool_shutdown() {
    if !POOL_INITED.swap(false, Ordering::Relaxed) {
        return;
    }
    let pool = global_pool();
    pool.stop.store(1, Ordering::Release);
    pool.epoch.fetch_add(1, Ordering::Release);
    let mut handles = POOL_HANDLES.lock().unwrap();
    for h in handles.drain(..) {
        let _ = h.join();
    }
}

// Worker loop: spin until epoch changes, drain claimed tasks, then release-store completion.
fn pool_worker(id: i32) {
    unsafe {
        set_self_affinity_slot(id);
        let pool = global_pool();
        pool.ready.fetch_add(1, Ordering::Release);
        let mut my_epoch = 0i32;
        loop {
            let e;
            // Spin until pool_submit Release-increments epoch to publish a batch.
            loop {
                let cur = pool.epoch.load(Ordering::Acquire);
                if cur != my_epoch {
                    e = cur;
                    break;
                }
                if pool.stop.load(Ordering::Acquire) != 0 {
                    return;
                }
                spin_yield();
            }
            my_epoch = e;
            if pool.stop.load(Ordering::Acquire) != 0 {
                return;
            }
            pool_drain(pool);
            // Release pairs with the Acquire loop in pool_submit (all tasks done).
            pool.completed.fetch_add(1, Ordering::Release);
        }
    }
}

// Claim tasks with an atomic fetch_add until the batch is exhausted (caller also helps).
#[inline]
unsafe fn pool_drain(pool: &Pool) {
    loop {
        let idx = pool.next_task.fetch_add(1, Ordering::Relaxed);
        let sh = &*pool.shared.get();
        if idx >= sh.ntasks {
            break;
        }
        let task = *sh.tasks.as_ptr().add(idx as usize);
        pool_run_task(pool, &task);
    }
}

// Publish a task batch, help drain it locally, then wait for every participant to finish.
unsafe fn pool_submit(pool: &Pool, ntasks: i32) {
    let sh = &mut *pool.shared.get();
    // Publish ntasks/tasks before the Release epoch bump wakes workers.
    sh.ntasks = ntasks;
    pool.next_task.store(0, Ordering::Relaxed);
    pool.completed.store(0, Ordering::Relaxed);
    pool.epoch.fetch_add(1, Ordering::Release);
    // The submitting thread also drains tasks, then waits for all participants.
    pool_drain(pool);
    pool.completed.fetch_add(1, Ordering::Release);
    let participants = sh.nworkers + 1;
    while pool.completed.load(Ordering::Acquire) < participants {
        spin_yield();
    }
}

// Dispatch task type: 0=merge, 1=copy, 2=chunk sort, 3=bubble chunk.
#[inline(always)]
unsafe fn pool_run_task(pool: &Pool, t: &PoolTask) {
    match t.typ {
        0 => merge_seq_to(t.src, t.dst, t.a0, t.a1, t.b0, t.b1, t.out0),
        1 => {
            copy_i32(t.dst.add(t.a0), t.src.add(t.a0), t.a1 - t.a0);
        }
        2 => {
            let sh = &*pool.shared.get();
            merge_sort_chunk_to(sh.chunk_a, sh.chunk_scratch, t.a0, t.a1, sh.chunk_out);
        }
        _ => {
            bubble_sort_p8_chunk(t.src as *mut i32, t.a0, t.be);
        }
    }
}

// ============================================================================
// 4. Parallel merge sort: NEON sorting networks, bitonic merges, merge tree
//    - small bases: 8/16-element sorting networks
//    - vector merges: 16/32/64/128/256-wide bitonic networks
//    - streaming merges: interleaved scalar/vector merge with merge-path splits
// ============================================================================

// Lane-selection masks (all-ones = choose this operand) and table-permute
// indices used by the 4-lane sorting/bitonic networks below.
const NET_M_ALT: uint32x4_t =
    unsafe { std::mem::transmute::<[u32; 4], uint32x4_t>([0, 0xffff_ffff, 0, 0xffff_ffff]) };
const NET_M_HI2: uint32x4_t =
    unsafe { std::mem::transmute::<[u32; 4], uint32x4_t>([0, 0, 0xffff_ffff, 0xffff_ffff]) };
const NET_M_L1: uint32x4_t =
    unsafe { std::mem::transmute::<[u32; 4], uint32x4_t>([0, 0xffff_ffff, 0, 0]) };
const NET_IDX_0213: uint8x16_t = unsafe {
    std::mem::transmute::<[u8; 16], uint8x16_t>([
        0, 1, 2, 3, 8, 9, 10, 11, 4, 5, 6, 7, 12, 13, 14, 15,
    ])
};
const BM4_IDX_LO: uint8x16_t = unsafe {
    std::mem::transmute::<[u8; 16], uint8x16_t>([
        0, 1, 2, 3, 16, 17, 18, 19, 8, 9, 10, 11, 24, 25, 26, 27,
    ])
};
const BM4_IDX_HI: uint8x16_t = unsafe {
    std::mem::transmute::<[u8; 16], uint8x16_t>([
        4, 5, 6, 7, 20, 21, 22, 23, 12, 13, 14, 15, 28, 29, 30, 31,
    ])
};

// Insertion sort for leftover tails shorter than the 16-element network width.
fn insertion_sort(a: *mut i32, lo: usize, hi: usize) {
    unsafe {
        for i in (lo + 1)..hi {
            let v = *a.add(i);
            let mut j = i;
            while j > lo && *a.add(j - 1) > v {
                *a.add(j) = *a.add(j - 1);
                j -= 1;
            }
            *a.add(j) = v;
        }
    }
}

// Sort four i32 lanes ascending using two compare-exchange stages and a table permute.
#[inline(always)]
unsafe fn sort4_asc(v: int32x4_t) -> int32x4_t {
    let mut t = vrev64q_s32(v);
    let mut mn = vminq_s32(v, t);
    let mut mx = vmaxq_s32(v, t);
    let mut v = vbslq_s32(NET_M_ALT, mx, mn);
    t = vextq_s32::<2>(v, v);
    mn = vminq_s32(v, t);
    mx = vmaxq_s32(v, t);
    v = vbslq_s32(NET_M_HI2, mx, mn);
    t = vreinterpretq_s32_u8(vqtbl1q_u8(vreinterpretq_u8_s32(v), NET_IDX_0213));
    mn = vminq_s32(v, t);
    mx = vmaxq_s32(v, t);
    vbslq_s32(NET_M_L1, mn, mx)
}

// Bitonic-merge a 4-lane vector into ascending order.
#[inline(always)]
unsafe fn bitonic_merge4_asc(p: &mut int32x4_t) {
    let mut v = *p;
    let t = vextq_s32::<2>(v, v);
    let mn = vminq_s32(v, t);
    let mx = vmaxq_s32(v, t);
    v = vbslq_s32(NET_M_HI2, mx, mn);
    let t2 = vrev64q_s32(v);
    let mn2 = vminq_s32(v, t2);
    let mx2 = vmaxq_s32(v, t2);
    *p = vbslq_s32(NET_M_ALT, mx2, mn2);
}

// Bitonic-merge two 4-lane vectors (8 values) into one sorted pair.
#[inline(always)]
unsafe fn bitonic_merge4_pair_asc(pa: &mut int32x4_t, pb: &mut int32x4_t) {
    let a = *pa;
    let b = *pb;
    let ad = vreinterpretq_u64_s32(a);
    let bd = vreinterpretq_u64_s32(b);
    let p = vreinterpretq_s32_u64(vtrn1q_u64(ad, bd));
    let q = vreinterpretq_s32_u64(vtrn2q_u64(ad, bd));
    let mn = vminq_s32(p, q);
    let mx = vmaxq_s32(p, q);
    let pp = vuzp1q_s32(mn, mx);
    let qq = vuzp2q_s32(mn, mx);
    let mn2 = vminq_s32(pp, qq);
    let mx2 = vmaxq_s32(pp, qq);
    let tv = uint8x16x2_t(vreinterpretq_u8_s32(mn2), vreinterpretq_u8_s32(mx2));
    *pa = vreinterpretq_s32_u8(vqtbl2q_u8(tv, BM4_IDX_LO));
    *pb = vreinterpretq_s32_u8(vqtbl2q_u8(tv, BM4_IDX_HI));
}

// Sort 8 values held as two 4-lane vectors (pure SIMD network).
#[inline(always)]
unsafe fn sort4_pair_asc(pa: &mut int32x4_t, pb: &mut int32x4_t) {
    let a0 = *pa;
    let b0 = *pb;
    let pp = vuzp1q_s32(a0, b0);
    let qq = vuzp2q_s32(a0, b0);
    let mn = vminq_s32(pp, qq);
    let mx = vmaxq_s32(pp, qq);
    let a = vzip1q_s32(mn, mx);
    let b = vzip2q_s32(mn, mx);
    let ad = vreinterpretq_u64_s32(a);
    let bd = vreinterpretq_u64_s32(b);
    let pp2 = vreinterpretq_s32_u64(vtrn1q_u64(ad, bd));
    let qq2 = vreinterpretq_s32_u64(vtrn2q_u64(ad, bd));
    let mn2 = vminq_s32(pp2, qq2);
    let mx2 = vmaxq_s32(pp2, qq2);
    let mnd = vreinterpretq_u64_s32(mn2);
    let mxd = vreinterpretq_u64_s32(mx2);
    let a2 = vreinterpretq_s32_u64(vtrn1q_u64(mnd, mxd));
    let b2 = vreinterpretq_s32_u64(vtrn2q_u64(mnd, mxd));
    let ta = vreinterpretq_s32_u8(vqtbl1q_u8(vreinterpretq_u8_s32(a2), NET_IDX_0213));
    let mn3 = vminq_s32(a2, ta);
    let mx3 = vmaxq_s32(a2, ta);
    *pa = vbslq_s32(NET_M_L1, mn3, mx3);
    let tb = vreinterpretq_s32_u8(vqtbl1q_u8(vreinterpretq_u8_s32(b2), NET_IDX_0213));
    let mn4 = vminq_s32(b2, tb);
    let mx4 = vmaxq_s32(b2, tb);
    *pb = vbslq_s32(NET_M_L1, mn4, mx4);
}

// Branchless scalar compare-exchange used by the 8/16-element networks.
#[inline(always)]
unsafe fn cs(a: &mut i32, b: &mut i32) {
    let x = *a;
    let y = *b;
    *a = if x < y { x } else { y };
    *b = if x < y { y } else { x };
}

// 8-element sorting network (compare-exchange stages); copies from src to dst.
#[inline(always)]
unsafe fn sort8_network_to(dst: *mut i32, p: *const i32) {
    let (mut v0, mut v1, mut v2, mut v3, mut v4, mut v5, mut v6, mut v7) = (
        *p,
        *p.add(1),
        *p.add(2),
        *p.add(3),
        *p.add(4),
        *p.add(5),
        *p.add(6),
        *p.add(7),
    );
    cs(&mut v0, &mut v1);
    cs(&mut v2, &mut v3);
    cs(&mut v4, &mut v5);
    cs(&mut v6, &mut v7);
    cs(&mut v0, &mut v2);
    cs(&mut v1, &mut v3);
    cs(&mut v4, &mut v6);
    cs(&mut v5, &mut v7);
    cs(&mut v1, &mut v2);
    cs(&mut v5, &mut v6);
    cs(&mut v0, &mut v4);
    cs(&mut v1, &mut v5);
    cs(&mut v2, &mut v6);
    cs(&mut v3, &mut v7);
    cs(&mut v2, &mut v4);
    cs(&mut v3, &mut v5);
    cs(&mut v1, &mut v2);
    cs(&mut v3, &mut v4);
    cs(&mut v5, &mut v6);
    *dst = v0;
    *dst.add(1) = v1;
    *dst.add(2) = v2;
    *dst.add(3) = v3;
    *dst.add(4) = v4;
    *dst.add(5) = v5;
    *dst.add(6) = v6;
    *dst.add(7) = v7;
}

// In-place wrapper for the 8-element sorting network.
#[inline(always)]
unsafe fn sort8_network(p: *mut i32) {
    sort8_network_to(p, p);
}

// 16-element sorting network: two 8-element halves then cross exchanges.
//   Written with local scalars so LLVM can keep the whole network in registers.
#[inline(always)]
unsafe fn sort16_network_to(dst: *mut i32, p: *const i32) {
    let mut v = [0i32; 16];
    for i in 0..16 {
        v[i] = *p.add(i);
    }
    macro_rules! cs16 {
        ($x:expr, $y:expr) => {{
            let a = v[$x];
            let b = v[$y];
            v[$x] = if a < b { a } else { b };
            v[$y] = if a < b { b } else { a };
        }};
    }
    cs16!(0, 1);
    cs16!(2, 3);
    cs16!(0, 2);
    cs16!(1, 3);
    cs16!(1, 2);
    cs16!(4, 5);
    cs16!(6, 7);
    cs16!(4, 6);
    cs16!(5, 7);
    cs16!(5, 6);
    cs16!(0, 4);
    cs16!(2, 6);
    cs16!(2, 4);
    cs16!(1, 5);
    cs16!(3, 7);
    cs16!(3, 5);
    cs16!(1, 2);
    cs16!(3, 4);
    cs16!(5, 6);
    cs16!(8, 9);
    cs16!(10, 11);
    cs16!(8, 10);
    cs16!(9, 11);
    cs16!(9, 10);
    cs16!(12, 13);
    cs16!(14, 15);
    cs16!(12, 14);
    cs16!(13, 15);
    cs16!(13, 14);
    cs16!(8, 12);
    cs16!(10, 14);
    cs16!(10, 12);
    cs16!(9, 13);
    cs16!(11, 15);
    cs16!(11, 13);
    cs16!(9, 10);
    cs16!(11, 12);
    cs16!(13, 14);
    cs16!(0, 8);
    cs16!(4, 12);
    cs16!(4, 8);
    cs16!(2, 10);
    cs16!(6, 14);
    cs16!(6, 10);
    cs16!(2, 4);
    cs16!(6, 8);
    cs16!(10, 12);
    cs16!(1, 9);
    cs16!(5, 13);
    cs16!(5, 9);
    cs16!(3, 11);
    cs16!(7, 15);
    cs16!(7, 11);
    cs16!(3, 5);
    cs16!(7, 9);
    cs16!(11, 13);
    cs16!(1, 2);
    cs16!(3, 4);
    cs16!(5, 6);
    cs16!(7, 8);
    cs16!(9, 10);
    cs16!(11, 12);
    cs16!(13, 14);
    for i in 0..16 {
        *dst.add(i) = v[i];
    }
}

// Sort each full 16-element block while copying from src to dst
// (separate pointers avoid aliasing checks).
#[inline(never)]
unsafe fn sort16_blocks(dst: *mut i32, src: *const i32, blen: usize) {
    let mut s = 0usize;
    while s + 16 <= blen {
        sort16_network_to(dst.add(s), src.add(s));
        s += 16;
    }
}

// In-place variant of `sort16_blocks` (dst == src).
#[inline(never)]
unsafe fn sort16_blocks_inplace(p: *mut i32, blen: usize) {
    let mut s = 0usize;
    while s + 16 <= blen {
        sort16_network_to(p.add(s), p.add(s));
        s += 16;
    }
}

// Reverse the order of the four i32 lanes in a vector.
#[inline(always)]
unsafe fn rev4_lanes(v: int32x4_t) -> int32x4_t {
    let v = vrev64q_s32(v);
    vextq_s32::<2>(v, v)
}

// Bitonic-merge four 4-lane vectors (16 values) into ascending order.
#[inline(always)]
unsafe fn bitonic_merge16_regs(
    v0: &mut int32x4_t,
    v1: &mut int32x4_t,
    v2: &mut int32x4_t,
    v3: &mut int32x4_t,
) {
    let a = *v0;
    let b = *v1;
    let c = *v2;
    let d = *v3;
    let t0 = vminq_s32(a, c);
    let t2 = vmaxq_s32(a, c);
    let t1 = vminq_s32(b, d);
    let t3 = vmaxq_s32(b, d);
    let mut u0 = vminq_s32(t0, t1);
    let mut u1 = vmaxq_s32(t0, t1);
    let mut u2 = vminq_s32(t2, t3);
    let mut u3 = vmaxq_s32(t2, t3);
    bitonic_merge4_pair_asc(&mut u0, &mut u1);
    bitonic_merge4_pair_asc(&mut u2, &mut u3);
    *v0 = u0;
    *v1 = u1;
    *v2 = u2;
    *v3 = u3;
}

// Merge two sorted 8-element runs into one sorted 16-element block.
#[inline(always)]
unsafe fn merge16_vec(dst: *mut i32, a: *const i32, b: *const i32) {
    let a0 = vld1q_s32(a);
    let a1 = vld1q_s32(a.add(4));
    let b0 = vld1q_s32(b);
    let b1 = vld1q_s32(b.add(4));
    let rb0 = rev4_lanes(b1);
    let rb1 = rev4_lanes(b0);
    let l0 = vminq_s32(a0, rb0);
    let h0 = vmaxq_s32(a0, rb0);
    let l1 = vminq_s32(a1, rb1);
    let h1 = vmaxq_s32(a1, rb1);
    let mut t0 = vminq_s32(l0, l1);
    let mut t1 = vmaxq_s32(l0, l1);
    bitonic_merge4_pair_asc(&mut t0, &mut t1);
    let mut u0 = vminq_s32(h0, h1);
    let mut u1 = vmaxq_s32(h0, h1);
    bitonic_merge4_pair_asc(&mut u0, &mut u1);
    vst1q_s32(dst, t0);
    vst1q_s32(dst.add(4), t1);
    vst1q_s32(dst.add(8), u0);
    vst1q_s32(dst.add(12), u1);
}

// Merge two sorted 16-element runs into one sorted 32-element block.
#[inline(always)]
unsafe fn merge32_vec(dst: *mut i32, a: *const i32, b: *const i32) {
    let a0 = vld1q_s32(a);
    let a1 = vld1q_s32(a.add(4));
    let a2 = vld1q_s32(a.add(8));
    let a3 = vld1q_s32(a.add(12));
    let b0 = vld1q_s32(b);
    let b1 = vld1q_s32(b.add(4));
    let b2 = vld1q_s32(b.add(8));
    let b3 = vld1q_s32(b.add(12));
    let rb0 = rev4_lanes(b3);
    let rb1 = rev4_lanes(b2);
    let rb2 = rev4_lanes(b1);
    let rb3 = rev4_lanes(b0);
    let mut l0 = vminq_s32(a0, rb0);
    let mut h0 = vmaxq_s32(a0, rb0);
    let mut l1 = vminq_s32(a1, rb1);
    let mut h1 = vmaxq_s32(a1, rb1);
    let mut l2 = vminq_s32(a2, rb2);
    let mut h2 = vmaxq_s32(a2, rb2);
    let mut l3 = vminq_s32(a3, rb3);
    let mut h3 = vmaxq_s32(a3, rb3);
    bitonic_merge16_regs(&mut l0, &mut l1, &mut l2, &mut l3);
    bitonic_merge16_regs(&mut h0, &mut h1, &mut h2, &mut h3);
    vst1q_s32(dst, l0);
    vst1q_s32(dst.add(4), l1);
    vst1q_s32(dst.add(8), l2);
    vst1q_s32(dst.add(12), l3);
    vst1q_s32(dst.add(16), h0);
    vst1q_s32(dst.add(20), h1);
    vst1q_s32(dst.add(24), h2);
    vst1q_s32(dst.add(28), h3);
}

// Compare-exchange two 4-lane vectors: $a gets lane-wise min, $b gets max.
macro_rules! cmpxchg_v {
    ($a:expr, $b:expr) => {{
        let lo = vminq_s32($a, $b);
        let hi = vmaxq_s32($a, $b);
        $a = lo;
        $b = hi;
    }};
}

// 32-element bitonic merge (eight 4-lane vectors): compare-exchange stages
// followed by four pair merges.
macro_rules! bitonic_merge32 {
    ($v0:expr, $v1:expr, $v2:expr, $v3:expr, $v4:expr, $v5:expr, $v6:expr, $v7:expr) => {{
        cmpxchg_v!($v0, $v4);
        cmpxchg_v!($v1, $v5);
        cmpxchg_v!($v2, $v6);
        cmpxchg_v!($v3, $v7);
        cmpxchg_v!($v0, $v2);
        cmpxchg_v!($v1, $v3);
        cmpxchg_v!($v4, $v6);
        cmpxchg_v!($v5, $v7);
        cmpxchg_v!($v0, $v1);
        cmpxchg_v!($v2, $v3);
        cmpxchg_v!($v4, $v5);
        cmpxchg_v!($v6, $v7);
        bitonic_merge4_pair_asc(&mut $v0, &mut $v1);
        bitonic_merge4_pair_asc(&mut $v2, &mut $v3);
        bitonic_merge4_pair_asc(&mut $v4, &mut $v5);
        bitonic_merge4_pair_asc(&mut $v6, &mut $v7);
    }};
}

// Merge two sorted 32-element runs into one sorted 64-element block via a bitonic network.
#[inline(always)]
unsafe fn merge64_vec(dst: *mut i32, a: *const i32, b: *const i32) {
    let a0 = vld1q_s32(a);
    let a1 = vld1q_s32(a.add(4));
    let a2 = vld1q_s32(a.add(8));
    let a3 = vld1q_s32(a.add(12));
    let a4 = vld1q_s32(a.add(16));
    let a5 = vld1q_s32(a.add(20));
    let a6 = vld1q_s32(a.add(24));
    let a7 = vld1q_s32(a.add(28));
    let b0 = rev4_lanes(vld1q_s32(b.add(28)));
    let b1 = rev4_lanes(vld1q_s32(b.add(24)));
    let b2 = rev4_lanes(vld1q_s32(b.add(20)));
    let b3 = rev4_lanes(vld1q_s32(b.add(16)));
    let b4 = rev4_lanes(vld1q_s32(b.add(12)));
    let b5 = rev4_lanes(vld1q_s32(b.add(8)));
    let b6 = rev4_lanes(vld1q_s32(b.add(4)));
    let b7 = rev4_lanes(vld1q_s32(b.add(0)));
    let mut l0 = vminq_s32(a0, b0);
    let mut h0 = vmaxq_s32(a0, b0);
    let mut l1 = vminq_s32(a1, b1);
    let mut h1 = vmaxq_s32(a1, b1);
    let mut l2 = vminq_s32(a2, b2);
    let mut h2 = vmaxq_s32(a2, b2);
    let mut l3 = vminq_s32(a3, b3);
    let mut h3 = vmaxq_s32(a3, b3);
    let mut l4 = vminq_s32(a4, b4);
    let mut h4 = vmaxq_s32(a4, b4);
    let mut l5 = vminq_s32(a5, b5);
    let mut h5 = vmaxq_s32(a5, b5);
    let mut l6 = vminq_s32(a6, b6);
    let mut h6 = vmaxq_s32(a6, b6);
    let mut l7 = vminq_s32(a7, b7);
    let mut h7 = vmaxq_s32(a7, b7);
    bitonic_merge32!(l0, l1, l2, l3, l4, l5, l6, l7);
    vst1q_s32(dst, l0);
    vst1q_s32(dst.add(4), l1);
    vst1q_s32(dst.add(8), l2);
    vst1q_s32(dst.add(12), l3);
    vst1q_s32(dst.add(16), l4);
    vst1q_s32(dst.add(20), l5);
    vst1q_s32(dst.add(24), l6);
    vst1q_s32(dst.add(28), l7);
    bitonic_merge32!(h0, h1, h2, h3, h4, h5, h6, h7);
    vst1q_s32(dst.add(32), h0);
    vst1q_s32(dst.add(36), h1);
    vst1q_s32(dst.add(40), h2);
    vst1q_s32(dst.add(44), h3);
    vst1q_s32(dst.add(48), h4);
    vst1q_s32(dst.add(52), h5);
    vst1q_s32(dst.add(56), h6);
    vst1q_s32(dst.add(60), h7);
}

// Bitonic-merge a 64-element bitonic sequence in place.
#[inline(always)]
unsafe fn bitonic_merge64_inplace(p: *mut i32) {
    let mut v0 = vld1q_s32(p);
    let mut v1 = vld1q_s32(p.add(4));
    let mut v2 = vld1q_s32(p.add(8));
    let mut v3 = vld1q_s32(p.add(12));
    let mut v4 = vld1q_s32(p.add(16));
    let mut v5 = vld1q_s32(p.add(20));
    let mut v6 = vld1q_s32(p.add(24));
    let mut v7 = vld1q_s32(p.add(28));
    let mut v8 = vld1q_s32(p.add(32));
    let mut v9 = vld1q_s32(p.add(36));
    let mut v10 = vld1q_s32(p.add(40));
    let mut v11 = vld1q_s32(p.add(44));
    let mut v12 = vld1q_s32(p.add(48));
    let mut v13 = vld1q_s32(p.add(52));
    let mut v14 = vld1q_s32(p.add(56));
    let mut v15 = vld1q_s32(p.add(60));
    cmpxchg_v!(v0, v8);
    cmpxchg_v!(v1, v9);
    cmpxchg_v!(v2, v10);
    cmpxchg_v!(v3, v11);
    cmpxchg_v!(v4, v12);
    cmpxchg_v!(v5, v13);
    cmpxchg_v!(v6, v14);
    cmpxchg_v!(v7, v15);
    bitonic_merge32!(v0, v1, v2, v3, v4, v5, v6, v7);
    bitonic_merge32!(v8, v9, v10, v11, v12, v13, v14, v15);
    vst1q_s32(p, v0);
    vst1q_s32(p.add(4), v1);
    vst1q_s32(p.add(8), v2);
    vst1q_s32(p.add(12), v3);
    vst1q_s32(p.add(16), v4);
    vst1q_s32(p.add(20), v5);
    vst1q_s32(p.add(24), v6);
    vst1q_s32(p.add(28), v7);
    vst1q_s32(p.add(32), v8);
    vst1q_s32(p.add(36), v9);
    vst1q_s32(p.add(40), v10);
    vst1q_s32(p.add(44), v11);
    vst1q_s32(p.add(48), v12);
    vst1q_s32(p.add(52), v13);
    vst1q_s32(p.add(56), v14);
    vst1q_s32(p.add(60), v15);
}

// Merge two sorted 64-element runs into one sorted 128-element block.
#[inline(always)]
unsafe fn merge128_vec(dst: *mut i32, a: *const i32, b: *const i32) {
    for i in 0..16usize {
        let av = vld1q_s32(a.add(4 * i));
        let bv = rev4_lanes(vld1q_s32(b.add(4 * (15 - i))));
        vst1q_s32(dst.add(4 * i), vminq_s32(av, bv));
        vst1q_s32(dst.add(64 + 4 * i), vmaxq_s32(av, bv));
    }
    bitonic_merge64_inplace(dst);
    bitonic_merge64_inplace(dst.add(64));
}

// Merge two sorted 128-element runs into one sorted 256-element block.
#[inline(always)]
unsafe fn merge256_vec(dst: *mut i32, a: *const i32, b: *const i32) {
    for i in 0..32usize {
        let av = vld1q_s32(a.add(4 * i));
        let bv = rev4_lanes(vld1q_s32(b.add(4 * (31 - i))));
        vst1q_s32(dst.add(4 * i), vminq_s32(av, bv));
        vst1q_s32(dst.add(128 + 4 * i), vmaxq_s32(av, bv));
    }
    for half in 0..2usize {
        let p = dst.add(128 * half);
        for i in 0..16usize {
            let va = vld1q_s32(p.add(4 * i));
            let vb = vld1q_s32(p.add(64 + 4 * i));
            vst1q_s32(p.add(4 * i), vminq_s32(va, vb));
            vst1q_s32(p.add(64 + 4 * i), vmaxq_s32(va, vb));
        }
        bitonic_merge64_inplace(p);
        bitonic_merge64_inplace(p.add(64));
    }
}

// Bitonic-merge a bitonic array of `n` (power-of-two-style multiple of 64) in place.
#[inline(always)]
unsafe fn bitonic_merge_n_inplace(p: *mut i32, n: usize) {
    let mut dist = n >> 1;
    while dist >= 64 {
        let mut base = 0usize;
        while base < n {
            let mut i = 0usize;
            while i < dist {
                let va = vld1q_s32(p.add(base + i));
                let vb = vld1q_s32(p.add(base + dist + i));
                vst1q_s32(p.add(base + i), vminq_s32(va, vb));
                vst1q_s32(p.add(base + dist + i), vmaxq_s32(va, vb));
                i += 4;
            }
            base += 2 * dist;
        }
        dist >>= 1;
    }
    let mut b = 0usize;
    while b < n {
        bitonic_merge64_inplace(p.add(b));
        b += 64;
    }
}

// Merge two sorted runs of length `l` (multiple of 64) using bitonic stages.
#[inline(always)]
unsafe fn merge_vec_n(dst: *mut i32, a: *const i32, b: *const i32, l: usize) {
    let mut i = 0usize;
    while i < l {
        let av = vld1q_s32(a.add(i));
        let bv = rev4_lanes(vld1q_s32(b.add(l - 4 - i)));
        vst1q_s32(dst.add(i), vminq_s32(av, bv));
        vst1q_s32(dst.add(l + i), vmaxq_s32(av, bv));
        i += 4;
    }
    bitonic_merge_n_inplace(dst, l);
    bitonic_merge_n_inplace(dst.add(l), l);
}

// Branchless two-pointer merge of src[a0..a1) and src[b0..b1) into dst[out0..).
#[inline(always)]
unsafe fn merge_range_seq(
    src: *const i32,
    dst: *mut i32,
    a0: usize,
    a1: usize,
    b0: usize,
    b1: usize,
    out0: usize,
) {
    let mut i = a0;
    let mut j = b0;
    let mut k = out0;
    while i < a1 && j < b1 {
        let take_a = (*src.add(i) <= *src.add(j)) as usize;
        *dst.add(k) = if take_a != 0 {
            *src.add(i)
        } else {
            *src.add(j)
        };
        k += 1;
        i += take_a;
        j += 1 - take_a;
    }
    while i < a1 {
        *dst.add(k) = *src.add(i);
        k += 1;
        i += 1;
    }
    while j < b1 {
        *dst.add(k) = *src.add(j);
        k += 1;
        j += 1;
    }
}

// Binary-search the merge path: split the first `left_total` outputs between A and B.
#[inline(always)]
unsafe fn merge_path_find(
    src: *const i32,
    a0: usize,
    a1: usize,
    b0: usize,
    b1: usize,
    left_total: usize,
) -> (usize, usize) {
    let len_a = a1 - a0;
    let len_b = b1 - b0;
    let mut low = if left_total > len_b {
        left_total - len_b
    } else {
        0
    };
    let mut high = if left_total < len_a {
        left_total
    } else {
        len_a
    };
    while low < high {
        let x = low + ((high - low) >> 1);
        let y = left_total - x;
        let lt = *src.add(a0 + x) < *src.add(b0 + y - 1);
        if lt {
            low = x + 1;
        } else {
            high = x;
        }
    }
    (low, left_total - low)
}

// Two-way interleaved scalar merge: split via merge path so two independent
// chains hide load-to-use latency.
#[inline(never)]
unsafe fn merge_seq_2w(
    src: *const i32,
    dst: *mut i32,
    a0: usize,
    a1: usize,
    b0: usize,
    b1: usize,
    out0: usize,
) {
    let total = (a1 - a0) + (b1 - b0);
    let half = total / 2;
    let (x, y) = merge_path_find(src, a0, a1, b0, b1, half);
    let mut il = a0;
    let al = a0 + x;
    let mut jl = b0;
    let bl = b0 + y;
    let mut kl = out0;
    let mut ir = a0 + x;
    let ar = a1;
    let mut jr = b0 + y;
    let br = b1;
    let mut kr = out0 + half;
    while il < al && jl < bl && ir < ar && jr < br {
        let t0 = (*src.add(il) <= *src.add(jl)) as usize;
        *dst.add(kl) = if t0 != 0 { *src.add(il) } else { *src.add(jl) };
        kl += 1;
        il += t0;
        jl += 1 - t0;
        let t1 = (*src.add(ir) <= *src.add(jr)) as usize;
        *dst.add(kr) = if t1 != 0 { *src.add(ir) } else { *src.add(jr) };
        kr += 1;
        ir += t1;
        jr += 1 - t1;
    }
    merge_range_seq(src, dst, il, al, jl, bl, kl);
    merge_range_seq(src, dst, ir, ar, jr, br, kr);
}

// Threshold (in elements) above which merge_seq_to uses the 4-way vector merge.
static G_M4_MIN_TOTAL: AtomicUsize = AtomicUsize::new(128);
// Read the global threshold at which the vector-friendly 4-way merge kicks in.
#[inline(always)]
fn m4_min_total() -> usize {
    G_M4_MIN_TOTAL.load(Ordering::Relaxed)
}
// Update the 4-way merge threshold (set per chunk size before sorting).
#[inline(always)]
fn set_m4_min_total(v: usize) {
    G_M4_MIN_TOTAL.store(v, Ordering::Relaxed);
}

// Sequential merge with adaptive strategy:
//   - small merges: scalar branchless merge
//   - medium: 2-way interleaved merge
//   - large: 4-way interleaved SIMD-assisted merge with merge-path splits
#[inline(never)]
unsafe fn merge_seq_to(
    src: *const i32,
    dst: *mut i32,
    a0: usize,
    a1: usize,
    b0: usize,
    b1: usize,
    out0: usize,
) {
    let total = (a1 - a0) + (b1 - b0);
    if total < 32 {
        merge_range_seq(src, dst, a0, a1, b0, b1, out0);
        return;
    }
    if total < m4_min_total() {
        merge_seq_2w(src, dst, a0, a1, b0, b1, out0);
        return;
    }
    let mut p1 = total / 4;
    let mut p2 = total / 2;
    let mut p3 = total - total / 4;
    if total >= 4 * 4 * 4 {
        p1 &= !3usize;
        p2 &= !3usize;
        p3 &= !3usize;
    }
    let (x1, y1) = merge_path_find(src, a0, a1, b0, b1, p1);
    let (x2, y2) = merge_path_find(src, a0, a1, b0, b1, p2);
    let (x3, y3) = merge_path_find(src, a0, a1, b0, b1, p3);
    let mut p0a = src.add(a0);
    let e0a = src.add(a0 + x1);
    let mut p0b = src.add(b0);
    let e0b = src.add(b0 + y1);
    let mut p1a = e0a;
    let e1a = src.add(a0 + x2);
    let mut p1b = e0b;
    let e1b = src.add(b0 + y2);
    let mut p2a = e1a;
    let e2a = src.add(a0 + x3);
    let mut p2b = e1b;
    let e2b = src.add(b0 + y3);
    let mut p3a = e2a;
    let e3a = src.add(a1);
    let mut p3b = e2b;
    let e3b = src.add(b1);
    let mut k0p = dst.add(out0);
    let mut k1p = dst.add(out0 + p1);
    let mut k2p = dst.add(out0 + p2);
    let mut k3p = dst.add(out0 + p3);
    if e0a.offset_from(p0a) >= 8
        && e0b.offset_from(p0b) >= 8
        && e1a.offset_from(p1a) >= 8
        && e1b.offset_from(p1b) >= 8
        && e2a.offset_from(p2a) >= 8
        && e2b.offset_from(p2b) >= 8
        && e3a.offset_from(p3a) >= 8
        && e3b.offset_from(p3b) >= 8
    {
        let l0a = e0a.sub(8);
        let l0b = e0b.sub(8);
        let l1a = e1a.sub(8);
        let l1b = e1b.sub(8);
        let l2a = e2a.sub(8);
        let l2b = e2b.sub(8);
        let l3a = e3a.sub(8);
        let l3b = e3b.sub(8);
        macro_rules! merge_step {
            ($pa:expr, $pb:expr, $kp:expr) => {{
                let a0v = vld1q_s32($pa);
                let a1v = vld1q_s32($pa.add(4));
                let b0v = vld1q_s32($pb);
                let b1v = vld1q_s32($pb.add(4));
                let rb0 = rev4_lanes(b1v);
                let rb1 = rev4_lanes(b0v);
                let m0 = vminq_s32(a0v, rb0);
                let m1 = vminq_s32(a1v, rb1);
                let mut lo = vminq_s32(m0, m1);
                let mut hi = vmaxq_s32(m0, m1);
                bitonic_merge4_pair_asc(&mut lo, &mut hi);
                vst1q_s32($kp, lo);
                vst1q_s32($kp.add(4), hi);
                let c0 = vcgeq_s32(rb0, a0v);
                let c1 = vcgeq_s32(rb1, a1v);
                let nx = vaddvq_s32(vreinterpretq_s32_u32(vaddq_u32(c0, c1)));
                $pa = $pa.offset(-(nx as isize));
                $pb = $pb.offset((8 + nx) as isize);
                $kp = $kp.add(8);
            }};
        }
        loop {
            if !(p0a <= l0a
                && p0b <= l0b
                && p1a <= l1a
                && p1b <= l1b
                && p2a <= l2a
                && p2b <= l2b
                && p3a <= l3a
                && p3b <= l3b)
            {
                break;
            }
            merge_step!(p0a, p0b, k0p);
            merge_step!(p1a, p1b, k1p);
            merge_step!(p2a, p2b, k2p);
            merge_step!(p3a, p3b, k3p);
        }
    }
    let idx = |p: *const i32, base: *const i32| -> usize {
        ((p as usize) - (base as usize)) / std::mem::size_of::<i32>()
    };
    merge_range_seq(
        src,
        dst,
        idx(p0a, src),
        idx(e0a, src),
        idx(p0b, src),
        idx(e0b, src),
        idx(k0p, dst),
    );
    merge_range_seq(
        src,
        dst,
        idx(p1a, src),
        idx(e1a, src),
        idx(p1b, src),
        idx(e1b, src),
        idx(k1p, dst),
    );
    merge_range_seq(
        src,
        dst,
        idx(p2a, src),
        idx(e2a, src),
        idx(p2b, src),
        idx(e2b, src),
        idx(k2p, dst),
    );
    merge_range_seq(
        src,
        dst,
        idx(p3a, src),
        idx(e3a, src),
        idx(p3b, src),
        idx(e3b, src),
        idx(k3p, dst),
    );
}

// Sort one block bottom-up: 16-element networks, then merge levels using
// specializations for widths 8..256.
unsafe fn merge_sort_block_to(
    a: *mut i32,
    scratch: *mut i32,
    lo: usize,
    blen: usize,
    target: *mut i32,
) {
    if blen == 0 {
        return;
    }
    if blen == 1 {
        if target != a {
            *target.add(lo) = *a.add(lo);
        }
        return;
    }
    let other = if target == a { scratch } else { a };
    let run = MERGE_INSERTION_RUN;
    let mut levels = 0i32;
    let mut w = run;
    while w < blen {
        levels += 1;
        w *= 2;
    }
    // Choose the starting ping-pong buffer so the final pass lands in `target`.
    let init = if (levels & 1) != 0 { other } else { target };
    let mut start = 0usize;
    // Sort full 16-element bases first (separate dst/src variants help LLVM).
    if init == a {
        sort16_blocks_inplace(a.add(lo), blen);
    } else {
        sort16_blocks(init.add(lo), a.add(lo), blen);
    }
    while start + run <= blen {
        start += run;
    }
    // Sort the remaining tail shorter than one base run.
    if start < blen {
        if init == a {
            insertion_sort(a, lo + start, lo + blen);
        } else {
            copy_i32(init.add(lo + start), a.add(lo + start), blen - start);
            insertion_sort(init, lo + start, lo + blen);
        }
    }
    let mut src = init;
    let mut dst = if init == target { other } else { target };
    let mut width = run;
    while width < blen {
        let mut left = 0usize;
        // Each width has a specialized vector merge; tail falls to merge_seq_to.
        if width == 8 {
            while left + 16 <= blen {
                merge16_vec(
                    dst.add(lo + left),
                    src.add(lo + left),
                    src.add(lo + left + 8),
                );
                left += 16;
            }
        } else if width == 16 {
            while left + 32 <= blen {
                merge32_vec(
                    dst.add(lo + left),
                    src.add(lo + left),
                    src.add(lo + left + 16),
                );
                left += 32;
            }
        } else if width == 32 {
            while left + 64 <= blen {
                merge64_vec(
                    dst.add(lo + left),
                    src.add(lo + left),
                    src.add(lo + left + 32),
                );
                left += 64;
            }
        } else if width == 64 {
            while left + 128 <= blen {
                merge128_vec(
                    dst.add(lo + left),
                    src.add(lo + left),
                    src.add(lo + left + 64),
                );
                left += 128;
            }
        } else if width == 128 {
            while left + 256 <= blen {
                merge256_vec(
                    dst.add(lo + left),
                    src.add(lo + left),
                    src.add(lo + left + 128),
                );
                left += 256;
            }
        } else if width == 256 {
            while left + 512 <= blen {
                merge_vec_n(
                    dst.add(lo + left),
                    src.add(lo + left),
                    src.add(lo + left + 256),
                    256,
                );
                left += 512;
            }
        } else {
            while left < blen {
                let mid = if left + width < blen {
                    left + width
                } else {
                    blen
                };
                let right = if left + 2 * width < blen {
                    left + 2 * width
                } else {
                    blen
                };
                if mid >= right {
                    copy_i32(dst.add(lo + left), src.add(lo + left), right - left);
                } else {
                    merge_seq_to(
                        src,
                        dst,
                        lo + left,
                        lo + mid,
                        lo + mid,
                        lo + right,
                        lo + left,
                    );
                }
                left += 2 * width;
            }
        }
        while left < blen {
            let mid = if left + width < blen {
                left + width
            } else {
                blen
            };
            let right = if left + 2 * width < blen {
                left + 2 * width
            } else {
                blen
            };
            if mid >= right {
                copy_i32(dst.add(lo + left), src.add(lo + left), right - left);
            } else {
                merge_seq_to(
                    src,
                    dst,
                    lo + left,
                    lo + mid,
                    lo + mid,
                    lo + right,
                    lo + left,
                );
            }
            left += 2 * width;
        }
        let swap = src;
        src = dst;
        dst = swap;
        width *= 2;
    }
    let _ = init;
}

// Sort a whole chunk: split into blocks, ping-pong buffers according to
// merge-tree height, then merge levels.
unsafe fn merge_sort_chunk_to(
    a: *mut i32,
    scratch: *mut i32,
    lo: usize,
    hi: usize,
    outbuf: *mut i32,
) {
    let n = hi - lo;
    if n < 2 {
        if outbuf != a && n == 1 {
            *outbuf.add(lo) = *a.add(lo);
        }
        return;
    }
    set_m4_min_total(if n <= 50000 { 64 } else { 128 });
    let mut t0 = 8192usize;
    if t0 > n {
        t0 = n;
    }
    // Count merge-tree levels to pick the initial ping-pong buffer.
    let mut lt = 0i32;
    let mut w = t0;
    while w < n {
        lt += 1;
        w *= 2;
    }
    let alt = if outbuf == a { scratch } else { a };
    let init = if (lt & 1) != 0 { alt } else { outbuf };
    // Sort blocks of up to 8192 elements, then merge levels across the chunk.
    let mut b = 0usize;
    while b < n {
        let blen = if n - b < t0 { n - b } else { t0 };
        merge_sort_block_to(a, scratch, lo + b, blen, init);
        b += t0;
    }
    let mut src = init;
    let mut dst = if init == a { scratch } else { a };
    let mut width = t0;
    while width < n {
        let mut left = 0usize;
        while left < n {
            let mid = if left + width < n { left + width } else { n };
            let right = if left + 2 * width < n {
                left + 2 * width
            } else {
                n
            };
            if mid >= right {
                // No right partner: copy the leftover run unchanged.
                copy_i32(dst.add(lo + left), src.add(lo + left), right - left);
            } else if width == 32 && right - left == 64 {
                merge64_vec(dst.add(lo + left), src.add(lo + left), src.add(lo + mid));
            } else if width == 64 && right - left == 128 {
                merge128_vec(dst.add(lo + left), src.add(lo + left), src.add(lo + mid));
            } else if width == 128 && right - left == 256 {
                merge256_vec(dst.add(lo + left), src.add(lo + left), src.add(lo + mid));
            } else if width == 256 && right - left == 512 {
                merge_vec_n(
                    dst.add(lo + left),
                    src.add(lo + left),
                    src.add(lo + mid),
                    256,
                );
            } else {
                merge_seq_to(
                    src,
                    dst,
                    lo + left,
                    lo + mid,
                    lo + mid,
                    lo + right,
                    lo + left,
                );
            }
            left += 2 * width;
        }
        let swap = src;
        src = dst;
        dst = swap;
        width *= 2;
    }
    // Ensure result lands in the requested output buffer.
    if src != outbuf {
        copy_i32(outbuf.add(lo), src.add(lo), n);
    }
}

// Sort a chunk in place (output buffer == input buffer).
unsafe fn merge_sort_chunk(a: *mut i32, scratch: *mut i32, lo: usize, hi: usize) {
    merge_sort_chunk_to(a, scratch, lo, hi, a);
}

// ============================================================================
// Parallel merge tree: k-way runs merged pairwise via pooled sub-merges
// ============================================================================

// Merge `k0` sorted runs pairwise across merge-tree levels using pooled sub-merges.
//   Each pair merge is cut via merge-path searches into balanced tasks; odd runs are copied.
unsafe fn merge_runs_pooled_from(
    a: *mut i32,
    n: usize,
    k0: i32,
    bounds_in: *const usize,
    tmp: *mut i32,
    p: &Pool,
    init_buf: *mut i32,
) {
    set_m4_min_total(if n <= 250000 { 64 } else { 128 });
    let mut bounds = [0usize; MAX_THREADS + 1];
    for i in 0..=(k0 as usize) {
        bounds[i] = *bounds_in.add(i);
    }
    let t_budget = k0;
    let mut k = k0;
    if k <= 1 {
        return;
    }
    let mut src = init_buf;
    let mut dst = if init_buf == a { tmp } else { a };
    while k > 1 {
        let mut new_bounds = [0usize; MAX_THREADS + 1];
        let npairs = (k / 2) as usize;
        let odd = k & 1;
        let mut have_odd = false;
        if odd != 0 && bounds[k as usize] > bounds[(k - 1) as usize] {
            have_odd = true;
        }
        let mut pair_len = [0usize; MAX_THREADS];
        let mut total_pair_len = 0usize;
        for j in 0..npairs {
            pair_len[j] = bounds[2 * j + 2] - bounds[2 * j];
            total_pair_len += pair_len[j];
        }
        // Distribute worker slots across pairs proportionally to pair length;
        // reserve one slot for copying an odd leftover run.
        let mut budget = t_budget - if have_odd { 1 } else { 0 };
        if (budget as usize) < npairs {
            budget = npairs as i32;
        }
        let mut ntasks = 0i32;
        let mut rem_budget = budget;
        let mut rem_len = total_pair_len;
        new_bounds[0] = bounds[0];
        for j in 0..npairs {
            let lo = bounds[2 * j];
            let mid = bounds[2 * j + 1];
            let hi = bounds[2 * j + 2];
            new_bounds[j + 1] = hi;
            let mut pj: i32;
            if j == npairs - 1 {
                pj = rem_budget;
            } else {
                pj = ((rem_budget as i64 * pair_len[j] as i64)
                    / if rem_len != 0 { rem_len as i64 } else { 1 }) as i32;
                if pj < 1 {
                    pj = 1;
                }
                let max_for_rest = rem_budget - (npairs - 1 - j) as i32;
                if pj > max_for_rest {
                    pj = max_for_rest;
                }
            }
            // Avoid over-splitting tiny pairs; keep at least 256 elements/task.
            let mut cap = (pair_len[j] / 256) as i32;
            if cap < 1 {
                cap = 1;
            }
            if pj > cap {
                pj = cap;
            }
            if pj > (MAX_POOL_TASKS - ntasks as usize - 2) as i32 {
                pj = (MAX_POOL_TASKS - ntasks as usize - 2) as i32;
            }
            if pj < 1 {
                pj = 1;
            }
            rem_budget -= pj;
            rem_len -= pair_len[j];
            let len_a = mid - lo;
            let len_b = hi - mid;
            let total = len_a + len_b;
            let mut prev_x = 0usize;
            let mut prev_y = 0usize;
            let mut prev_cum = 0usize;
            let mut t = 1i32;
            while t <= pj {
                let x;
                let y;
                let cum;
                if t == pj {
                    x = len_a;
                    y = len_b;
                    cum = total;
                } else {
                    // Align merge-path cut points to 4 elements when large enough
                    // so vector loads stay aligned.
                    let mut c = total * (t as usize) / (pj as usize);
                    if total >= (pj as usize + 1) * 4 * 4 {
                        c &= !3usize;
                    }
                    let (xx, yy) = merge_path_find(src, lo, mid, mid, hi, c);
                    x = xx;
                    y = yy;
                    cum = c;
                }
                let tk = (*p.shared.get()).tasks.as_mut_ptr().add(ntasks as usize);
                ptr::write(
                    tk,
                    PoolTask {
                        typ: 0,
                        src,
                        dst,
                        a0: lo + prev_x,
                        a1: lo + x,
                        b0: mid + prev_y,
                        b1: mid + y,
                        out0: lo + prev_cum,
                        be: ptr::null_mut(),
                        bo: ptr::null_mut(),
                    },
                );
                ntasks += 1;
                prev_x = x;
                prev_y = y;
                prev_cum = cum;
                t += 1;
            }
        }
        // Odd final run is preserved by a copy task into the next buffer.
        let mut new_k = npairs as i32;
        if have_odd {
            let lo = bounds[(k - 1) as usize];
            let hi = bounds[k as usize];
            new_bounds[new_k as usize + 1] = hi;
            new_k += 1;
            let tk = (*p.shared.get()).tasks.as_mut_ptr().add(ntasks as usize);
            ptr::write(
                tk,
                PoolTask {
                    typ: 1,
                    src,
                    dst,
                    a0: lo,
                    a1: hi,
                    b0: 0,
                    b1: 0,
                    out0: 0,
                    be: ptr::null_mut(),
                    bo: ptr::null_mut(),
                },
            );
            ntasks += 1;
        }
        // Run this merge level, then swap src/dst for the next level.
        pool_submit(p, ntasks);
        k = new_k;
        for i in 0..=(k as usize) {
            bounds[i] = new_bounds[i];
        }
        let swap = src;
        src = dst;
        dst = swap;
    }
    if src != a {
        copy_i32(a, src, n);
    }
}

// Merge k runs in parallel starting from buffer `a`.
unsafe fn merge_runs_pooled(
    a: *mut i32,
    n: usize,
    k0: i32,
    bounds_in: *const usize,
    tmp: *mut i32,
    p: &Pool,
) {
    merge_runs_pooled_from(a, n, k0, bounds_in, tmp, p, a);
}

// Public parallel run-merger used by the bubble sort path.
unsafe fn merge_sorted_runs_parallel(
    a: *mut i32,
    n: usize,
    k: i32,
    bounds_in: *const usize,
    tmp: *mut i32,
) {
    if k <= 1 {
        return;
    }
    pool_ensure(k - 1);
    let p = global_pool();
    merge_runs_pooled(a, n, k, bounds_in, tmp, p);
}

// Reusable merge scratch buffer (malloc'd once, grown on demand) so repeated
// benchmark calls avoid mmap/munmap and first-touch page faults inside timing.
static mut G_MERGE_SCRATCH: *mut i32 = ptr::null_mut();
static mut G_MERGE_SCRATCH_CAP: usize = 0;

// Ensure the reusable merge scratch buffer has capacity for `n` elements.
unsafe fn merge_prepare(n: usize) {
    if n <= G_MERGE_SCRATCH_CAP {
        return;
    }
    free(G_MERGE_SCRATCH as *mut c_void);
    let p = malloc(n * std::mem::size_of::<i32>()) as *mut i32;
    if p.is_null() {
        eprintln!("out of memory");
        std::process::exit(1);
    }
    G_MERGE_SCRATCH = p;
    G_MERGE_SCRATCH_CAP = n;
}

// Parallel merge sort: choose chunk count/bounds, sort chunks via pool, then merge runs pairwise.
unsafe fn merge_sort_parallel(a: *mut i32, n: usize, mut nthreads: i32) {
    if n < 2 {
        return;
    }
    if nthreads < 1 {
        nthreads = 1;
    }
    if nthreads as usize > MAX_THREADS {
        nthreads = MAX_THREADS as i32;
    }
    merge_prepare(n);
    let tmp = G_MERGE_SCRATCH;
    // One chunk per thread, clamped; extra chunks give the pool finer load balance.
    let mut k: i32;
    if nthreads == 1 {
        k = 1;
    } else {
        k = if n < 150000 {
            8
        } else if n < 400000 {
            16
        } else {
            32
        };
        if k as usize > MAX_THREADS {
            k = MAX_THREADS as i32;
        }
        if k as usize > n {
            k = n as i32;
        }
    }
    // Partition input; align chunk boundaries to 16 elements when possible.
    let mut bounds = [0usize; MAX_THREADS + 1];
    if k > 1 && n >= (k as usize) * 16 * 4 {
        bounds[0] = 0;
        for i in 1..k as usize {
            let mut b = (n * i / k as usize) & !15usize;
            if b <= bounds[i - 1] {
                b = bounds[i - 1] + 16;
            }
            if b > n {
                b = n;
            }
            bounds[i] = b;
        }
        bounds[k as usize] = n;
    } else {
        for i in 0..=(k as usize) {
            bounds[i] = n * i / k as usize;
        }
    }
    if k == 1 {
        merge_sort_chunk(a, tmp, 0, n);
        return;
    }
    let mut nworkers = (if nthreads < k { nthreads } else { k }) - 1;
    if nworkers < 0 {
        nworkers = 0;
    }
    pool_ensure(nworkers);
    set_self_affinity_slot(0);
    let pool = global_pool();
    // Count merge-tree levels to determine which buffer chunks must start in.
    let mut levels = 0i32;
    let mut kk = k;
    while kk > 1 {
        levels += 1;
        kk = (kk + 1) / 2;
    }
    let init_buf = if (levels & 1) != 0 { tmp } else { a };
    // Publish chunk-sort context and one task per chunk.
    {
        let sh = &mut *pool.shared.get();
        sh.chunk_a = a;
        sh.chunk_scratch = tmp;
        sh.chunk_out = init_buf;
        for i in 0..k as usize {
            ptr::write(
                sh.tasks.as_mut_ptr().add(i),
                PoolTask {
                    typ: 2,
                    src: ptr::null(),
                    dst: ptr::null_mut(),
                    a0: bounds[i],
                    a1: bounds[i + 1],
                    b0: 0,
                    b1: 0,
                    out0: 0,
                    be: ptr::null_mut(),
                    bo: ptr::null_mut(),
                },
            );
        }
    }
    // Sort chunks in parallel, then merge the sorted runs pairwise in parallel.
    pool_submit(pool, k);
    merge_runs_pooled_from(a, n, k, bounds.as_ptr(), tmp, pool, init_buf);
}

// ============================================================================
// Parallel bubble sort driver (mmap buffers + pooled chunks + parallel merge)
// ============================================================================

// Parallel bubble sort: mmap aligned per-chunk SIMD buffers, sort chunks in pool, then merge runs.
unsafe fn bubble_sort_parallel(a: *mut i32, n: usize, mut nthreads: i32) {
    if n < 2 {
        return;
    }
    if nthreads < 1 {
        nthreads = 1;
    }
    if nthreads as usize > MAX_THREADS {
        nthreads = MAX_THREADS as i32;
    }
    let mut k = nthreads;
    if k as usize > n {
        k = n as i32;
    }
    // Equal-sized chunks; each gets its own aligned mmap'd transposition buffer.
    let mut bounds = [0usize; MAX_THREADS + 1];
    for i in 0..=(k as usize) {
        bounds[i] = n * i / k as usize;
    }
    let mut maps = [ptr::null_mut::<c_void>(); MAX_THREADS];
    let mut maplen = [0usize; MAX_THREADS];
    pool_ensure(k - 1);
    set_self_affinity_slot(0);
    let pool = global_pool();
    for i in 0..k as usize {
        let len = bounds[i + 1] - bounds[i];
        let mut g = (len + BP - 1) / BP;
        if g < 4 {
            g = 4;
        }
        let v_count = (g + 3) / 4;
        let blocks = v_count + BBK + 4;
        let ints = blocks * BP * 4;
        let mut bytes = ints * std::mem::size_of::<i32>() + 64;
        bytes = (bytes + 4095) & !4095usize;
        let mp = mmap(
            ptr::null_mut(),
            bytes,
            PROT_READ | PROT_WRITE,
            MAP_PRIVATE | MAP_ANONYMOUS,
            -1,
            0,
        );
        if mp as usize == usize::MAX {
            eprintln!("out of memory");
            std::process::exit(1);
        }
        maps[i] = mp;
        maplen[i] = bytes;
        // Align the cache-line-friendly base inside the mmap'd region.
        let base = (((mp as usize) + 63) & !63usize) as *mut i32;
        let sh = &mut *pool.shared.get();
        ptr::write(
            sh.tasks.as_mut_ptr().add(i),
            PoolTask {
                typ: 3,
                src: a.add(bounds[i]) as *const i32,
                dst: ptr::null_mut(),
                a0: len,
                a1: 0,
                b0: 0,
                b1: 0,
                out0: 0,
                be: base,
                bo: ptr::null_mut(),
            },
        );
    }
    // Sort all chunks in parallel, then merge the k sorted runs.
    pool_submit(pool, k);
    let tmp = malloc(n * std::mem::size_of::<i32>()) as *mut i32;
    if tmp.is_null() {
        eprintln!("out of memory");
        std::process::exit(1);
    }
    merge_sorted_runs_parallel(a, n, k, bounds.as_ptr(), tmp);
    free(tmp as *mut c_void);
    for i in 0..k as usize {
        munmap(maps[i], maplen[i]);
    }
}

// ============================================================================
// File I/O and benchmark entry point
// ============================================================================

// Read raw int32 values from a binary file (validating size is a multiple of 4).
fn read_file(path: &str) -> Vec<i32> {
    let bytes = match std::fs::read(path) {
        Ok(b) => b,
        Err(e) => {
            eprintln!("cannot open {}: {}", path, e);
            std::process::exit(1);
        }
    };
    if bytes.len() % 4 != 0 {
        eprintln!(
            "{} is not a file of int32 values (size {})",
            path,
            bytes.len()
        );
        std::process::exit(1);
    }
    let mut data = Vec::with_capacity(bytes.len() / 4);
    for chunk in bytes.chunks_exact(4) {
        data.push(i32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]));
    }
    data
}

// Benchmark driver: warm the pool, time merge and bubble sorts on identical
// copies, verify and summarize.
fn main() {
    unsafe {
        // Prevent glibc from raising mmap threshold after large frees.
        let _ = mallopt(-3, 128 * 1024);
    }
    init_cpu_list();
    let args: Vec<String> = std::env::args().collect();
    let path = if args.len() > 1 {
        args[1].clone()
    } else {
        "numbers.bin".to_string()
    };
    let default_threads = unsafe { G_NCPUS };
    let mut nthreads = if args.len() > 2 {
        args[2].parse::<i32>().unwrap_or(0)
    } else {
        default_threads
    };
    if nthreads < 1 {
        nthreads = 1;
    }
    if nthreads as usize > MAX_THREADS {
        nthreads = MAX_THREADS as i32;
    }
    let original = read_file(&path);
    let n = original.len();
    println!(
        "Loaded {} numbers from {}, using {} threads ({} CPUs visible)",
        n, path, nthreads, default_threads
    );
    let _ = std::io::stdout().flush();

    // Sort identical copies so both algorithms see exactly the same input.
    let mut merge_copy = original.clone();
    let mut bubble_copy = original.clone();

    // Warm the persistent worker pool before timing (matches C benchmark convention).
    if n >= 2 {
        let mut kk = nthreads;
        if kk as usize > n {
            kk = n as i32;
        }
        if kk > 1 {
            pool_ensure(kk - 1);
        }
    }

    // Time only the sort itself; scratch/pool setup is warmed above.
    let t0 = Instant::now();
    unsafe {
        merge_sort_parallel(merge_copy.as_mut_ptr(), n, nthreads);
    }
    let t_merge = t0.elapsed().as_secs_f64();
    let ok_merge = is_sorted(&merge_copy);
    println!(
        "Parallel merge sort  ({} threads): {:10.3} s ({:.3} ms)  [{}]",
        nthreads,
        t_merge,
        t_merge * 1e3,
        if ok_merge { "sorted OK" } else { "NOT SORTED" }
    );
    let _ = std::io::stdout().flush();
    unsafe {
        if !G_MERGE_SCRATCH.is_null() {
            free(G_MERGE_SCRATCH as *mut c_void);
            G_MERGE_SCRATCH = ptr::null_mut();
            G_MERGE_SCRATCH_CAP = 0;
        }
    }

    // Bubble sort: separate copy, same thread count, independent timing.
    let t0 = Instant::now();
    unsafe {
        bubble_sort_parallel(bubble_copy.as_mut_ptr(), n, nthreads);
    }
    let t_bubble = t0.elapsed().as_secs_f64();
    let ok_bubble = is_sorted(&bubble_copy);
    println!(
        "Parallel bubble sort ({} threads): {:10.3} s ({:.3} ms)  [{}]",
        nthreads,
        t_bubble,
        t_bubble * 1e3,
        if ok_bubble { "sorted OK" } else { "NOT SORTED" }
    );
    let _ = std::io::stdout().flush();

    // Both sorts must produce identical sorted sequences (duplicates included).
    let same = n == 0 || merge_copy == bubble_copy;
    println!();
    println!("Summary for {} numbers (threads: {})", n, nthreads);
    println!(
        "  Bubble sort: {:10.3} s ({:.3} ms)  [{}]",
        t_bubble,
        t_bubble * 1e3,
        if ok_bubble { "sorted OK" } else { "NOT SORTED" }
    );
    println!(
        "  Merge sort:  {:10.3} s ({:.3} ms)  [{}]",
        t_merge,
        t_merge * 1e3,
        if ok_merge { "sorted OK" } else { "NOT SORTED" }
    );
    println!("  Outputs match: {}", if same { "yes" } else { "NO" });
    if t_merge > 0.0 && t_bubble > 0.0 {
        println!("  Merge sort is {:.0}x faster", t_bubble / t_merge);
    }

    // Cleanup: stop workers, restore affinity mask, release scratch copies.
    pool_shutdown();
    unsafe {
        reset_self_affinity();
        free(G_MERGE_SCRATCH as *mut c_void);
        G_MERGE_SCRATCH = ptr::null_mut();
        G_MERGE_SCRATCH_CAP = 0;
    }
    std::process::exit(if ok_bubble && ok_merge && same { 0 } else { 1 });
}
