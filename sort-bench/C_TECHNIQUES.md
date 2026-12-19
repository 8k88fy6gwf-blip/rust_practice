# C Techniques & Concepts Used in This Project

This is the C-side companion to [OPTIMIZATIONS.md](OPTIMIZATIONS.md) (main course), [JOURNEY.md](JOURNEY.md) (the chronological optimization story), and [RUST_TECHNIQUES.md](RUST_TECHNIQUES.md) (Rust deep-dive). It explains every C-specific language feature, compiler extension, POSIX/glibc interface, concurrency primitive, and kernel-writing technique used in `sort.c` and the optimized `sort_parallel.c`.

> **How to read this.** Start with your favorite C reference; this document is organized from language-level tools (pointers, `restrict`, attributes, macros) through system/OS interfaces (pthreads, atomics, mmap, rusage/timing) to kernel engineering and debugging. Each section states **what**, **where in the code**, **why it matters**, **pitfalls**, and a **checkpoint**.

**Files:** `sort.c` (original sequential baseline), `sort_parallel.c` (~1,320 lines, ARM64 NEON optimized). Build flags:

```bash
gcc -O3 -march=native -pthread -o sort sort.c
gcc -O3 -march=native -funroll-loops -pthread -Wall -Wextra -o sort_parallel sort_parallel.c
```

(Target: AArch64 Linux with glibc and GCC; the optimized kernels use `<arm_neon.h>`.)

---

## 1. C compilation model and flags

### What is used

