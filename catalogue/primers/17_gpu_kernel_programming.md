# Primer 17: GPU Kernel Programming — From SIMT to wgpu & CUDA

> How GPUs execute code, why memory access patterns dominate performance, and how to write real compute kernels in Rust with `wgpu` + WGSL — then map the same mental model to CUDA, Metal, Vulkan, and tensor cores.

---

## 1. Why GPUs Are Fast: Throughput over Latency

A CPU core is built to minimize the latency of one thread: branch predictors, out-of-order execution, large caches. A GPU is built to maximize total throughput per watt: thousands of simple threads hide memory latency by switching to other ready warps.

Key vocabulary (NVIDIA / AMD / cross-platform):

| Concept | NVIDIA | AMD | WebGPU/WGSL |
| :--- | :--- | :--- | :--- |
| Thread | thread | work-item | invocation |
| Warp / wave | warp (32) | wavefront (32/64) | subgroup (implementation-defined, often 32) |
| Block / workgroup | thread block | work-group | workgroup |
| Shared memory | shared memory | LDS | `var<workgroup>` |
| Grid / dispatch | grid | NDRange | `@compute` dispatch grid |
| Global memory | HBM/GDDR | HBM/GDDR | storage buffer |
| Private memory | registers/local | VGPRs/scratch | function-scope `let`/`var` |
| Kernel | `__global__` | kernel | `@compute @workgroup_size(...)` |

**SIMT:** 32 threads in a warp execute the same instruction on different data. If a branch diverges (some lanes take `if`, others `else`), the warp executes both paths serially with masks. If a memory access in a warp hits 32 different cache lines, the memory system issues many transactions. Coalesced accesses (consecutive lanes reading consecutive 4/8/16-byte words) hit a small number of 128-byte sectors.

**Occupancy** is the number of resident warps per multiprocessor relative to the maximum. More resident warps hide latency better, but each thread's registers and shared memory usage limits occupancy. Use `-Xptxas -v` (CUDA) / Nsight Compute / RGP to see registers/thread and occupancy.

**Roofline model:** performance is bounded by `min(peak_flops, peak_bandwidth × arithmetic_intensity)`, where arithmetic intensity is FLOPs per byte moved from HBM. Elementwise kernels and LLM decode are bandwidth-bound; large GEMMs are compute-bound. Optimize the bottleneck that binds: if bandwidth-bound, fuse operations and reduce bytes moved; if compute-bound, use tensor cores/FMA and improve tile reuse.

---

## 2. GPU Memory Hierarchy

| Level | Size (typical) | Latency | Scope | Programmer-controlled? |
| :--- | :--- | :--- | :--- | :--- |
| Registers | 64K–256K 32-bit regs per SM | ~1 cycle | Per thread | Indirect (compiler allocates) |
| Shared memory / L1 | 64–228 KiB per SM | ~20–30 cycles | Per workgroup | Yes (`var<workgroup>`) |
| L2 cache | 4–96 MiB | ~200 cycles | Whole device | Cache hints only |
| HBM/GDDR | 8–192 GiB | ~400–800 cycles | Whole device | Yes (storage buffers) |
| Constant cache | 64 KiB | — | Read-only broadcast | Yes (uniform buffers) |

The central optimization: **move data from HBM once, reuse it in shared memory/registers**. A tiled matrix multiply loads tiles of A and B into shared memory once per block and reuses each element across the tile dimension, raising arithmetic intensity from O(1) to O(tile_size).

**Coalescing checklist:**

- Lane `i` should access address `base + i * stride` where `stride` is the element size (1 word) for maximal coalescing. Avoid strided access with large stride (`A[i]` in row-major columns).
- Use vector types (`vec4<f32>`, `f32x4`) where alignment allows: one 128-bit load per lane halves instruction count and can improve transaction efficiency.
- Pad shared-memory tiles to avoid bank conflicts: shared memory has 32 banks of 4 bytes; if lanes in a warp access the same bank at different addresses, accesses serialize. Padding row stride by +1 (e.g., `tile[16][17]`) usually eliminates conflicts.
- Use `workgroupBarrier()` between shared-memory writes and reads; over-synchronizing kills performance.
- Keep workgroup size a multiple of the subgroup size (often 64 or 128; 256 threads = 8 warps is a common default). `@workgroup_size(8, 8, 1)` or `(64, 1, 1)` depending on layout.

