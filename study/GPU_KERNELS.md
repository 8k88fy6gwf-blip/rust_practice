# GPU Kernel Programming — Active Recall Q&A Bank

SIMT execution, memory hierarchy, wgpu/WGSL, tiling, reductions, FlashAttention, and CUDA/Rust tooling. Use with primer 17.

<details><summary>Why do GPUs favor throughput over latency, and how does that change kernel design compared to CPUs?</summary>
A GPU has thousands of simple lanes grouped into warps/waves; when a warp stalls on memory it switches to another ready warp, hiding latency rather than minimizing it. CPUs use large caches, branch prediction, and out-of-order execution to speed single threads. GPU kernels should expose massive parallelism, maximize warps for latency hiding, coalesce memory accesses, and reuse data in registers/shared memory rather than relying on caches/branching.
</details>

<details><summary>What is SIMT, and what happens when a warp diverges at an `if`?</summary>
SIMT (Single Instruction, Multiple Threads) executes one instruction across a warp (32 threads on NVIDIA, 32/64 wavefront on AMD) of lanes. On divergence, the hardware serializes the taken paths using active masks: some lanes execute one branch while others are masked off, then vice versa. Divergence costs time proportional to distinct paths in the warp; prefer branch-free arithmetic, predication, or data layout so warps take uniform paths.
</details>

<details><summary>What is memory coalescing, and how does a strided access pattern hurt performance?</summary>
Coalescing combines simultaneous lane accesses into the minimum number of 32/128-byte memory transactions when lane `i` accesses consecutive addresses (`base + i*elem_size`). If lanes access addresses with a large stride (e.g., column traversal of a row-major matrix), each lane hits a different cache line/sector and the warp issues many transactions for the same total bytes, slashing effective bandwidth. Transpose/tile in shared memory to make accesses contiguous.
</details>

<details><summary>Explain the GPU memory hierarchy and why shared memory matters.</summary>
Per-thread private registers -> per-workgroup shared memory/L1 (~20–30 cycles, ~64–228 KiB/SM) -> device-wide L2 (~200 cycles, MiB) -> HBM/GDDR (~400–800 cycles, GiB). Shared memory is explicitly managed `var<workgroup>` in WGSL / `__shared__` in CUDA. Loading a tile into shared memory once and reusing it across threads raises arithmetic intensity and cuts HBM traffic; synchronization via `workgroupBarrier()`/`__syncthreads()` ensures writes are visible.
</details>

<details><summary>What is arithmetic intensity and the roofline model?</summary>
Arithmetic intensity is FLOPs performed per byte moved from main memory. The roofline bounds attainable performance by `min(peak_flops, peak_bandwidth × intensity)`. Low-intensity kernels (elementwise add, softmax-ish, LLM decode GEMV) are bandwidth-bound — fuse ops and reduce bytes; high-intensity kernels (large GEMM) are compute-bound — use tensor cores/FMA, larger tiles, and higher occupancy. Optimize whichever limit binds.
</details>

<details><summary>What are bank conflicts in shared memory, and how do you avoid them?</summary>
Shared memory is divided into 32 banks of 4 bytes; a warp accessing the same bank at different addresses serializes (broadcast to the same address is free). A common culprit is column access to a row-major shared tile (stride 16/32). Padding the row stride by +1 (e.g., `tile[16][17]`) shifts each row's bank mapping so column accesses hit distinct banks, eliminating conflicts. Swizzled layouts also work for larger tiles.
</details>

<details><summary>What does `dispatch_workgroups(x, y, 1)` with `@workgroup_size(256)` launch, and why must kernels bounds-check?</summary>
It launches `x*y` workgroups, each with 256 invocations (threads), so global invocation IDs span `x*256` in X. WGSL will still allow indexing out of bounds of a storage buffer if you compute a bad index, and WebGPU has robust buffer access behavior in some cases but you should always guard with `if (i < arrayLength(&buf))` (and fixed logical sizes passed via uniform) to avoid reading/writing wrong or invalid data and to handle non-multiple sizes.
</details>

<details><summary>Describe the wgpu compute pipeline setup steps in order.</summary>
Create `Instance` -> request `Adapter` -> request `Device` and `Queue` -> create shader module from WGSL -> create compute pipeline (entry point) -> create buffers with proper `BufferUsages` (STORAGE, COPY_SRC/DST, MAP_READ) and bind group layout/bind group -> encode a `ComputePass` (`set_pipeline`, `set_bind_group`, `dispatch_workgroups`) into a command encoder -> `queue.submit` -> copy result to a `MAP_READ` staging buffer -> `slice.map_async` + `device.poll(Maintain::Wait)` -> read mapped bytes -> `unmap`. Pipelines, layouts, and buffers should be reused across dispatches.
</details>

<details><summary>Why do uniform buffers need explicit padding, and what is std140/WGSL layout alignment?</summary>
GPU uniform buffers have strict alignment rules: `vec4` 16-byte aligned, `vec3` aligned to 16 bytes, struct fields rounded to their alignment, arrays of structs strided to 16 bytes, and the struct size padded to a multiple of 16. Rust `#[repr(C)]` structs with matching padding (explicit `_pad: u32` fields) and `bytemuck::{Pod, Zeroable}` are needed; mismatches cause validation errors or garbage values. Storage buffers can use tighter layouts but should match WGSL `array<f32>`/struct definitions exactly.
</details>