- **`#define _GNU_SOURCE`** at the top enables GNU extensions before including headers.
- Headers: `<pthread.h>`, `<sched.h>`, `<stdint.h>`, `<stdatomic.h>`, `<stdio.h>`, `<stdlib.h>`, `<string.h>`, `<time.h>`, `<unistd.h>`, `<malloc.h>` (under `__GLIBC__`), `<sys/mman.h>`, `<arm_neon.h>`.
- **Flags & rationale:**
  - `-O3`: aggressive optimization (loop vectorization, unrolling heuristics, inlining, SLP).
  - `-march=native`: enables host CPU features and scheduling (NEON baseline on AArch64; also affects tuning of instruction selection). Non-portable binary.
  - `-funroll-loops`: enables GCC loop unrolling for loops with known/derivable trip counts (notably the 8× unroll of the bubble kernel's main loop via pragma and generic loop unrolls). We found it improved the 5-thread bubble ~12% before later kernels; Rust/LLVM had no equivalent stable attribute and manual unrolling hurt in Rust.
  - `-pthread`: links pthreads and defines `_REENTRANT`.
  - `-Wall -Wextra`: catches unused/uninitialized/format issues; the final C builds warning-free.
- **`#ifdef __GLIBC__`** guards glibc-only `malloc.h` and `mallopt` usage for portability.

### Pitfalls
- `-march=native` binaries may crash with illegal instructions on older/different CPUs.
- `-O3` can expose UB (strict aliasing, signed overflow, out-of-bounds) by optimizing more aggressively; test with sanitizers at `-O1`.
- `-funroll-loops` can bloat code/I-cache; always measure.

---

## 2. Pointers, arrays, and `restrict`

### What is used

- Raw pointer loops and indexing:
  ```c
  static inline int bubble_cmp_swap(int32_t *a, size_t i) { ... }
  ```
- **Pointer arithmetic in merge paths**: `p0a`, `p0b`, `k0p` are pointers into `src`/`dst`; `PA -= _nx; PB += (8 + _nx);` adjusts pointers by vector element counts; after the vector loop, pointer differences are converted to indices:
  ```c
  merge_range_seq(src, dst, (size_t)(p0a - src), (size_t)(e0a - src), ...);
  ```
  This is valid C because all pointers point into the same array object.
- **`restrict` qualifiers**:
  ```c
  static __attribute__((noinline)) void split_k_passes(int32_t *restrict E,
                                                       int32_t *restrict O, ...);
  static __attribute__((noinline)) void bubble_kernel_p8(int32_t *restrict base, ...);
  ```
  `restrict` promises that objects accessed through that pointer are not also accessed through any other pointer in the function. It gives the compiler freedom to hoist/reorder loads and vectorize without alias checks. In our split E/O kernel, `E` and `O` were distinct arrays; in the final P=8 kernel, there is a single `restrict base` pointer.
- **Raw memory API**: `memcpy` for `POD` arrays (ping-pong leftover runs, chunk copies, moving buffers), `malloc`/`free`, `mmap` pointer casts (`(int32_t *)base` after aligning `uintptr_t`).
- **`size_t` vs `int`/`long`**: array sizes and indices use `size_t`; loop counters and pass counts use `long` where signals/negative values matter; task bounds use `int` (`a0`, `a1`, ... in pool tasks) — a 32-bit limitation worth noting for very large n.

### Why it matters
- `restrict` was essential for clean vector codegen in the split kernels; without it, the compiler must assume `E` and `O` or inputs could alias and may emit slower checks or code.
- Pointer-based merge chains directly manipulate addresses to advance by comparison counts (`_nx` from SIMD masks), avoiding extra index arithmetic and allowing 4 independent streams.

### Pitfalls
- **Violating `restrict` is UB**: if `E` and `O` overlap (or input/output buffers alias in a `restrict` function), the optimizer may miscompile even if "it works" in tests. Ping-pong buffers in our merge are distinct allocations, so `src` and `dst` are separate arrays; task ranges within a buffer are disjoint output ranges.
- **Pointer subtraction outside one array** is UB; ensure pointer differences are only within the same allocation.
- **Alignment**: casting an arbitrary `void*` to `int32_t*` requires appropriate alignment; our `mmap` base is page-aligned then adjusted to 64-byte alignment with `((uintptr_t)mp + 63) & ~63ULL`, and NEON `vld1q_s32` handles unaligned element addresses on AArch64 (but aligned addresses are promoted/cheaper).
- **`MAP_FAILED`** is `(void *)-1`, not `NULL`; the code checks `mp == MAP_FAILED`.

---

## 3. GNU attributes and pragmas used

| Attribute / pragma | Where | Meaning / purpose | Why it helped |
|---|---|---|---|
| `static inline` | tiny helpers (`bubble_cmp_swap`, `merge_range_seq`, `merge_path_find`, network helpers) | inline hint | avoid call overhead in hot loops |
| `__attribute__((noinline))` | `bubble_kernel_p8`, `merge_seq_2w`, `merge_seq_to`? (see source), `split_k_passes` | prevent inlining | keep kernel/merge functions in registers/isolated; avoid code bloat |
| `__attribute__((aligned(64)))` | `merge_seq_to`, `merge_sort_chunk_to`, `merge64_vec`, `bitonic_merge64_inplace` | function entry aligned to 64 B (cache line) | fixed ~6–7% merge regression caused by code address shifts when bubble code grew; restoring 64B alignment brought merge ratio back to ~1.0 (agent 12) |
| `__attribute__((unused))` | possibly-unused debug helper (`split_is_sorted` in some generations) | silence warnings | keep legacy helpers without `-Wunused-function` noise |
| `#pragma`/`_Pragma("GCC unroll N")` | `bubble_kernel_p8` inner loops (`unroll 16` for BP=8 loops, `unroll 8` for cycles and main V loop) | force loop unrolling | GCC unrolled the outer block loop 8× (kernel grew 0x1ec → ~0xea8 bytes); gave ~7–9% bubble improvement in C. No direct stable Rust equivalent; manual unrolling in Rust hurt due spills |
| `__thread` | `static __thread size_t g_m4_min_total = 128;` | per-thread variable | merge threshold (64/128) is per-thread state; later Rust port replaced with `AtomicUsize` |
| `static const` NEON vectors | `NET_M_ALT`, `NET_IDX_0213`, `BM4_IDX_LO/HI` | compile-time constant vector masks | compiler materializes constant pool loads; indexed shuffles (`vqtbl`) |
| `#define` macros | `AVEC`, `DO_STEP`, `MERGE_STEP`, `CMPXCHG_V`, `BITONIC_MERGE32`, `CS16`, `CS` | generated unrolled vector/network code | zero abstraction overhead, constant folding of `DO_STORE`, maintainable fixed networks |

### Lesson on `_Pragma` and unrolling

GCC's `-funroll-loops` plus explicit pragmas produced a large, highly optimized C kernel. In Rust/LLVM, similar manual unrolling caused register pressure and was slower; the rolled Rust kernel matched C. This shows compiler-specific tuning and why we keep both languages' source shaped to their compilers.

### Pitfalls
- `__attribute__` and `_Pragma` are compiler-specific; guard or accept GCC/Clang-only builds.
- Excessive unrolling increases code size and can hurt I-cache; validate with measurements.
- `aligned(64)` on functions is an optimization hint tied to instruction layout; changes elsewhere in the binary can shift addresses and alter its effect.

---

## 4. Preprocessor macros and generated kernels

### Examples in the code

- **`AVEC(v, p)`**: pointer to stream `p` of block `v` in P=8 layout:
  ```c
  #define AVEC(v, p) (base + (((size_t)(v) * BP + (p)) * 4))
  ```
- **`DO_STEP(LD, ST, DO_STORE)`**: giant macro implementing one block step of the 2-cycle fused kernel. Parameters are compile-time expressions; `DO_STORE` is 0 or 1, so the `if (DO_STORE)` branch disappears in prologue calls and remains in the main loop.
- **`MERGE_STEP(PA, PB, KP)`**: one vector merge step in the 4-way merge loop; updates pointer variables `PA`, `PB`, `KP` in place via assignments.
- **`CMPXCHG_V(a, b)` / `BITONIC_MERGE32(...)`**: vector compare-exchange and bitonic merge building blocks over 8 or 16 vector locals.
- **`CS(X,Y)` / `CS16(X,Y)`**: scalar compare-exchange macros used in sorting networks; `#undef` after use to avoid namespace pollution.
- **Stringize/do-while**: `DO_STEP` uses `do { ... } while (0)` and local temporary arrays; braces prevent macro syntax issues.

### Why macros rather than functions?
- Full inlining and constant propagation without relying on compiler heuristics; constant `DO_STORE` elimination; direct register-variable manipulation in networks (`l0`, `h0`, ...); zero call overhead.
- Downside: debuggability, code size, and hygiene issues (see Rust macro hygiene experience in [RUST_TECHNIQUES.md](RUST_TECHNIQUES.md); C macros have textual substitution and no hygiene, so variable names can collide unexpectedly).

### Pitfalls
- Multiple evaluation of macro arguments; use simple variable names or `do { ... } while (0)`.
- Missing parentheses around macro expressions.
- Macro-expanded code is hard to read in a debugger; inspect the disassembly or preprocessed output (`gcc -E`).

---

## 5. C11 atomics, alignment, and lock-free pool coordination

### What is used

- Header `<stdatomic.h>`; types `_Atomic int`.
- **`_Alignas(64)`** on spin barrier fields to prevent false sharing:
  ```c
  typedef struct {
      _Alignas(64) atomic_int arrived;
      _Alignas(64) atomic_int generation;
      int nthreads;
  } spin_barrier_t;
  ```
- **Atomic operations with explicit memory ordering**:
  ```c
  int gen = atomic_load_explicit(&b->generation, memory_order_acquire);
  if (atomic_fetch_add_explicit(&b->arrived, 1, memory_order_acq_rel) == b->nthreads - 1) {
      atomic_store_explicit(&b->arrived, 0, memory_order_relaxed);
      atomic_store_explicit(&b->generation, gen + 1, memory_order_release);
  } else {
      while (atomic_load_explicit(&b->generation, memory_order_acquire) == gen)
          cpu_relax();
  }
  ```
  This is the custom low-latency barrier used in early odd-even versions; measured ~0.46 µs per barrier for 1M waits at 5 threads (not the bottleneck).
- **Pool atomics** (final optimized C): `epoch`, `next_task`, `completed`, `stop`, `ready` declared `_Atomic int`; `atomic_init`, `atomic_store_explicit`, `atomic_load_explicit`, `atomic_fetch_add_explicit` with `memory_order_relaxed/acquire/release`, mirroring Rust's `AtomicI32` protocol.
- **Spin hint**: inline asm in `cpu_relax`:
  ```c
  static inline void cpu_relax(void) {
  #if defined(__x86_64__) || defined(__i386__)
      __asm__ __volatile__("pause");
  #elif defined(__aarch64__)
      __asm__ __volatile__("yield");
  #endif
  }
  ```
  The `memory` clobber variant `__asm__ volatile("yield" ::: "memory")` is used in pool spin loops to stop the compiler from hoisting shared loads.
- **Atomic flag padding**: `int flags[MAX_THREADS * FLAG_STRIDE]` with `FLAG_STRIDE=16` (64 bytes) in the early barrier version keeps each thread's flag on its own cache line.

### Memory-ordering theory in C
- `memory_order_release` on a store makes prior writes visible to any thread that observes the stored value with `memory_order_acquire`. In the pool, main publishes task fields before `epoch.fetch_add(..., release)`; workers spin with `atomic_load_explicit(&epoch, acquire)` and only then read tasks.
- `memory_order_relaxed` on `next_task` is sufficient: workers only need unique task indices; it doesn't order the task contents (epoch's acq/rel handles that).
- `completed` uses release increments and acquire loads to signal task completion to main before it reuses shared buffers.
- Without these, the compiler or weakly ordered CPU could reorder loads/stores, causing workers to see partially published tasks.