---

## 3. wgpu + WGSL in Rust: The Complete Compute Flow

`wgpu` is a cross-platform GPU abstraction (Vulkan, Metal, DirectX 12, WebGPU) with a safe Rust API. Compute needs: `Instance` -> `Adapter` -> `Device` + `Queue`, shader module, pipeline, bind group layout, buffers, bind group, command encoder, compute pass, submit, and a readback buffer.

### Cargo.toml

```toml
[dependencies]
wgpu = "22"            # check latest; API is stable in broad strokes
pollster = "0.4"       # block on async adapter/device setup
bytemuck = { version = "1", features = ["derive"] }
```

### Minimal Elementwise Vector Add

WGSL (`add.wgsl`):

```wgsl
@group(0) @binding(0) var<storage, read> a: array<f32>;
@group(0) @binding(1) var<storage, read> b: array<f32>;
@group(0) @binding(2) var<storage, read_write> out: array<f32>;

@compute @workgroup_size(256)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
    let i = gid.x;
    // WGSL has no implicit bounds check for storage arrays; guard explicitly.
    if (i < arrayLength(&out)) {
        out[i] = a[i] + b[i];
    }
}
```

Rust host:

```rust
use bytemuck::{Pod, Zeroable};
use wgpu::util::DeviceExt;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Params { n: u32, _pad: [u32; 3] } // uniforms need 16-byte alignment

fn main() {
    let n = 1_000_000usize;
    let a: Vec<f32> = (0..n).map(|i| i as f32).collect();
    let b: Vec<f32> = (0..n).map(|i| (i * 2) as f32).collect();

    let instance = wgpu::Instance::default();
    let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::HighPerformance,
        compatible_surface: None,
        force_fallback_adapter: false,
    })).expect("no GPU adapter");
    eprintln!("adapter: {:?}", adapter.get_info());
    let (device, queue) = pollster::block_on(adapter.request_device(
        &wgpu::DeviceDescriptor {
            label: Some("compute-device"),
            required_features: wgpu::Features::empty(),
            required_limits: wgpu::Limits::downlevel_defaults(),
            memory_hints: wgpu::MemoryHints::default(),
        },
        None,
    )).expect("failed to request device");

    let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("vector-add"),
        source: wgpu::ShaderSource::Wgsl(include_str!("add.wgsl").into()),
    });
    let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
        label: Some("vector-add-pipeline"),
        layout: None,
        module: &shader,
        entry_point: Some("main"),
        compilation_options: wgpu::PipelineCompilationOptions::default(),
        cache: None,
    });

    let storage = |data: &[f32]| {
        device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: None,
            contents: bytemuck::cast_slice(data),
            usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
        })
    };
    let a_buf = storage(&a);
    let b_buf = storage(&b);
    let out_buf = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("out"),
        size: (n * std::mem::size_of::<f32>()) as u64,
        usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC,
        mapped_at_creation: false,
    });

    let layout = pipeline.get_bind_group_layout(0);
    let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: None,
        layout: &layout,
        entries: &[
            wgpu::BindGroupEntry { binding: 0, resource: a_buf.as_entire_binding() },
            wgpu::BindGroupEntry { binding: 1, resource: b_buf.as_entire_binding() },
            wgpu::BindGroupEntry { binding: 2, resource: out_buf.as_entire_binding() },
        ],
    });

    let workgroup = 256u32;
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: None });
    {
        let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
            label: Some("vector-add-pass"),
            timestamp_writes: None,
        });
        pass.set_pipeline(&pipeline);
        pass.set_bind_group(0, &bind_group, &[]);
        pass.dispatch_workgroups((n as u32).div_ceil(workgroup), 1, 1);
    }
    queue.submit(Some(encoder.finish()));

    // Read back: copy to a mappable staging buffer.
    let staging = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("staging"),
        size: (n * std::mem::size_of::<f32>()) as u64,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: None });
    encoder.copy_buffer_to_buffer(&out_buf, 0, &staging, 0, (n * 4) as u64);
    queue.submit(Some(encoder.finish()));

    let slice = staging.slice(..);
    let (tx, rx) = std::sync::mpsc::channel();
    slice.map_async(wgpu::MapMode::Read, move |res| { tx.send(res).unwrap(); });
    device.poll(wgpu::Maintain::Wait).panic_on_timeout();
    rx.recv().unwrap().unwrap();
    let data = slice.get_mapped_range();
    let out: &[f32] = bytemuck::cast_slice(&data);
    assert_eq!(out[0], 0.0);
    assert_eq!(out[10], 30.0);
    drop(data);
    staging.unmap();
}
```