<details><summary>How does the workgroup reduction kernel work, and why is it faster than atomic adds from every thread?</summary>
Each thread loads one or more elements, stores a partial into shared memory, then a tree of `workgroupBarrier()` steps halves the active threads (`stride = 128, 64, ..., 1`), summing pairs in shared memory; thread 0 writes one result per workgroup. This is O(log N) barrier steps with little contention, versus thousands of threads contending on one global atomic (serialized). For very large inputs use multiple elements per thread and a second pass or per-workgroup atomic adds.
</details>

<details><summary>In tiled GEMM with 16×16 tiles and workgroup_size(16,16), what is the reuse factor and how does the inner loop work?</summary>
Each workgroup computes a 16×16 output tile. For each K-step it cooperatively loads a 16×16 tile of A and a 16×16 tile of B into shared memory (256 loads each), barriers, and each thread accumulates a dot product of 16 elements (`acc += tile_a[ty][k] * tile_b[k][tx]`), then barriers before overwriting shared memory. Each loaded element is reused 16 times, raising arithmetic intensity ~16× over naive. Larger tiles (64×64 with 256 threads each computing 4×4 outputs) amortize loads further.
</details>

<details><summary>Why does softmax subtract the row maximum, and what is the online softmax trick?</summary>
Computing `exp(x_i)` directly overflows for large logits; subtracting `max_j x_j` makes the largest exponent 0, keeping values in (0,1] while preserving the ratio. FlashAttention/online softmax processes keys in blocks, maintaining a running max `m`, running sum `l`, and rescaled output `O`: when a new block has larger max `m_new`, rescale `l *= exp(m - m_new)` and `O *= exp(m - m_new)`, then add the new block's `exp(s - m_new)` contributions. This avoids materializing the full N×N scores in HBM.
</details>

<details><summary>What is FlashAttention's main memory and IO advantage over naive attention?</summary>
Naive attention computes and stores `S = QKᵀ` (N×N) and `P = softmax(S)` in HBM, using O(N²) memory and bandwidth, and recomputes or reads them in backward. FlashAttention tiles Q/K/V into SRAM/shared memory with online softmax, computing exact attention in O(N) extra memory and much less HBM traffic (also recomputes in backward instead of storing P). Attention itself stays exact (same math up to floating-point ordering); speedups come from IO-awareness, not approximation.
</details>

<details><summary>What is a grid-stride loop and when do you need one?</summary>
A loop where each thread processes multiple indices `for (let i = gid.x; i < n; i += num_threads_total)` instead of one index per thread. Needed when `n` exceeds what a single u32 dispatch grid can cover (`gridDim.x * blockDim.x` limits), as well as to reduce launch/block overhead by launching a fixed grid sized to the GPU and letting each thread iterate over multiple elements.
</details>

<details><summary>What are wgpu timestamp queries and why is wall-clock around submit misleading?</summary>
`queue.submit` returns before the GPU finishes; wall-clock includes host encoding/queueing plus GPU execution and may overlap earlier work. `Features::TIMESTAMP_QUERY` writes GPU timestamps at pass begin/end into a query set; resolve them to a buffer and read nanoseconds to measure kernel time. Use multiple pipelined kernels/batches and measure throughput as well. For profiling use RenderDoc/PIX/RGP/Nsight or `wgpu-profiler`.
</details>

<details><summary>What are the main limitations of WGSL/WebGPU compared to CUDA?</summary>
No direct tensor-core/MMA instructions (no warp-level matrix ops), limited warp/subgroup intrinsics (optional `SUBGROUP` feature, not universal), no shuffles guaranteed, no cp.async/TMA or shared-memory async copy, smaller workgroup/shared-memory limits, no persistent threads/cooperative groups or grid-wide sync, and validation overhead. CUDA offers `__shfl_sync`, `mma.sync`, `cp.async`/TMA, clusters, and lower-level memory/register control; cubecl/cudarc/candle-kernels expose these from Rust.
</details>

<details><summary>What is warp-level reduction on CUDA, and why is it faster than shared-memory reduction?</summary>
`__shfl_down_sync(0xffffffff, val, offset)` exchanges registers between lanes within a warp directly (no shared memory, no `__syncthreads`), so a 32-thread reduction takes 5 shuffle-adds (`offset = 16,8,4,2,1`). For blocks larger than a warp, each warp reduces via shuffles, then warp leaders write partials to shared memory and warp 0 reduces them — fewer barriers and shared-memory traffic than tree reduction through shared memory at every step.
</details>

<details><summary>What is occupancy, and what limits it?</summary>
Occupancy is active warps per SM divided by the maximum supported. It is limited by per-thread register usage, per-block shared memory, block size/granularity, and hardware limits (max threads/warps/blocks per SM). Higher occupancy hides latency better, but lower occupancy with more registers/shared memory can be faster if the kernel uses them for reuse (e.g., GEMM). Inspect registers/thread and achieved occupancy with Nsight Compute / `-Xptxas -v`.
</details>