### Pitfalls
- Plain `int` used as a flag between threads is a data race (UB); use `_Atomic` or a lock/fence.
- `volatile` is **not** a synchronization primitive; it prevents some optimizations but does not provide atomicity/memory ordering.
- `memory_order_seq_cst` is stronger/slower than needed; explicit acquire/release is enough for the epoch protocol.
- False sharing of atomics (adjacent counters on one line) can destroy scaling.

---

## 6. POSIX threads, affinity, and system interfaces

### 6.1 pthreads

- **Thread creation/join** in `pool_ensure`/`pool_shutdown`:
  ```c
  pthread_t g_pool_th[MAX_THREADS];
  pthread_create(&g_pool_th[i], NULL, pool_worker, &g_pool_arg[i]);
  ...
  pthread_join(g_pool_th[i], NULL);
  ```
  Workers run `pool_worker` forever until `stop` is set and `epoch` bumped; `g_pool_inited` guards double init/shutdown. `pthread_create` return checked; failure exits.
- **Custom barrier** (early versions) used `atomic_fetch_add` on `arrived` plus a generation counter rather than `pthread_barrier_t`, for lower latency and no internal lock/futex overhead. The simple C bubble (parallel chunk version) used a `spin_barrier_t` per phase, later replaced by chunking with no barriers inside threads.
- **Persistence**: pool threads are created once and reused across merge levels and bubble chunks; avoids pthread create/join overhead (~100s of µs) per level. In C/Rust optimized `main`, pool is created before the merge timer (a shared harness convention).