What to notice:

- `dispatch_workgroups(count, 1, 1)` launches `count * workgroup_size` invocations; each shader must bounds-check (`i < arrayLength(&out)`).
- Storage buffers are read/write; uniform buffers are small, read-only, and must respect std140 alignment (vec3 padded to vec4, arrays of structs stride 16).
- `map_async` + `device.poll(Maintain::Wait)` blocks until the GPU finishes. Production code ping-pongs buffers or uses a pipeline with timestamps.
- wgpu validation catches missing bindings, size mismatches, and invalid usage at creation/submit time; read the error message, it usually names the exact limit.
- `device.limits()` reports real limits (max storage buffer binding size is often 128 MiB even on big GPUs; split large tensors into chunks or use multiple bindings).

### Reducing Host Overhead

- Compile pipelines and create buffers once, not per frame/kernel.
- Use `wgpu::util::StagingBelt` for streaming uploads instead of allocating per upload.
- Record many dispatches in one command encoder to amortize submission overhead.
- Timestamp queries (`Features::TIMESTAMP_QUERY`) measure GPU kernel time; wall-clock around submit includes queueing and host overhead.

---

## 4. Kernel Patterns with WGSL

### 4.1 Workgroup Reduction (Sum)

Naive atomic adds from every thread serialize on contention. Instead reduce within workgroups in shared memory, then write one partial per workgroup (or atomically add just those).

```wgsl
@group(0) @binding(0) var<storage, read> input: array<f32>;
@group(0) @binding(1) var<storage, read_write> output: array<f32>; // one per workgroup

var<workgroup> scratch: array<f32, 256>;

@compute @workgroup_size(256)
fn reduce_sum(
    @builtin(global_invocation_id) gid: vec3<u32>,
    @builtin(local_invocation_id) lid: vec3<u32>,
    @builtin(workgroup_id) wid: vec3<u32>,
) {
    let i = gid.x;
    let n = arrayLength(&input);
    var value = 0.0;
    if (i < n) { value = input[i]; }
    scratch[lid.x] = value;
    workgroupBarrier();

    var stride = 128u;
    loop {
        if (stride == 0u) { break; }
        if (lid.x < stride) {
            scratch[lid.x] = scratch[lid.x] + scratch[lid.x + stride];
        }
        workgroupBarrier();
        stride = stride >> 1u;
    }
    if (lid.x == 0u) {
        output[wid.x] = scratch[0];
    }
}
```

Reduction has only `log2(256) = 8` barrier steps per block. With multiple elements per thread, load 4–8 values first, sum locally, then reduce — fewer workgroups and better memory-level parallelism. For very large arrays, a two-pass reduction (or single-pass with atomics per workgroup) avoids a host round trip; deterministic results require fixed workgroup ordering and no atomic float add (which is non-deterministic in order).

### 4.2 Tiled Matrix Multiply (GEMM) with Shared Memory

Compute `C[M×N] = A[M×K] × B[K×N]` row-major. Each workgroup computes a `TILE×TILE` output tile, looping over K in chunks of `TILE`, loading A and B tiles into shared memory.