<details><summary>How do you choose workgroup/block size and grid size?</summary>
Workgroup size should be a multiple of the subgroup/warp size (e.g., 64/128/256) and fit register/shared-memory limits; 128–256 is a common default, with kernels sometimes tuning 64–512. Grid size should provide enough blocks to saturate all SMs (at least several resident blocks per SM); for tiny problems increase work per thread or split-K, and for huge problems use a grid-stride loop or persistent kernel. Autotune for the target GPU when performance matters.
</details>

<details><summary>What is the purpose of `workgroupBarrier()` and what happens if a barrier is inside divergent control flow?</summary>
It synchronizes all invocations in a workgroup, making prior shared-memory writes visible and blocking until every invocation reaches it. WGSL requires barriers to be in uniform control flow (all invocations execute them); putting a barrier inside a branch that some threads skip or in a loop with differing iteration counts causes deadlock or validation errors. Structure loops/conditionals so barriers are reached uniformly.
</details>

<details><summary>What are common causes of numerical differences between GPU and CPU results (and across GPUs)?</summary>
FMA contraction and different operation ordering (reductions, tiled accumulation), fast-math approximations for transcendentals (`exp`, `sin`, reciprocal) with vendor-specific ULPs, flush-to-zero/denormal handling, fp16/bf16 rounding, and non-deterministic atomic float adds. Tests should use relative/absolute tolerances, avoid comparing exact equality on transcendental/reduced results unless using identical code paths, and document determinism expectations.
</details>

<details><summary>How do you debug out-of-bounds or race conditions in GPU kernels?</summary>
CUDA: `compute-sanitizer --tool memcheck|racecheck|initcheck|synccheck` and `cuda-gdb`; ensure bounds guards on every global index, check shared-memory sizes/barriers. WGPU: validation errors, `push_error_scope`/error callbacks, RenderDoc captures, and writing CPU reference tests for boundary sizes (0,1,31,32,33,255,256,257). Race conditions often come from missing barriers, wrong indexing, or non-atomic read-modify-write; simplify kernels and test small sizes exhaustively.
</details>

<details><summary>What is `cubecl`, and how does it relate to Burn and Candle?</summary>
CubeCL is a Rust kernel language/runtime that compiles a single Rust-embedded kernel DSL (`#[cube]`) to CUDA, ROCm/HIP, Metal, SPIR-V/WGSL, and WebGPU backends, with autotuning and shared-memory abstractions. Burn's CUDA and WGPU backends are built on CubeCL, enabling custom fused ops portable across GPUs. Candle instead ships hand-written CUDA kernels (`candle-kernels`) and uses `cudarc` for CUDA/`metal` for Apple; custom ops can be registered via `CustomOp`.
</details>

<details><summary>Why do LLM decode kernels often use GEMV/quantized matvec rather than large GEMMs, and what does that mean for optimization?</summary>
At batch size 1, each generated token multiplies a vector by the full weight matrices, so the operation reads all weights but does O(1) work per weight — arithmetic intensity ~1–2 FLOPs/byte, making it purely memory-bandwidth bound. Optimization focuses on minimizing bytes read: quantized packed weights (4-bit/8-bit), fused dequantize-and-dot in registers, loading weights with coalesced `vec4` loads, keeping KV cache formats compact, and batching (larger batch raises intensity). Tensor cores help only when batch/sequence tokens are large enough (prefill, large batch).
</details>

<details><summary>What is the correct way to test a GPU kernel against a CPU reference?</summary>
Write a straightforward scalar CPU implementation (often in f64 for accumulation) and a GPU kernel; test sizes covering edge cases (0, 1, non-multiples of workgroup size, larger than one dispatch) and random/adversarial data (large magnitudes, zeros, denormals, negative values). Compare with tolerances (e.g., `atol + rtol*|ref|`) and check NaN/Inf handling; test determinism if required; benchmark separately with warmup and synchronization. For core kernels also run under sanitizer/RenderDoc.
</details>

<details><summary>How does the FlashAttention forward loop handle causal masking without materializing the mask?</summary>
Each query row `i` only attends to keys `j <= i`. In tiled form, when processing a K/V block, logits for keys beyond the query position are set to `-inf` (so `exp` gives 0) before the max and sum, or the inner loop stops at the block containing diagonal `i`. Because blocks wholly beyond `i` are skipped and the boundary block is masked elementwise, no N×N mask matrix is created or stored, saving both memory and compute.
</details>

<details><summary>What is a persistent kernel, and when is it useful on GPUs?</summary>
A kernel launched with roughly as many blocks as can be resident (e.g., one per SM or a few per SM) where blocks loop over work pulled from a global/atomic queue or grid-stride loop, instead of launching one block per tile. It reduces launch/scheduling overhead, keeps caches/shared-memory data warm, and enables producer-consumer patterns (e.g., persistent GEMM, attention with scheduling). Downsides: tail effects and deadlock risk with cross-block synchronization if not all blocks are resident.
</details>