### 6.2 CPU affinity

```c
static int g_cpus[1024];
static int g_ncpus = 0;

static void init_cpu_list(void) {
    cpu_set_t set;
    CPU_ZERO(&set);
    if (sched_getaffinity(0, sizeof set, &set) == 0) {
        for (int i = 0; i < CPU_SETSIZE && g_ncpus < 1024; i++)
            if (CPU_ISSET(i, &set)) g_cpus[g_ncpus++] = i;
    }
    ...
}

static void set_self_affinity_slot(int slot) {
    cpu_set_t set; CPU_ZERO(&set);
    CPU_SET(g_cpus[slot % g_ncpus], &set);
    (void)pthread_setaffinity_np(pthread_self(), sizeof set, &set);
}
```

- **`cpu_set_t`**, `CPU_ZERO`, `CPU_SET`, `CPU_ISSET`, `CPU_SETSIZE` (glibc 1024-bit mask); `sched_getaffinity` gets available CPUs; fallback uses `sysconf(_SC_NPROCESSORS_ONLN)`.
- **`pthread_setaffinity_np`** (`_np` = non-portable GNU extension, needs `_GNU_SOURCE`); called from main for worker threads (`set_thread_affinity_slot(g_pool_th[i], i + 1)`) and inside workers (`set_self_affinity_slot(id)`), and for main's slot 0.
- `reset_self_affinity` restores all allowed CPUs after the bubble stage.
- Purpose: reduce migration variance on the noisy shared VM; worker `ready` counter ensures main waits until workers have started/pinned before submitting tasks.

### 6.3 Memory mapping and allocator