```wgsl
struct Dims { m: u32, n: u32, k: u32, _pad: u32 };
@group(0) @binding(0) var<uniform> dims: Dims;
@group(0) @binding(1) var<storage, read> a: array<f32>;
@group(0) @binding(2) var<storage, read> b: array<f32>;
@group(0) @binding(3) var<storage, read_write> c: array<f32>;

const TILE: u32 = 16u;

var<workgroup> tile_a: array<f32, 256>; // 16x16
var<workgroup> tile_b: array<f32, 256>;

@compute @workgroup_size(16, 16)
fn gemm(
    @builtin(global_invocation_id) gid: vec3<u32>,
    @builtin(local_invocation_id) lid: vec3<u32>,
    @builtin(workgroup_id) wid: vec3<u32>,
) {
    let row = gid.y; // output row (M)
    let col = gid.x; // output col (N)
    let ty = lid.y;  // 0..15
    let tx = lid.x;  // 0..15
    var acc = 0.0;

    var t = 0u;
    loop {
        if (t >= dims.k) { break; }
        // Cooperative load of A[row, t + tx] and B[t + ty, col]
        let a_row = wid.y * TILE + ty;
        let a_col = t + tx;
        if (a_row < dims.m && a_col < dims.k) {
            tile_a[ty * TILE + tx] = a[a_row * dims.k + a_col];
        } else {
            tile_a[ty * TILE + tx] = 0.0;
        }
        let b_row = t + ty;
        let b_col = wid.x * TILE + tx;
        if (b_row < dims.k && b_col < dims.n) {
            tile_b[ty * TILE + tx] = b[b_row * dims.n + b_col];
        } else {
            tile_b[ty * TILE + tx] = 0.0;
        }
        workgroupBarrier();

        for (var kk = 0u; kk < TILE; kk = kk + 1u) {
            acc = acc + tile_a[ty * TILE + kk] * tile_b[kk * TILE + tx];
        }
        workgroupBarrier();
        t = t + TILE;
    }
    if (row < dims.m && col < dims.n) {
        c[row * dims.n + col] = acc;
    }
}
```

Each A element is loaded from global memory once per 16 columns, each B once per 16 rows — 16× reuse vs naive. Larger tiles (e.g., 64×64 with 256 threads, each thread computing 4×4 outputs in registers) push reuse higher and use FMA. `tile_b[kk * TILE + tx]` is a broadcast/coalesced read; transposing B in shared memory can help for column-major layouts. On NVIDIA/AMD, `dot`/`fma` accumulate in registers; WGSL `f32` math is IEEE-ish, and exact rounding differences across GPUs are possible for transcendental functions.

### 4.3 Row Softmax (Online, Numerically Stable)

For a matrix of rows, assign one workgroup per row; each workgroup reduces max, then sum of exp, then writes normalized values. Better: one warp/row or 4 elements per thread, using subgroup operations (`subgroupMax`, `subgroupAdd`) when `Features::SUBGROUP` is available.

```wgsl
@group(0) @binding(0) var<storage, read> x: array<f32>;
@group(0) @binding(1) var<storage, read_write> y: array<f32>;
@group(0) @binding(2) var<uniform> row_len: u32;

var<workgroup> scratch: array<f32, 256>;

@compute @workgroup_size(256)
fn softmax_rows(
    @builtin(global_invocation_id) gid: vec3<u32>,
    @builtin(local_invocation_id) lid: vec3<u32>,
    @builtin(workgroup_id) wid: vec3<u32>,
) {
    let base = wid.x * row_len;
    // Pass 1: local max -> shared reduction (simplified single-thread serial version)
    var local_max = -1e30;
    for (var j = lid.x; j < row_len; j = j + 256u) {
        local_max = max(local_max, x[base + j]);
    }
    scratch[lid.x] = local_max;
    workgroupBarrier();
    var stride = 128u;
    loop {
        if (stride == 0u) { break; }
        if (lid.x < stride) { scratch[lid.x] = max(scratch[lid.x], scratch[lid.x + stride]); }
        workgroupBarrier();
        stride = stride >> 1u;
    }
    let row_max = scratch[0];

    // Pass 2: sum exp(x - max)
    var local_sum = 0.0;
    for (var j = lid.x; j < row_len; j = j + 256u) {
        local_sum = local_sum + exp(x[base + j] - row_max);
    }
    scratch[lid.x] = local_sum;
    workgroupBarrier();
    stride = 128u;
    loop {
        if (stride == 0u) { break; }
        if (lid.x < stride) { scratch[lid.x] = scratch[lid.x] + scratch[lid.x + stride]; }
        workgroupBarrier();
        stride = stride >> 1u;
    }
    let denom = scratch[0];

    // Pass 3: normalize
    for (var j = lid.x; j < row_len; j = j + 256u) {
        y[base + j] = exp(x[base + j] - row_max) / denom;
    }
}
```

This computes `exp` twice; a fused online softmax stores exp values or recomputes in registers. For attention, the FlashAttention trick (online max/sum rescaling) avoids materializing the N×N scores.

### 4.4 FlashAttention Kernel Outline

Attention computes `softmax(QKᵀ / sqrt(d) + mask) V`. Materializing `S` costs O(N²) HBM. FlashAttention tiles Q rows and K/V blocks, keeps `S` tile in shared memory/registers, and updates running `(m, l, O)` per row:

```text
for each Q tile (Br rows):
  O = 0, m = -inf, l = 0
  for each K/V tile (Bc cols) in SRAM:
    S = Q_tile @ K_tile^T * scale          // in registers/shared
    m_new = max(m, rowmax(S))
    P = exp(S - m_new)
    l = l * exp(m - m_new) + rowsum(P)
    O = O * exp(m - m_new) + P @ V_tile
    m = m_new
  O = O / l
```

In WGSL, one workgroup computes a tile of queries; `Q` tile is held in registers/shared; each thread owns a few query rows/elements. On CUDA, `cp.async`/TMA pipelines K/V loads with compute, and tensor cores (`mma.sync`) accelerate the small GEMMs. On WebGPU, use `vec4<f32>` loads and shared memory, and keep tile sizes conservative (8×8 to 16×16) — WGSL has no warp-level MMA access. In Rust ML frameworks, Candle/Burn/cubecl provide tuned kernels that you can replace or call.

---

## 5. wgpu Synchronization, Buffers, and Profiles

- **Two buffers instead of readback per step:** iterative GPU algorithms (jacobi, particles, training) keep state in storage buffers and ping-pong between two bind groups; only read back final results.
- **Explicit pipeline layouts:** when reusing bind groups, create `BindGroupLayout`/`PipelineLayout` explicitly so layouts are compatible across pipelines.
- **Uniform alignment:** std140 requires `vec3`/`vec4` and struct fields padded to 16 bytes. `#[repr(C, align(16))]` with explicit `_pad` fields avoids surprises; use `bytemuck`'s `Pod`/`Zeroable` derives.
- **Buffer sizes:** `max_storage_buffer_binding_size` is often 128 MiB; `max_buffer_size` is up to 1–4 GiB. Split large tensors into multiple bindings or use a single large buffer with offsets (`slice`).
- **Multi-dispatch dependencies:** consecutive compute passes in the same encoder are ordered by wgpu; insert `memoryBarrier` if you need WGSL-level ordering within a shader or use separate passes.
- **Async compilation and errors:** `create_shader_module` validates; on native wgpu, errors fire via `device.on_uncaptured_error` or `push_error_scope`. Set `RUST_LOG=wgpu_core=warn` for diagnostics.
- **Timestamps:** request `Features::TIMESTAMP_QUERY`, write a query set at pass begin/end, resolve to a buffer, map and read nanoseconds. Use `wgpu-profiler` or `pix`/RenderDoc on Windows.
- **Backends:** wgpu picks Vulkan/DX12/Metal automatically. For compute-only on Linux, Vulkan is usually fastest; on Apple, Metal; on CI/headless, use a software adapter (lavapipe) only for correctness, never performance.

---

## 6. CUDA, PTX, and Native Kernel Languages from Rust

`wgpu` is portable but limited (no tensor cores, restricted subgroups, no async copy for older backends). For maximum performance on NVIDIA/AMD, Rust projects use:

- **`cudarc` / `cust`:** safe-ish wrappers to load PTX/CUBIN, manage device memory, launch kernels, and use cuBLAS/cuDNN. You write kernels in CUDA C++ (or use `rust-cuda`/`krnl` to compile Rust to PTX) and launch from Rust.
- **`rust-gpu`:** compiles a subset of Rust to SPIR-V for Vulkan, enabling shared Rust code between CPU and GPU (used in game engines). Not a full Rust; check supported features.
- **`cubecl`:** the kernel language behind Burn's CUDA/wgpu backends; write one compute kernel in Rust-like syntax and compile to CUDA PTX, ROCm, Metal, WGSL, or SPIR-V. Great for portable custom kernels.
- **`candle-kernels`:** CUDA kernels for Candle (FlashAttention, quantization, LayerNorm, RoPE, etc.) compiled with `nvcc` and loaded by `candle-core` with the `cuda` feature.
- **`triton` / `cutlass` via FFI:** high-level GPU kernel DSLs from Python; less common from Rust.

CUDA execution model essentials:

```text
kernel<<<gridDim, blockDim, sharedBytes, stream>>>(args...)
threadIdx.x, blockIdx.x, blockDim.x, gridDim.x
__shared__ float tile[16][17];          // padded to avoid bank conflicts
__syncthreads();
__syncthreads_count / __ballot_sync / __shfl_down_sync  // warp primitives
float4 v = reinterpret_cast<float4*>(ptr)[i];             // vectorized 16B load
cp.async / cuda::memcpy_async / TMA       // async global->shared copy
mma.sync.aligned.m16n8k16.f32.f16.f16.f32 // tensor core matrix op
```

Warp-level primitives replace shared-memory reductions on NVIDIA: `__shfl_down_sync(0xffffffff, val, offset)` sums within a warp in 5 steps; `__reduce_add_sync` exists on newer architectures. On AMD, wavefront intrinsics (`__shfl`, `ds_bpermute`) and `mfma` instructions play the same role.

### Occupancy and Launch Configuration

- **Registers:** 255 max per thread; more registers per thread means fewer resident warps. `__launch_bounds__(threads, minBlocksPerSM)` guides the compiler.
- **Shared memory:** static + dynamic; 48 KiB default per block, opt-in up to 100+ KiB with `cudaFuncSetAttribute`/wgpu limits.
- **Threads per block:** 128–256 is a good default; 1024 hits occupancy or register limits. Ensure enough blocks to fill all SMs (grid size ≥ SMs × resident blocks); for small problems, split K (split-K GEMM) or reduce block size.
- **Memory copies:** use pinned host memory + async streams to overlap H2D/D2H with compute; batch small kernels to reduce launch overhead.

### Tensor Cores and Mixed Precision

Tensor cores do `D = A×B + C` on small matrices (e.g., m16n8k16 fp16 inputs, fp32 accumulate). To use them from WGSL is not possible; from Rust use cubecl/cudarc/candle kernels or call cuBLAS/cuBLASLt. Rules:

- Keep accumulation in fp32 for stability; inputs can be fp16/bf16/fp8.
- Tile sizes must align to MMA shapes; swizzle shared memory layouts to avoid bank conflicts and feed the MMA layout.
- FP8 formats (E4M3 for weights/activations, E5M2 for gradients) need per-tile scaling factors to preserve dynamic range; see DeepSeek-V3's FP8 recipe in the DeepSeek primer.
- Verify against a CPU fp64 reference on random and adversarial inputs (large magnitudes, denormals, all zeros).

---

## 7. Correctness and Debugging