- **`mmap`** per bubble chunk:
  ```c
  size_t bytes = ints * sizeof(int32_t) + 64;
  bytes = (bytes + 4095) & ~(size_t)4095;
  void *mp = mmap(NULL, bytes, PROT_READ | PROT_WRITE,
                  MAP_PRIVATE | MAP_ANONYMOUS, -1, 0);
  if (mp == MAP_FAILED) { fprintf(stderr, "out of memory\n"); exit(EXIT_FAILURE); }
  uintptr_t base = ((uintptr_t)mp + 63) & ~(uintptr_t)63;
  ```
  Then `munmap(maps[i], maplen[i])` after merge. Separate page-rounded mappings avoid cache-set/bank conflicts across synchronized threads (measured ~2× effect for that kernel) and give page-aligned storage.
- **`malloc`/`free`** for temporary merge arrays and merge scratch (`merge_prepare` keeps `g_merge_scratch`, freed after the timed merge in main so it doesn't pollute bubble cache; then nulled).
- **`mallopt(M_MMAP_THRESHOLD, 128 * 1024)`** in main under `__GLIBC__`: prevents glibc from dynamically raising mmap threshold after large frees, keeping large allocations mmap-backed/page-aligned rather than recycled heap.
- **File I/O**: `fopen(path, "rb")`, `fseek(SEEK_END)`, `ftell`, check size % 4, `rewind`, `malloc`, `fread`, `fclose`; error messages use `errno`/`strerror`.
- **Timing**: `clock_gettime(CLOCK_MONOTONIC, &ts)` → seconds as double; monotonic avoids wall-clock jumps.
- **`printf` formats** match the expected CLI: `%zu`, `%d`, `%10.3f`, `%.3f`.

### Pitfalls
- `mmap` returns zeroed pages; first touch faults. `munmap` needs the original `mp` and length, not the aligned pointer.
- Check `MAP_FAILED`, not `NULL`.
- `pthread_setaffinity_np` is Linux/glibc-specific; return ignored here (best-effort) but `cpu_set_t` assumptions are non-portable.
- `fread` return check is count of items, not bytes; handle partial reads.
- Clean up resources before `exit()`; Rust's `process::exit` similarly skips destructors.

---

## 7. Memory safety, undefined behavior, and debugging

### UB hazards relevant to this code

1. **Strict aliasing / `restrict` violations**: aliasing `E`/`O` or src/dst passed with `restrict` can miscompile; keep ping-pong buffers distinct.
2. **Out-of-bounds pointers**: the P=8 scratch buffer allocates extra padding blocks (`V + BBK + 4`) for lookahead/alignment; if reduced, out-of-bounds reads/writes occur. Sentinel fill loop initializes `totints` to `INT32_MAX`.
3. **Signed overflow**: sending `INT32_MIN` sentinels/compares; avoid `-x` overflow; our data uses plain comparisons/min/max.
4. **Misaligned access**: NEON `vld1q_s32` allows unaligned; still we align scratch for performance. Casting `void*` to `int32_t*` must respect alignment (page/64B).
5. **Data races**: non-atomic task fields/fiels accessed concurrently; protected by release/acquire epoch protocol and participant barrier. Do not remove atomics/fences for "speed".
6. **Uninitialized reads**: `malloc` scratch in merge is written before read by the algorithm; do not read untouched ranges (e.g., tail merges must cover full output).
7. **Unchecked returns**: `pthread_create`, `fopen`, `fread`, `mmap`, `malloc` are checked; ignoring `pthread_setaffinity_np` is intentional best-effort.

### Verification tools

- **Sanitizers:** `gcc -O1 -g -fsanitize=address,undefined` for bounds/UB; `-fsanitize=thread` for data races in the pool/barrier; run on smaller test inputs.
- **Static/assembly checks:** `-Wall -Wextra`; inspect `objdump`; `gdb` watchpoints for memory corruption; `valgrind --tool=helgrind`/`drd` as alternatives to TSan.
- **Stress tests:** many repeated calls, random sizes, all thread counts, edge cases `n=0,1,...`; compare outputs bubble vs merge; multiset check against `qsort` in test harnesses.
- **Case study:** an early pool implementation could fetch a stale task index after main reset counters; an epoch participant-arrival barrier fixed it. ThreadSanitizer and stress tests are how custom lock-free code earns trust.

---

## 8. ARM NEON intrinsics from C

- Header `<arm_neon.h>` included in `sort_parallel.c` (after the bubble forward declarations).
- Types: `int32x4_t`, `uint32x4_t`, `uint8x16_t`, `uint8x16x2_t`, `int32x4x2_t`; 128-bit vectors = 4 × i32 lanes.
- Loads/stores: `vld1q_s32`, `vst1q_s32`, `vld2q_s32`, `vst2q_s32`; unaligned access allowed on AArch64.
- Arithmetic/compare: `vminq_s32`, `vmaxq_s32`, `vcgeq_s32`, `vaddq_u32`, `vaddvq_s32`, `vbslq_s32`.
- Permutes/transposes: `vrev64q_s32`, `vtrn1q_u64`, `vtrn2q_u64`, `vuzp1q_s32`, `vuzp2q_s32`, `vzip1q_s32`, `vzip2q_s32`, `vextq_s32`, `vqtbl1q_u8`, `vqtbl2q_u8`.
- Reinterprets: `vreinterpretq_s32_u8`, `vreinterpretq_u8_s32`, `vreinterpretq_u64_s32`, `vreinterpretq_s32_u64`, `vreinterpretq_s32_u32`, `vreinterpretq_u8_u32` as needed.
- Const vector masks declared `static const uint32x4_t NET_M_ALT = {0, 0xffffffffu, 0, 0xffffffffu};` etc.; `uint8x16_t` index tables for `vqtbl`.
- `uint8x16x2_t tv; tv.val[0] = ...; tv.val[1] = ...; vqtbl2q_u8(tv, idx)`.
- Intrinsics are ordinary `static inline` functions in GCC's headers; `-march=native` ensures NEON (mandatory baseline on AArch64) and any optional features.

### Differences from Rust intrinsics
- C `vextq_s32(a, b, N)` is a normal function with immediate N; Rust uses const generic `vextq_s32::<N>(a,b)`.
- C `type.val[i]` for multi-vector structs; Rust constructs `uint8x16x2_t(a, b)` tuple struct.
- C compiler may contract `vrev64q + vextq` into a single `tbl` automatically (GCC did for `rev4_lanes`); Rust/LLVM did not until explicit `vqtbl1q_u8`.
- C macros/pragmas allow forcing unroll/aligned; Rust has attributes but no stable function alignment or unroll pragma.

### Pitfalls
- Wrong lane index in `vextq`/table indices yields silent wrong sorts; test small sizes and duplicates.
- Endianness/byte-table assumptions; AArch64 little-endian is assumed for `vqtbl` index constants.
- Transmuting/aliasing vector types via pointer casts violates strict aliasing; use provided reinterpret intrinsics.

---

## 9. C vs Rust: side-by-side findings

| Topic | C (`sort_parallel.c`) | Rust (`sort_parallel.rs`) | Takeaway |
|---|---|---|---|
| ISA/intrinsics | `<arm_neon.h>`, same instructions | `std::arch::aarch64::*`, same instructions | language doesn't change hardware |
| Pointer aliasing | `restrict` on kernel pointers | no stable raw-pointer restrict; split functions | C `restrict` enabled vectorization; Rust needed function splitting for in-place vs out-of-place |
| Auto-vectorization | GCC vectorized in-place sort16 loop | LLVM alias check fell back to scalar for in-place; fixed via separate function | inspect codegen per compiler |
| Inlining/outlining | GCC kept `merge_seq_to`, `merge64_vec`, `bitonic_merge64_inplace` out-of-line | inline(always) initially merged them; `#[inline(never)]` matched C | outline/inline choices affect scheduling/registers |
| Function alignment | `__attribute__((aligned(64)))` restored merge perf after code shifts | no stable fn-align attr; LLVM `--align-all-functions=6` less effective | layout effects compiler-specific |
| Unrolling | `_Pragma("GCC unroll 8/16")` helped bubble | manual 2/4/8 unroll in Rust slower; rolled kernel matched C | measure per compiler |
| TLS | `static __thread` threshold | `thread_local!` replaced by `AtomicUsize` | simpler atomic adequate |
| Threads | pthreads + pthread_t + affinity | `std::thread::Builder`/`scope`, raw pointer pool via `UnsafeCell` + atomics | both achieve same pool/pinning designs |
| Synchronization | C11 `<stdatomic.h>` + `_Alignas(64)` | `std::sync::atomic` + `UnsafeCell` + `unsafe impl Sync` | same release/acquire epoch protocol |
| Memory mapping | `mmap`/`munmap`, `malloc`/`free`, `mallopt` | same via `extern "C"` FFI (optimized); `Vec` in clean | FFI ABI details are target-specific |
| Performance | baseline; merge ~1.0–1.4 ms, bubble ~1 s | matched kernels within noise; block sort 2.232 vs 2.220 ms; merge 0.951 vs 0.939 ms | parity achievable with codegen-aware Rust |

Detailed Rust concepts: [RUST_TECHNIQUES.md](RUST_TECHNIQUES.md).

---

## 10. Checklist & exercises

### C code review checklist
- [ ] `restrict` promises hold (no aliasing of inputs/outputs or E/O arrays).
- [ ] Pointer arithmetic stays within allocations; sizes checked for overflow.
- [ ] All shared mutable fields use `_Atomic`/proper memory orders; no plain-int cross-thread flags.
- [ ] `mmap` returns checked against `MAP_FAILED`; `munmap` original pointer/len; `pthread_create` checked; file IO checked.
- [ ] Scratch allocations have sentinel/padding slack; initialization covers all read ranges.
- [ ] Alignment calculations preserve bounds; no strict-aliasing violations.
- [ ] Portability flags/attributes/FFI marked; no undefined behavior hidden behind `-O3`.
- [ ] Edge cases (n=0/1, odd sizes, threads 1..N) verified; sanitizers run.

### Exercises
1. Remove `restrict` from `split_k_passes` and compare GCC's codegen/speed; explain the alias check effect.
2. Replace the `_Pragma("GCC unroll 8")` on the bubble kernel with `unroll 2`/`4`; measure single-chunk throughput and inspect code size.
3. Implement `cpu_relax` for RISC-V (`pause`? or `nop`) or portable fallback; discuss why memory clobber matters in the pool spin loop.
4. Rewrite `pool_submit` using `pthread_barrier_t` and compare wake latency with the epoch/atomic design. Why is `pthread_barrier_t` unsuitable as a drop-in when workers also poll `stop`?
5. Change `_Alignas(64)` padding of per-thread flags to 4 bytes; run a microbenchmark measuring contention; explain the result with cache lines.
6. Use `-fsanitize=address,undefined` on a copy of `sort_parallel.c` with a small 10k input; fix any diagnostics you can trigger by intentional off-by-one tests.
7. Port `sort4_asc`/`bitonic_merge4_pair_asc` from C intrinsics to Rust intrinsics; note signature differences (`vextq_s32` const generic, `uint8x16x2_t` constructor).
8. Write a small C harness that calls `mmap` for five 800 KB chunks contiguously vs separately and times per-chunk bubble kernels; reproduce/explain the cache/bank effect.

### Glossary of C-specific terms
- **`restrict`**: promise of no aliasing through a pointer for the duration of its scope/function; violation is UB.
- **`_Atomic` / `<stdatomic.h>`**: C11 atomic types and operations with memory-order arguments.
- **`_Alignas`**: alignment specifier (C11) for variables/fields; used for cache-line alignment.
- **`__attribute__((noinline/aligned))`**: GNU compiler attributes on functions.
- **`_Pragma`**: portable way to embed compiler pragmas inside macros.
- **`pthread_setaffinity_np`**: GNU/Linux non-portable thread-to-CPU affinity.
- **`cpu_set_t`**: glibc CPU mask type with `CPU_ZERO/SET/ISSET`.
- **`mmap` / `MAP_ANONYMOUS` / `MAP_FAILED`**: anonymous page mapping; `MAP_FAILED = (void*)-1`.
- **`mallopt`**: glibc allocator tuning; `M_MMAP_THRESHOLD` controls mmap-backed allocations.
- **`__thread`**: GCC thread-local storage qualifier; Rust equivalent `thread_local!`/atomics.
- **`volatile`**: tells compiler memory access is observable; not a synchronization primitive.
- **`CLOCK_MONOTONIC`**: monotonic clock for elapsed timing.
- **Strict aliasing**: C rule that accesses to an object must use a compatible type; violating it is UB.
- **Inline asm `yield`/`pause`**: CPU spin-wait hints.

---

*See [OPTIMIZATIONS.md](OPTIMIZATIONS.md) for the CPU/algorithmic theory and labs, and [RUST_TECHNIQUES.md](RUST_TECHNIQUES.md) for the Rust equivalents of every section above.*