- **Bounds and alignment:** WGSL does not automatically bounds-check dynamic indexing; guard every global load/store. In CUDA, out-of-bounds writes corrupt memory silently.
- **Race detection:** compute sanitizer (`compute-sanitizer --tool racecheck|memcheck|synccheck`) on CUDA; wgpu validation layers and RenderDoc capture on Vulkan. `workgroupBarrier()` must be reached by all invocations in a workgroup (no barrier in divergent branches — WGSL requires uniform control flow around barriers).
- **Numerical differences:** transcendental functions (`exp`, `tanh`, `pow`) may differ by ULP between vendors; reductions with atomic adds are non-deterministic. Use tolerant comparisons (`abs(a-b) <= atol + rtol*abs(b)`) in tests and document determinism guarantees.
- **Workgroup size and limits:** request only features you use; check `device.limits().max_compute_workgroup_size_x` and `max_compute_invocations_per_workgroup` (often 256). Dispatch counts are `u32`; huge arrays need grid-stride loops.
- **Testability:** factor kernels into pure functions over buffers + a CPU reference implementation. Run small sizes exhaustively (0, 1, 31, 32, 33, powers of two ±1) to catch edge cases.

---

## 8. Rust GPU Project Ladder

1. **Vector add / saxpy**: learn wgpu boilerplate, buffers, bind groups, readback, timestamp queries.
2. **Parallel reduction + prefix scan**: shared memory, barriers, multi-pass, deterministic summation.
3. **Tiled GEMM + benchmarking**: tile sizes, occupancy, arithmetic intensity, compare against `faer`/`nalgebra` CPU and roofline.
4. **Softmax + LayerNorm + RoPE kernels**: fuse elementwise ops, vectorized `vec4` loads, online max.
5. **FlashAttention forward**: online softmax, tiled Q/K/V, causal masking, test vs reference attention.
6. **FlashAttention backward**: recomputation, atomics for dK/dV, numerical gradient check.
7. **Quantized matvec (INT8/INT4)**: dequantize in registers, memory-bound GEMV, group-wise scales (GGUF-style).
8. **MoE dispatch kernel**: token routing, sorting/compaction, grouped GEMM, expert load balancing.
9. **Multi-GPU pipeline**: NCCL/RCCL or custom all-reduce, overlap compute and communication; CUDA streams and events.
10. **Custom Candle/Burn kernel**: write a cubecl or CUDA op and plug it into the framework's backward pass.

---

## 9. Exercises

1. Write a wgpu kernel that squares a `Vec<f32>` and verify results for lengths 0, 1, 255, 256, 257, 1_000_000.
2. Modify the reduction kernel to process 4 elements per thread before reducing; benchmark against the 1-element version.
3. Implement tiled GEMM in WGSL with `TILE = 16`, then benchmark against a scalar CPU version for 512×512 and compute achieved GFLOP/s and arithmetic intensity. Explain the gap to peak.
4. Add padding to the shared-memory tiles in GEMM (`tile_a[16*17]`) and measure whether bank conflicts matter on your GPU/backend (use `wgpu`/RenderDoc or compare timings).
5. Write a row-wise softmax kernel and compare numerically against a CPU `f64` reference on rows of length 1, 7, 256, 4096, and 100_000.
6. Implement FlashAttention forward in WGSL for `N=256, d=64` with causal masking; validate against naive Rust attention to within `1e-4`.
7. Write a grid-stride loop for elementwise kernels so sizes larger than `u32::MAX` threads work; test with a synthetic index offset.
8. Use timestamp queries to time 100 kernel dispatches and measure host overhead you avoid by batching into one encoder.
9. Port the reduction to CUDA using `cudarc`/`cust` if an NVIDIA GPU is available, or to `cubecl` and compile for both wgpu and CUDA; compare code and performance.
10. Write a CPU reference and GPU tests for a quantized INT8 matrix-vector multiply; verify dequantization, group scales, and zero-point handling.

---

## 10. Further Reading

- WebGPU Shading Language specification (W3C) and `wgpu` examples (`hello-compute`, `boids`, `shadow`).
- CUDA C++ Programming Guide: execution model, memory hierarchy, warp primitives, tensor cores.
- NVIDIA Nsight Compute documentation and the CUDA Best Practices Guide.
- "Programming Massively Parallel Processors" (Kirk & Hwu) and "CUDA C++ Best Practices".
- FlashAttention 1/2/3 papers and the Triton tutorials for tiling and online softmax intuition.
- Roofline model (Williams, Waterman, Patterson) and "What Every Programmer Should Know About Memory" (Drepper).
- cubecl and Candle kernel sources for production Rust GPU code.
