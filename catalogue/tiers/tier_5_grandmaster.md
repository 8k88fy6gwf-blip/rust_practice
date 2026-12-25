# Tier 5 — Grandmaster Challenges

Twenty capstone systems combining multiple Tier 3–4 disciplines—kernels, hypervisors, JITs, distributed SQL, simulation testing, ZK proofs, BFT consensus, and microkernels.

> **Grader quick commands:** `./catalogue/project_grader/pgrade list --tier tier5` · `./catalogue/project_grader/pgrade init --tier tier5` · `./catalogue/project_grader/pgrade grade --tier tier5`

Back to [Master Catalogue Hub](../README.md) · [Hints](../HINTS.md) · [Exercises](../EXERCISES.md) · [References](../REFERENCES.md) · [Progress Tracker](../PROGRESS_TRACKER.md)

## Index

| Code | Project | Core Concepts | Stack | Files |
|---|---|---|---|---|
| `81` | [Preemptive #![no_std] Operating System Kernel](#p081-preemptive-no-std-operating-system) | Bare-metal memory safety, custom heap allocators, SMP spinlocks, user-mode (Ring 3) ELF process execution, and syscalls. | bootloader, QEMU, custom #![no_std] crates | [template](../templates/tier5/p081_preemptive_no_std_operating_system.rs) · [tests](../tests/tier5/p081_preemptive_no_std_operating_system.rs) · [solution](../solutions/tier5/p081_preemptive_no_std_operating_system.rs) |
| `82` | [Type-1 Hypervisor / Virtual Machine Monitor (VMM)](#p082-type-1-hypervisor-virtual-machine) | Guest physical memory mapping, vCPU exit-loop handling, serial console emulation, and VirtIO block/net ring devices. | kvm-ioctls (or Apple Hypervisor.framework FFI) | [template](../templates/tier5/p082_type_1_hypervisor_virtual_machine.rs) · [tests](../tests/tier5/p082_type_1_hypervisor_virtual_machine.rs) · [solution](../solutions/tier5/p082_type_1_hypervisor_virtual_machine.rs) |
| `83` | [WebAssembly Runtime & Optimizing JIT Compiler](#p083-webassembly-runtime-optimizing-jit) | Stack-to-SSA lowering, bounds-check elimination via mmap guard pages, signal-based trap unwinding, and WASI syscalls. | std + custom emitter or cranelift | [template](../templates/tier5/p083_webassembly_runtime_optimizing_jit.rs) · [tests](../tests/tier5/p083_webassembly_runtime_optimizing_jit.rs) · [solution](../solutions/tier5/p083_webassembly_runtime_optimizing_jit.rs) |
| `84` | [Distributed Transactional SQL Database](#p084-distributed-transactional-sql) | Serializable snapshot isolation, distributed deadlock detection, range splitting/rebalancing, and SQL wire protocol. | tokio, custom storage & Raft | [template](../templates/tier5/p084_distributed_transactional_sql.rs) · [tests](../tests/tier5/p084_distributed_transactional_sql.rs) · [solution](../solutions/tier5/p084_distributed_transactional_sql.rs) |
| `85` | [Deterministic Simulation Testing Engine](#p085-deterministic-simulation-testing) | Abstracting all non-determinism (clocks, RNG, sockets, fsync) behind traits so any failing bug reproduces 100% from one u64 seed. | Custom single-threaded async runtime | [template](../templates/tier5/p085_deterministic_simulation_testing.rs) · [tests](../tests/tier5/p085_deterministic_simulation_testing.rs) · [solution](../solutions/tier5/p085_deterministic_simulation_testing.rs) |
| `86` | [Hardware Ray-Tracing & Global Illumination Engine](#p086-hardware-ray-tracing-global) | Bindless material/texture tables, dynamic TLAS rebuilds, motion vectors, and real-time SVGF/spatial-temporal variance-guided filtering. | wgpu (native ray queries) or ash (Vulkan) | [template](../templates/tier5/p086_hardware_ray_tracing_global.rs) · [tests](../tests/tier5/p086_hardware_ray_tracing_global.rs) · [solution](../solutions/tier5/p086_hardware_ray_tracing_global.rs) |
| `87` | [Self-Hosting Systems Programming Language Compiler](#p087-self-hosting-systems-programming) | Full frontend-to-backend pipeline, monomorphization, ABI lowering, and Stage-1 vs. Stage-2 bootstrap bit-identity verification. | std + Cranelift/LLVM backend | [template](../templates/tier5/p087_self_hosting_systems_programming.rs) · [tests](../tests/tier5/p087_self_hosting_systems_programming.rs) · [solution](../solutions/tier5/p087_self_hosting_systems_programming.rs) |
| `88` | [Distributed Object Store with Erasure Coding](#p088-distributed-object-store-with) | SIMD-accelerated Galois Field matrix multiplication, bit-rot scrubbing, consistent hashing rings, and quorum reads/writes. | tokio, wide | [template](../templates/tier5/p088_distributed_object_store_with.rs) · [tests](../tests/tier5/p088_distributed_object_store_with.rs) · [solution](../solutions/tier5/p088_distributed_object_store_with.rs) |
| `89` | [Browser HTML/CSS Layout & GPU Paint Engine](#p089-browser-html-css-layout-gpu-paint) | Complex tree invalidation, Unicode text shaping and line breaking, display-list generation, and GPU-accelerated compositing. | wgpu, cosmic-text | [template](../templates/tier5/p089_browser_html_css_layout_gpu_paint.rs) · [tests](../tests/tier5/p089_browser_html_css_layout_gpu_paint.rs) · [solution](../solutions/tier5/p089_browser_html_css_layout_gpu_paint.rs) |
| `90` | [Zero-Knowledge Proof (zk-SNARK / STARK) System](#p090-zero-knowledge-proof-zk-snark) | Montgomery multiplication, multi-scalar multiplication (MSM) parallelized across cores, and Fiat-Shamir transcript security. | rayon, custom big-int/field math | [template](../templates/tier5/p090_zero_knowledge_proof_zk_snark.rs) · [tests](../tests/tier5/p090_zero_knowledge_proof_zk_snark.rs) · [solution](../solutions/tier5/p090_zero_knowledge_proof_zk_snark.rs) |
| `91` | [Custom rustc Driver & MIR Static Analyzer](#p091-custom-rustc-driver-mir-static) | Navigating rustc_private, control-flow graph dataflow analysis, alias tracking, and emitting native compiler diagnostics. | Nightly rustc_driver | [template](../templates/tier5/p091_custom_rustc_driver_mir_static.rs) · [tests](../tests/tier5/p091_custom_rustc_driver_mir_static.rs) · [solution](../solutions/tier5/p091_custom_rustc_driver_mir_static.rs) |
| `92` | [Byzantine Fault-Tolerant (BFT) Consensus Engine](#p092-byzantine-fault-tolerant-bft) | Cryptographic quorum certificates, view-change / pacemaker liveness under asynchrony, equivocation slashing, and adversarial simulation. | Pure Sans-I/O core + ed25519 | [template](../templates/tier5/p092_byzantine_fault_tolerant_bft.rs) · [tests](../tests/tier5/p092_byzantine_fault_tolerant_bft.rs) · [solution](../solutions/tier5/p092_byzantine_fault_tolerant_bft.rs) |
| `93` | [Distributed Stream Processing Engine (Mini-Flink)](#p093-distributed-stream-processing) | Exactly-once state recovery, out-of-order late-event handling, dynamic operator scaling, and backpressure across network shuffles. | tokio, custom embedded KV | [template](../templates/tier5/p093_distributed_stream_processing.rs) · [tests](../tests/tier5/p093_distributed_stream_processing.rs) · [solution](../solutions/tier5/p093_distributed_stream_processing.rs) |
| `94` | [GPU Compute Fluid & Particle Physics Engine](#p094-gpu-compute-fluid-particle-physics) | GPU-side parallel prefix sum and radix sort for spatial grids, double-buffered storage textures, and screen-space fluid rendering. | wgpu, bytemuck | [template](../templates/tier5/p094_gpu_compute_fluid_particle_physics.rs) · [tests](../tests/tier5/p094_gpu_compute_fluid_particle_physics.rs) · [solution](../solutions/tier5/p094_gpu_compute_fluid_particle_physics.rs) |
| `95` | [Hardware-Accelerated Video Transcoder & Compositor](#p095-hardware-accelerated-video) | Unsafe hardware FFI, GPU timeline semaphores, zero-copy surface sharing, and strict audio/video presentation-timestamp sync. | ash (Vulkan), rustix | [template](../templates/tier5/p095_hardware_accelerated_video.rs) · [tests](../tests/tier5/p095_hardware_accelerated_video.rs) · [solution](../solutions/tier5/p095_hardware_accelerated_video.rs) |
| `96` | [Formal Verification & SMT Solver Engine](#p096-formal-verification-smt-solver) | Two-watched-literal propagation, VSIDS branching heuristics, congruence closure, and generating independently checkable UNSAT proofs. | std only | [template](../templates/tier5/p096_formal_verification_smt_solver.rs) · [tests](../tests/tier5/p096_formal_verification_smt_solver.rs) · [solution](../solutions/tier5/p096_formal_verification_smt_solver.rs) |
| `97` | [Autonomous Robotics SLAM & Motion Planner](#p097-autonomous-robotics-slam-motion) | Sparse Cholesky/Gauss-Newton solvers, loop-closure detection, RRT*/MPC trajectory planning, and deterministic real-time loops. | nalgebra, optional #![no_std] control core | [template](../templates/tier5/p097_autonomous_robotics_slam_motion.rs) · [tests](../tests/tier5/p097_autonomous_robotics_slam_motion.rs) · [solution](../solutions/tier5/p097_autonomous_robotics_slam_motion.rs) |
| `98` | [Decentralized P2P Mesh & Kademlia DHT Network](#p098-decentralized-p2p-mesh-kademlia) | Sybil/eclipse attack resistance, encrypted multiplexed streams, peer-discovery bootstrapping, and churn resilience. | tokio, ring | [template](../templates/tier5/p098_decentralized_p2p_mesh_kademlia.rs) · [tests](../tests/tier5/p098_decentralized_p2p_mesh_kademlia.rs) · [solution](../solutions/tier5/p098_decentralized_p2p_mesh_kademlia.rs) |
| `99` | [Distributed Build & Remote Execution System](#p099-distributed-build-remote-execution) | Hermetic build sandboxing, distributed cache deduplication, speculative execution, and streaming build logs. | tokio, rustix, tonic | [template](../templates/tier5/p099_distributed_build_remote_execution.rs) · [tests](../tests/tier5/p099_distributed_build_remote_execution.rs) · [solution](../solutions/tier5/p099_distributed_build_remote_execution.rs) |
| `100` | [Full-Stack Capability-Based Microkernel OS](#p100-full-stack-capability-based) | Zero-copy IPC fast-paths, unforgeable capability tokens, isolated userspace NVMe/VirtIO drivers, and fault-restarting services. | #![no_std], QEMU | [template](../templates/tier5/p100_full_stack_capability_based.rs) · [tests](../tests/tier5/p100_full_stack_capability_based.rs) · [solution](../solutions/tier5/p100_full_stack_capability_based.rs) |

<a id="p081-preemptive-no-std-operating-system"></a>

## 81 — Preemptive #![no_std] Operating System Kernel

**ID:** `p081_preemptive_no_std_operating_system` | **Primary Stack:** `bootloader, QEMU, custom #![no_std] crates` | **Time Budget:** `1500 ms`

Boot a 64-bit x86_64 or ARM64 kernel with 4-level virtual memory paging, interrupt handlers, a preemptive scheduler, and a virtual filesystem. You own the bare metal from CPU boot up to isolating and time-slicing multiple userspace programs.

- **Core Concepts:** Bare-metal memory safety, custom heap allocators, SMP spinlocks, user-mode (Ring 3) ELF process execution, and syscalls.
- **Milestone:** boot into an interactive userspace shell.
- **Architecture:** Pure-std slice implementing the two core kernel mechanisms behind virtual memory isolation and preemption: an x86_64 4-level canonical address splitter/joiner (`PageIndices`) and a round-robin `Scheduler` with fixed time quanta.
- **Starter / Tests / Reference:** [`templates/tier5/p081_preemptive_no_std_operating_system.rs`](../templates/tier5/p081_preemptive_no_std_operating_system.rs) · [`tests/tier5/p081_preemptive_no_std_operating_system.rs`](../tests/tier5/p081_preemptive_no_std_operating_system.rs) · [`solutions/tier5/p081_preemptive_no_std_operating_system.rs`](../solutions/tier5/p081_preemptive_no_std_operating_system.rs)

### Exercises

1. Add 5-level paging (LA57) support with a fifth 9-bit PML5 index and 57-bit canonical check.
2. Extend `Task` with a static priority level and implement multi-level feedback queue (MLFQ) scheduling.
3. Model a `PageTable` map translating virtual page numbers to physical frames with `PRESENT`, `WRITABLE`, and `USER` flags.
4. Add tick accounting (`ticks_run`, `context_switches`) to measure scheduler fairness across mixed workloads.

### Progressive Hints

<details><summary>Hint 1</summary>

On x86_64 with 4-level paging, bits 63..=48 must equal bit 47; arithmetic right-shift `((vaddr as i64) << 16) >> 16` checks and enforces canonical sign extension cleanly.

</details>
<details><summary>Hint 2</summary>

Each page-table level (PML4, PDPT, PD, PT) consumes 9 bits (`& 0x1ff`) at shifts 39, 30, 21, and 12; the page offset is the low 12 bits (`& 0xfff`).

</details>
<details><summary>Hint 3</summary>

In `Scheduler::tick`, decrement `remaining_ticks` and increment `slice_used`; exit when work hits zero, or rotate back to the ready queue only when the quantum expires and another task is waiting.

</details>

### References

- Writing an OS in Rust (Philipp Oppermann) — Introduction to Paging
- Intel 64 and IA-32 Architectures Software Developer's Manual, Vol. 3A, Ch. 4 (Paging)
- OSDev Wiki — Paging & Preemptive Multitasking

**Try it:** `./catalogue/project_grader/pgrade init --project 81 && ./catalogue/project_grader/pgrade grade --project 81`

---

<a id="p082-type-1-hypervisor-virtual-machine"></a>

## 82 — Type-1 Hypervisor / Virtual Machine Monitor (VMM)

**ID:** `p082_type_1_hypervisor_virtual_machine` | **Primary Stack:** `kvm-ioctls (or Apple Hypervisor.framework FFI)` | **Time Budget:** `1500 ms`

Build a Firecracker-style microVM monitor that boots an unmodified Linux kernel using hardware virtualization (Linux KVM or Apple Hypervisor). The CPU runs guest instructions natively until a privileged operation traps into your VMM to emulate virtual hardware.

- **Core Concepts:** Guest physical memory mapping, vCPU exit-loop handling, serial console emulation, and VirtIO block/net ring devices.
- **Milestone:** boot a Linux guest in under 200 ms.
- **Architecture:** Models a VMM's guest physical address space (`GuestMemory`) as sorted, non-overlapping host-backed `MemoryRegion` slots with checked arithmetic and bounds-safe `read`/`write` accessors.
- **Starter / Tests / Reference:** [`templates/tier5/p082_type_1_hypervisor_virtual_machine.rs`](../templates/tier5/p082_type_1_hypervisor_virtual_machine.rs) · [`tests/tier5/p082_type_1_hypervisor_virtual_machine.rs`](../tests/tier5/p082_type_1_hypervisor_virtual_machine.rs) · [`solutions/tier5/p082_type_1_hypervisor_virtual_machine.rs`](../solutions/tier5/p082_type_1_hypervisor_virtual_machine.rs)

### Exercises

1. Support splitting `read`/`write` transparently across two adjacent mapped regions.
2. Add a `unmap_region(slot)` method and handle clean slot recycling.
3. Implement a read-only `ROM` flag on `MemoryRegion` that returns a fault error on guest writes.
4. Attach a minimal MMIO exit callback table so accesses in an unbacked MMIO window emulate a 16550 serial console.

### Progressive Hints

<details><summary>Hint 1</summary>

Check `size == 0` first and use `checked_add` for `guest_addr + size` so wrap-around ranges near `u64::MAX` return `MemoryError::AddressOverflow`.

</details>
<details><summary>Hint 2</summary>

Two half-open intervals `[a, a_end)` and `[b, b_end)` overlap if and only if `a < b_end && b < a_end`.

</details>
<details><summary>Hint 3</summary>

Compute the slice offset relative to `region.guest_addr` only after verifying the entire `[gpa, gpa + len)` fits inside a single region.

</details>

### References

- Firecracker Architecture & Design Documentation (AWS)
- Linux KVM API Documentation (`KVM_SET_USER_MEMORY_REGION`)
- rust-vmm `vm-memory` crate design guide

**Try it:** `./catalogue/project_grader/pgrade init --project 82 && ./catalogue/project_grader/pgrade grade --project 82`

---

<a id="p083-webassembly-runtime-optimizing-jit"></a>

## 83 — WebAssembly Runtime & Optimizing JIT Compiler

**ID:** `p083_webassembly_runtime_optimizing_jit` | **Primary Stack:** `std + custom emitter or cranelift` | **Time Budget:** `1500 ms`

Implement a spec-compliant WebAssembly virtual machine from scratch—binary validator, trap- handled linear memory guard pages, and native JIT. Guard pages let you skip explicit bounds checks in JIT code by letting the OS catch out-of-bounds memory accesses via signals.

- **Core Concepts:** Stack-to-SSA lowering, bounds-check elimination via mmap guard pages, signal-based trap unwinding, and WASI syscalls.
- **Milestone:** pass the official WebAssembly core spec test suite.
- **Architecture:** Implements an abstract operand type stack validator (`validate_function`) that verifies WebAssembly straight-line instruction streams against parameter types, local variable declarations, and declared result signatures.
- **Starter / Tests / Reference:** [`templates/tier5/p083_webassembly_runtime_optimizing_jit.rs`](../templates/tier5/p083_webassembly_runtime_optimizing_jit.rs) · [`tests/tier5/p083_webassembly_runtime_optimizing_jit.rs`](../tests/tier5/p083_webassembly_runtime_optimizing_jit.rs) · [`solutions/tier5/p083_webassembly_runtime_optimizing_jit.rs`](../solutions/tier5/p083_webassembly_runtime_optimizing_jit.rs)

### Exercises

1. Add structured control flow frames (`Block`, `Loop`, `If`, `Else`, `End`) with polymorphic unreachable stack handling.
2. Add integer conversion instructions (`I32WrapI64`, `I64ExtendI32S`) and bitwise ops.
3. Write a stack-to-register bytecode interpreter executing validated `FuncSpec` functions.
4. Detect unused locals or dead stack values in an extra lint pass.

### Progressive Hints

<details><summary>Hint 1</summary>

WebAssembly numbers parameters first (`0..params.len()`), followed immediately by declared locals (`params.len()..params.len() + locals.len()`).

</details>
<details><summary>Hint 2</summary>

For `Select`, pop the `I32` condition first, then `else_ty`, then `then_ty`, verify both value types match, and push that type back.

</details>
<details><summary>Hint 3</summary>

After processing all instructions, the remaining abstract stack must exactly equal `spec.results`.

</details>

### References

- WebAssembly Core Specification 2.0 — Section 3 (Validation)
- Cranelift Code Generator Design Notes (Bytecode Alliance)
- Bring Your Own WebAssembly Runtime — Validation Chapter

**Try it:** `./catalogue/project_grader/pgrade init --project 83 && ./catalogue/project_grader/pgrade grade --project 83`

---

<a id="p084-distributed-transactional-sql"></a>

## 84 — Distributed Transactional SQL Database

**ID:** `p084_distributed_transactional_sql` | **Primary Stack:** `tokio, custom storage & Raft` | **Time Budget:** `1500 ms`

Combine a B-Tree/LSM storage engine, Raft consensus, Multi-Version Concurrency Control (MVCC), and Two-Phase Commit (2PC) across sharded nodes. MVCC lets readers see consistent historical snapshots without blocking writers, while 2PC coordinates atomic commits across shards.

- **Core Concepts:** Serializable snapshot isolation, distributed deadlock detection, range splitting/rebalancing, and SQL wire protocol.
- **Milestone:** survive Jepsen-style kill-9 and network partition tests without data loss.
- **Architecture:** Implements an in-memory Multi-Version Concurrency Control (`MvccStore`) engine providing snapshot isolation reads, read-your-own-writes buffering, tombstoned deletes, and first-committer-wins write-write conflict detection.
- **Starter / Tests / Reference:** [`templates/tier5/p084_distributed_transactional_sql.rs`](../templates/tier5/p084_distributed_transactional_sql.rs) · [`tests/tier5/p084_distributed_transactional_sql.rs`](../tests/tier5/p084_distributed_transactional_sql.rs) · [`solutions/tier5/p084_distributed_transactional_sql.rs`](../solutions/tier5/p084_distributed_transactional_sql.rs)

### Exercises

1. Implement Serializable Snapshot Isolation (SSI) tracking read-sets to detect write skew anomalies.
2. Add garbage collection (`vacuum`) to prune historical versions older than the minimum active `snapshot_ts`.
3. Support range scans (`scan(tx, start, end)`) merging snapshot history with buffered writes.
4. Add a Two-Phase Commit (`prepare`/`commit_prepared`) coordinator across two `MvccStore` shards.

### Progressive Hints

<details><summary>Hint 1</summary>

Each key stores a `Vec<(commit_ts, Option<String>)>` appended in strictly increasing timestamp order; `None` represents a committed deletion.

</details>
<details><summary>Hint 2</summary>

When reading, check the transaction's local write buffer before scanning the key's committed history backward for the latest entry with `ts <= snapshot_ts`.

</details>
<details><summary>Hint 3</summary>

On `commit`, verify no key in `writes` has a latest committed version strictly newer than `snapshot_ts` before bumping `commit_ts` and appending all writes atomically.

</details>

### References

- A Critique of ANSI SQL Isolation Levels (Berenson et al., 1995)
- Serializable Isolation for Snapshot Databases (Cahill et al., 2008)
- Designing Data-Intensive Applications, Ch. 7 (Transactions)

**Try it:** `./catalogue/project_grader/pgrade init --project 84 && ./catalogue/project_grader/pgrade grade --project 84`

---

<a id="p085-deterministic-simulation-testing"></a>

## 85 — Deterministic Simulation Testing Engine

**ID:** `p085_deterministic_simulation_testing` | **Primary Stack:** `Custom single-threaded async runtime` | **Time Budget:** `1500 ms`

Build a FoundationDB-inspired deterministic simulator that runs an entire distributed cluster inside one thread with virtual time, disk corruption, and packet loss. By controlling every source of randomness, rare distributed bugs that happen once a year in production become 100% reproducible.

- **Core Concepts:** Abstracting all non-determinism (clocks, RNG, sockets, fsync) behind traits so any failing bug reproduces 100% from one u64 seed.
- **Milestone:** simulate 10 years of cluster faults in 60 seconds of wall-clock time.
- **Architecture:** Pure-std FoundationDB-style simulation nucleus combining a non-zero-seeded `XorShift64` PRNG, monotonic virtual clock, and a min-heap discrete-event `Simulator` ordered by `(timestamp, insertion_seq)`.
- **Starter / Tests / Reference:** [`templates/tier5/p085_deterministic_simulation_testing.rs`](../templates/tier5/p085_deterministic_simulation_testing.rs) · [`tests/tier5/p085_deterministic_simulation_testing.rs`](../tests/tier5/p085_deterministic_simulation_testing.rs) · [`solutions/tier5/p085_deterministic_simulation_testing.rs`](../solutions/tier5/p085_deterministic_simulation_testing.rs)

### Exercises

1. Add packet drop and duplication probabilities to `Simulator` seeded from the same PRNG.
2. Model named nodes and network partitions that block or buffer messages between subsets of nodes.
3. Add a crash-and-restart event that wipes volatile state while preserving simulated fsynced disk pages.
4. Record a seed-reproducible invariant checker that shrinks failing schedules to minimal event counts.

### Progressive Hints

<details><summary>Hint 1</summary>

Replace seed `0` with a non-zero constant because `XorShift64` has an absorbing fixed point at zero.

</details>
<details><summary>Hint 2</summary>

Rust's `BinaryHeap` is a max-heap; reverse `Ord` comparisons on `(at, seq)` so the earliest event (and lowest sequence number on ties) pops first.

</details>
<details><summary>Hint 3</summary>

Only advance `self.now` when popping an event in `step()`, never when scheduling future events.

</details>

### References

- FoundationDB — Testing Distributed Systems with Deterministic Simulation (Will Wilson)
- Turmoil (Tokio) deterministic network simulation design
- Xorshift RNGs (George Marsaglia, 2003)

**Try it:** `./catalogue/project_grader/pgrade init --project 85 && ./catalogue/project_grader/pgrade grade --project 85`

---

<a id="p086-hardware-ray-tracing-global"></a>

## 86 — Hardware Ray-Tracing & Global Illumination Engine

**ID:** `p086_hardware_ray_tracing_global` | **Primary Stack:** `wgpu (native ray queries) or ash (Vulkan)` | **Time Budget:** `1500 ms`

Build a real-time path-traced renderer using hardware ray queries / acceleration structures (BLAS/TLAS), ReSTIR GI resampling, and temporal denoising. ReSTIR reuses light samples across neighboring pixels and frames to render cinematic indirect lighting at 60 FPS.

- **Core Concepts:** Bindless material/texture tables, dynamic TLAS rebuilds, motion vectors, and real-time SVGF/spatial-temporal variance-guided filtering.
- **Milestone:** render dynamic multi-bounce lighting at 60 FPS.
- **Architecture:** Implements the slab-method ray-AABB intersection test (`Aabb::intersect`) and a recursive binary `BvhNode` acceleration structure splitting primitives along their widest spatial axis.
- **Starter / Tests / Reference:** [`templates/tier5/p086_hardware_ray_tracing_global.rs`](../templates/tier5/p086_hardware_ray_tracing_global.rs) · [`tests/tier5/p086_hardware_ray_tracing_global.rs`](../tests/tier5/p086_hardware_ray_tracing_global.rs) · [`solutions/tier5/p086_hardware_ray_tracing_global.rs`](../solutions/tier5/p086_hardware_ray_tracing_global.rs)

### Exercises

1. Upgrade `BvhNode::build` to use the Surface Area Heuristic (SAH) instead of median splitting.
2. Flatten `BvhNode` into a cache-friendly contiguous `Vec<FlatBvhNode>` array for iterative traversal.
3. Add Möller–Trumbore ray-triangle intersection and return the closest actual triangle hit.
4. Implement simple lambertian path tracing with cosine-weighted hemisphere sampling over the BVH.

### Progressive Hints

<details><summary>Hint 1</summary>

When `ray.dir[axis].abs()` is near zero, avoid dividing by zero: miss immediately if `ray.orig[axis]` lies outside `[min, max]`, otherwise leave `[t_min, t_max]` unchanged.

</details>
<details><summary>Hint 2</summary>

For negative ray directions, swap the computed `t0` and `t1` before intersecting with the running `[t_min, t_max]` interval.

</details>
<details><summary>Hint 3</summary>

Sort primitives by box centroid (`min + max`) along the widest bounding-box axis before splitting in half to keep subtrees balanced.

</details>

### References

- Ray Tracing: The Next Week (Peter Shirley) — Bounding Volume Hierarchies
- An Efficient and Robust Ray-Box Intersection Algorithm (Williams et al., 2005)
- Physically Based Rendering (PBRT), Ch. 4 (Primitives and Intersection Acceleration)

**Try it:** `./catalogue/project_grader/pgrade init --project 86 && ./catalogue/project_grader/pgrade grade --project 86`

---

<a id="p087-self-hosting-systems-programming"></a>

## 87 — Self-Hosting Systems Programming Language Compiler

**ID:** `p087_self_hosting_systems_programming` | **Primary Stack:** `std + Cranelift/LLVM backend` | **Time Budget:** `1500 ms`

Design a statically typed systems language with algebraic data types, generics, and region/ownership checks—then rewrite the compiler in itself. Self-hosting is the ultimate compiler stress test: compiling the compiler twice must produce bit-identical binaries.

- **Core Concepts:** Full frontend-to-backend pipeline, monomorphization, ABI lowering, and Stage-1 vs. Stage-2 bootstrap bit-identity verification.
- **Milestone:** compile the compiler with itself and produce an identical binary.
- **Architecture:** Implements a recursive lexical type checker (`type_check`) for a simply-typed functional core AST supporting literals, variables, arithmetic, equality, conditionals, `let` bindings, lambdas, and function application.
- **Starter / Tests / Reference:** [`templates/tier5/p087_self_hosting_systems_programming.rs`](../templates/tier5/p087_self_hosting_systems_programming.rs) · [`tests/tier5/p087_self_hosting_systems_programming.rs`](../tests/tier5/p087_self_hosting_systems_programming.rs) · [`solutions/tier5/p087_self_hosting_systems_programming.rs`](../solutions/tier5/p087_self_hosting_systems_programming.rs)

### Exercises

1. Add Hindley-Milner type inference using unification and type variables.
2. Extend `Expr` with product types (`Tuple`, `Fst`, `Snd`) and sum types (`Match`).
3. Write a tree-walking evaluator and verify progress/preservation on well-typed programs.
4. Lower typed ASTs to a simple stack-machine bytecode or C backend.

### Progressive Hints

<details><summary>Hint 1</summary>

Clone the lexical `HashMap` environment when entering `Let` or `Lam` so inner bindings shadow outer names without leaking outward.

</details>
<details><summary>Hint 2</summary>

In `Eq`, verify both operands have identical types and return `Type::Bool`; in `If`, require a `Bool` condition and matching branch types.

</details>
<details><summary>Hint 3</summary>

In `App`, check that the callee evaluates to `Type::Fn(param_ty, ret_ty)` before comparing `param_ty` with the argument type.

</details>

### References

- Types and Programming Languages (Benjamin Pierce), Ch. 9 (Simply Typed Lambda-Calculus)
- Crafting Interpreters (Robert Nystrom)
- Algorithm W Step by Step (Martin Grabmüller)

**Try it:** `./catalogue/project_grader/pgrade init --project 87 && ./catalogue/project_grader/pgrade grade --project 87`

---

<a id="p088-distributed-object-store-with"></a>

## 88 — Distributed Object Store with Erasure Coding

**ID:** `p088_distributed_object_store_with` | **Primary Stack:** `tokio, wide` | **Time Budget:** `1500 ms`

Build a mini-S3 cluster that stripes objects across nodes using Reed-Solomon Galois Field GF(28) erasure coding with automatic background healing. Erasure coding achieves higher durability than 3× replication at a fraction of the raw disk overhead.

- **Core Concepts:** SIMD-accelerated Galois Field matrix multiplication, bit-rot scrubbing, consistent hashing rings, and quorum reads/writes.
- **Milestone:** reconstruct full objects cleanly while 30% of storage nodes are permanently offline.
- **Architecture:** Pure-std Galois Field `GF(2^8)` arithmetic modulo `0x11d` paired with RAID-6 style `(P, Q)` parity encoding and exact 1- or 2-erasure linear recovery over byte shards.
- **Starter / Tests / Reference:** [`templates/tier5/p088_distributed_object_store_with.rs`](../templates/tier5/p088_distributed_object_store_with.rs) · [`tests/tier5/p088_distributed_object_store_with.rs`](../tests/tier5/p088_distributed_object_store_with.rs) · [`solutions/tier5/p088_distributed_object_store_with.rs`](../solutions/tier5/p088_distributed_object_store_with.rs)

### Exercises

1. Precompute `exp` and `log` lookup tables to replace the 8-iteration `gf_mul` loop with O(1) table lookups.
2. Generalize `(P, Q)` to arbitrary `(k, m)` Reed-Solomon encoding using a Vandermonde matrix and Gaussian elimination.
3. Add per-shard CRC32 checksums to detect silent bit-rot before reconstruction.
4. Benchmark encoding throughput on 1 MiB objects and compare row-wise vs. chunked memory access.

### Progressive Hints

<details><summary>Hint 1</summary>

Addition and subtraction in `GF(2^8)` are both bitwise XOR (`^`); multiplication shifts left and XORs `0x1d` whenever the high bit `0x80` overflows.

</details>
<details><summary>Hint 2</summary>

By Fermat's Little Theorem in `GF(2^8)`, every non-zero element `a` satisfies `a^255 = 1`, so `a^254` is its multiplicative inverse.

</details>
<details><summary>Hint 3</summary>

For two missing shards `x` and `y`, solve `dx ^ dy = p_xy` and `g^x*dx ^ g^y*dy = q_xy` directly: `dx = (q_xy ^ g^y * p_xy) * inv(g^x ^ g^y)`.

</details>

### References

- The Mathematics of RAID-6 (H. Peter Anvin)
- Reed-Solomon Codes for Coders (Wikiversity)
- Backblaze Open-Source Reed-Solomon Implementation Notes

**Try it:** `./catalogue/project_grader/pgrade init --project 88 && ./catalogue/project_grader/pgrade grade --project 88`

---

<a id="p089-browser-html-css-layout-gpu-paint"></a>

## 89 — Browser HTML/CSS Layout & GPU Paint Engine

**ID:** `p089_browser_html_css_layout_gpu_paint` | **Primary Stack:** `wgpu, cosmic-text` | **Time Budget:** `1500 ms`

Parse HTML5 and CSS3 into a DOM and style tree, compute cascade/specificity, solve block/inline/Flexbox/Grid layout, and paint via GPU. Layout engines turn nested document trees and complex CSS constraints into exact screen rectangles and textured draw calls.

- **Core Concepts:** Complex tree invalidation, Unicode text shaping and line breaking, display-list generation, and GPU-accelerated compositing.
- **Milestone:** accurately render real-world documentation pages and Acid2-style layout tests.
- **Architecture:** Implements a byte-scanning CSS selector specificity parser (`parse_specificity`) producing comparable `(ids, classes, elements)` tuples and a cascade winner selector respecting specificity then source order.
- **Starter / Tests / Reference:** [`templates/tier5/p089_browser_html_css_layout_gpu_paint.rs`](../templates/tier5/p089_browser_html_css_layout_gpu_paint.rs) · [`tests/tier5/p089_browser_html_css_layout_gpu_paint.rs`](../tests/tier5/p089_browser_html_css_layout_gpu_paint.rs) · [`solutions/tier5/p089_browser_html_css_layout_gpu_paint.rs`](../solutions/tier5/p089_browser_html_css_layout_gpu_paint.rs)

### Exercises

1. Support selector lists separated by `,` and functional pseudo-classes like `:not(...)` and `:is(...)`.
2. Add `!important` and origin layers (user-agent, user, author) to `cascade_winner`.
3. Build a minimal DOM tree matcher that determines whether a selector matches a given element node.
4. Implement block-box margin/border/padding/content rectangle layout computation.

### Progressive Hints

<details><summary>Hint 1</summary>

Count `#id` in `ids`; `.class`, `[attr]`, and single-colon `:pseudo-class` in `classes`; type identifiers and double-colon `::pseudo-element` in `elements`; ignore `*` and combinators.

</details>
<details><summary>Hint 2</summary>

Deriving `PartialOrd` and `Ord` on `Specificity` in field order `(ids, classes, elements)` gives exact lexicographic CSS specificity comparison.

</details>
<details><summary>Hint 3</summary>

When resolving the cascade, break specificity ties in favor of the larger source index via `max_by_key(|(idx, (sel, _))| (parse_specificity(sel), *idx))`.

</details>

### References

- W3C Selectors Level 4 — Calculating a Selector's Specificity
- Let's Build a Browser Engine! (Matt Brubeck)
- MDN Web Docs — CSS Specificity & Cascade

**Try it:** `./catalogue/project_grader/pgrade init --project 89 && ./catalogue/project_grader/pgrade grade --project 89`

---

<a id="p090-zero-knowledge-proof-zk-snark"></a>

## 90 — Zero-Knowledge Proof (zk-SNARK / STARK) System

**ID:** `p090_zero_knowledge_proof_zk_snark` | **Primary Stack:** `rayon, custom big-int/field math` | **Time Budget:** `1500 ms`

Implement finite-field arithmetic, Number Theoretic Transforms (NTT), polynomial commitments, and a complete R1CS or PLONK prover and verifier. Zero-knowledge proofs let you mathematically prove you ran a computation correctly without revealing your secret inputs.

- **Core Concepts:** Montgomery multiplication, multi-scalar multiplication (MSM) parallelized across cores, and Fiat-Shamir transcript security.
- **Milestone:** generate and verify a succinct proof of a SHA-256 preimage.
- **Architecture:** Implements modular arithmetic over the NTT-friendly prime `P = 998_244_353` (`119 * 2^23 + 1`), an iterative in-place Cooley-Tukey `ntt`, and NTT-based polynomial convolution (`poly_mul_ntt`).
- **Starter / Tests / Reference:** [`templates/tier5/p090_zero_knowledge_proof_zk_snark.rs`](../templates/tier5/p090_zero_knowledge_proof_zk_snark.rs) · [`tests/tier5/p090_zero_knowledge_proof_zk_snark.rs`](../tests/tier5/p090_zero_knowledge_proof_zk_snark.rs) · [`solutions/tier5/p090_zero_knowledge_proof_zk_snark.rs`](../solutions/tier5/p090_zero_knowledge_proof_zk_snark.rs)

### Exercises

1. Replace `u128` modulo reduction with Montgomery multiplication for faster inner butterfly loops.
2. Add polynomial evaluation and Lagrange interpolation over multiplicative cosets.
3. Implement a simple R1CS constraint checker (`(A·w) ∘ (B·w) = C·w`) over the same prime field.
4. Add a Fiat-Shamir transcript helper hashing field elements to derive deterministic verifier challenges.

### Progressive Hints

<details><summary>Hint 1</summary>

Cast operands to `u128` inside `mod_mul` so the product `(P - 1)^2` never overflows `u64` before reducing modulo `MOD`.

</details>
<details><summary>Hint 2</summary>

Perform the bit-reversal permutation before iterative butterfly stages of length `2, 4, 8, ..., n`, with stage root `PRIMITIVE_ROOT^((MOD - 1) / len)`.

</details>
<details><summary>Hint 3</summary>

For inverse NTT, invert the stage root and multiply every output entry by `mod_inv(n as u64)` at the end.

</details>

### References

- Vitalik Buterin — STARKs, Part I: Proofs with Polynomials
- CP-Algorithms — Number Theoretic Transform (NTT)
- Introduction to Algorithms (CLRS), Ch. 30 (Polynomials and the FFT)

**Try it:** `./catalogue/project_grader/pgrade init --project 90 && ./catalogue/project_grader/pgrade grade --project 90`

---

<a id="p091-custom-rustc-driver-mir-static"></a>

## 91 — Custom rustc Driver & MIR Static Analyzer

**ID:** `p091_custom_rustc_driver_mir_static` | **Primary Stack:** `Nightly rustc_driver` | **Time Budget:** `1500 ms`

Hook directly into the Rust compiler's internal Mid-Level Intermediate Representation (MIR) to build a custom static verifier or lint pass. MIR is the simplified control-flow graph that rustc itself uses for borrow checking, making it ideal for custom bug detectors.

- **Core Concepts:** Navigating rustc_private, control-flow graph dataflow analysis, alias tracking, and emitting native compiler diagnostics.
- **Milestone:** statically detect panics, lock-ordering deadlocks, or missing unsafe invariants in real crates.
- **Architecture:** Represents compiler basic blocks as a directed adjacency-list `Cfg` and provides BFS reachability plus iterative fixed-point dominator set computation.
- **Starter / Tests / Reference:** [`templates/tier5/p091_custom_rustc_driver_mir_static.rs`](../templates/tier5/p091_custom_rustc_driver_mir_static.rs) · [`tests/tier5/p091_custom_rustc_driver_mir_static.rs`](../tests/tier5/p091_custom_rustc_driver_mir_static.rs) · [`solutions/tier5/p091_custom_rustc_driver_mir_static.rs`](../solutions/tier5/p091_custom_rustc_driver_mir_static.rs)

### Exercises

1. Compute immediate dominators (`idom`) and build the dominator tree.
2. Detect natural loops from back-edges `(u -> v)` where `v` dominates `u`.
3. Add a reaching-definitions or uninitialized-variable forward dataflow analysis on the same `Cfg`.
4. Compute post-dominators on the reversed CFG to identify control dependencies.

### Progressive Hints

<details><summary>Hint 1</summary>

Initialize `dom[entry] = {entry}` and `dom[b] = all_reachable_blocks` for every other reachable block; unreachable blocks keep an empty set.

</details>
<details><summary>Hint 2</summary>

On each iteration, set `dom[b] = {b} ∪ ⋂_{p ∈ reachable_preds(b)} dom[p]` until no set changes.

</details>
<details><summary>Hint 3</summary>

Guard against unreachable predecessors so a dead block never intersects an empty set into a live block's dominators.

</details>

### References

- A Simple, Fast Dominance Algorithm (Cooper, Harvey, and Kennedy, 2001)
- rustc-dev-guide — The MIR (Mid-Level IR) & Dataflow Analysis
- Engineering a Compiler (Cooper & Torczon), Ch. 8–9

**Try it:** `./catalogue/project_grader/pgrade init --project 91 && ./catalogue/project_grader/pgrade grade --project 91`

---

<a id="p092-byzantine-fault-tolerant-bft"></a>

## 92 — Byzantine Fault-Tolerant (BFT) Consensus Engine

**ID:** `p092_byzantine_fault_tolerant_bft` | **Primary Stack:** `Pure Sans-I/O core + ed25519` | **Time Budget:** `1500 ms`

Implement a modern pipelined BFT protocol (HotStuff or Tendermint) that reaches finality even when up to one-third of validators act maliciously. Unlike Raft (which only handles crashes), BFT tolerates lying, equivocating, and colluding nodes.

- **Core Concepts:** Cryptographic quorum certificates, view-change / pacemaker liveness under asynchrony, equivocation slashing, and adversarial simulation.
- **Milestone:** prove safety and liveness under Byzantine equivocation and network splits.
- **Architecture:** Models a HotStuff-style `ValidatorSet` with `n = 3f + 1` fault tolerance, verifying quorum certificate membership, uniqueness, view/hash agreement, `2f + 1` quorum threshold, and same-view equivocation.
- **Starter / Tests / Reference:** [`templates/tier5/p092_byzantine_fault_tolerant_bft.rs`](../templates/tier5/p092_byzantine_fault_tolerant_bft.rs) · [`tests/tier5/p092_byzantine_fault_tolerant_bft.rs`](../tests/tier5/p092_byzantine_fault_tolerant_bft.rs) · [`solutions/tier5/p092_byzantine_fault_tolerant_bft.rs`](../solutions/tier5/p092_byzantine_fault_tolerant_bft.rs)

### Exercises

1. Implement HotStuff's safe-node voting predicate combining the locked QC view and extension ancestry.
2. Simulate the 3-chain commit rule (Prepare → Pre-Commit → Commit) over a vector of chained blocks.
3. Add weighted validator stake voting with a `> 2/3 * total_stake` threshold.
4. Generate compact slashing evidence structs containing both conflicting votes for equivocation.

### Progressive Hints

<details><summary>Hint 1</summary>

For `n` validators, maximum tolerated Byzantine faults is `(n - 1) / 3` and the quorum size is `2 * f + 1`.

</details>
<details><summary>Hint 2</summary>

Check every vote's `view`, `block_hash`, membership in `ValidatorSet`, and uniqueness before checking `seen.len() >= quorum_size()`.

</details>
<details><summary>Hint 3</summary>

Equivocation occurs when the same `(view, voter)` signs two distinct `block_hash` values; repeating the exact same vote is not equivocation.

</details>

### References

- HotStuff: BFT Consensus with Linearity and Responsiveness (Yin et al., 2019)
- Tendermint: Consensus without Mining (Buchman, 2016)
- Decentralized Thoughts — HotStuff & Quorum Intersection Notes

**Try it:** `./catalogue/project_grader/pgrade init --project 92 && ./catalogue/project_grader/pgrade grade --project 92`

---

<a id="p093-distributed-stream-processing"></a>

## 93 — Distributed Stream Processing Engine (Mini-Flink)

**ID:** `p093_distributed_stream_processing` | **Primary Stack:** `tokio, custom embedded KV` | **Time Budget:** `1500 ms`

Execute stateful windowed aggregations over unbounded event streams with event-time watermarks and distributed Chandy-Lamport checkpoints. Watermarks track late-arriving data while barrier checkpoints guarantee exact-once recovery after worker crashes.

- **Core Concepts:** Exactly-once state recovery, out-of-order late-event handling, dynamic operator scaling, and backpressure across network shuffles.
- **Milestone:** kill worker nodes mid-stream and recover with zero lost or duplicated counts.
- **Architecture:** Pure-std event-time streaming operator (`TumblingWindowAgg`) maintaining a monotonic watermark (`max_event_time - allowed_lateness`), dropping late arrivals, and emitting closed tumbling windows in ascending order.
- **Starter / Tests / Reference:** [`templates/tier5/p093_distributed_stream_processing.rs`](../templates/tier5/p093_distributed_stream_processing.rs) · [`tests/tier5/p093_distributed_stream_processing.rs`](../tests/tier5/p093_distributed_stream_processing.rs) · [`solutions/tier5/p093_distributed_stream_processing.rs`](../solutions/tier5/p093_distributed_stream_processing.rs)

### Exercises

1. Add sliding (hopping) windows parameterized by both `window_size` and `slide`.
2. Support session windows that merge adjacent events separated by less than an inactivity gap.
3. Add key-partitioned windows (`key: String`) and checkpoint/restore snapshots via serializable state.
4. Model Chandy-Lamport checkpoint barriers propagating across two chained operators.

### Progressive Hints

<details><summary>Hint 1</summary>

Map an `event_time` to its tumbling window start via integer division: `(event_time / window_size) * window_size`.

</details>
<details><summary>Hint 2</summary>

Never let the watermark move backward when out-of-order events arrive with smaller timestamps.

</details>
<details><summary>Hint 3</summary>

A window `[start, start + window_size)` is ready to emit as soon as `start + window_size <= watermark`.

</details>

### References

- The Dataflow Model (Akidau et al., Google, 2015)
- Apache Flink Documentation — Event Time and Watermarks
- Lightweight Snapshots for Distributed Systems (Chandy & Lamport, 1985)

**Try it:** `./catalogue/project_grader/pgrade init --project 93 && ./catalogue/project_grader/pgrade grade --project 93`

---

<a id="p094-gpu-compute-fluid-particle-physics"></a>

## 94 — GPU Compute Fluid & Particle Physics Engine

**ID:** `p094_gpu_compute_fluid_particle_physics` | **Primary Stack:** `wgpu, bytemuck` | **Time Budget:** `1500 ms`

Simulate hundreds of thousands of fluid or snow/sand particles entirely on the GPU using FLIP, SPH, or MLS-MPM compute pipelines. Keeping particle sorting and grid transfers 100% on the GPU avoids slow CPU-GPU bus bottlenecks.

- **Core Concepts:** GPU-side parallel prefix sum and radix sort for spatial grids, double-buffered storage textures, and screen-space fluid rendering.
- **Milestone:** run 500k+ interactive 3D particles at 60 FPS with zero CPU readbacks.
- **Architecture:** Implements uniform-grid 3D spatial hashing (`cell_coords`, `hash_cell`) and a `SpatialHashGrid` returning candidate particle indices from the 27-cell `3×3×3` neighborhood around any query point.
- **Starter / Tests / Reference:** [`templates/tier5/p094_gpu_compute_fluid_particle_physics.rs`](../templates/tier5/p094_gpu_compute_fluid_particle_physics.rs) · [`tests/tier5/p094_gpu_compute_fluid_particle_physics.rs`](../tests/tier5/p094_gpu_compute_fluid_particle_physics.rs) · [`solutions/tier5/p094_gpu_compute_fluid_particle_physics.rs`](../solutions/tier5/p094_gpu_compute_fluid_particle_physics.rs)

### Exercises

1. Replace the `HashMap` with a GPU-style flat `cell_start` / `cell_count` prefix-sum array.
2. Filter candidate indices by exact Euclidean distance `<= search_radius`.
3. Implement a simple SPH density and pressure accumulation loop using the Poly6 and Spiky kernels.
4. Handle periodic boundary wrapping across a finite simulation domain box.

### Progressive Hints

<details><summary>Hint 1</summary>

Use `.floor()` before casting to `i32` so negative positions like `-0.1` map to cell `-1` instead of truncating toward zero.

</details>
<details><summary>Hint 2</summary>

XOR products of coordinates with large distinct primes (`73_856_093`, `19_349_663`, `83_492_791`) before taking `% table_size` to avoid axis-aligned clustering.

</details>
<details><summary>Hint 3</summary>

Loop `dx, dy, dz` over `-1..=1` to cover all 27 cells adjacent to (and including) the query cell.

</details>

### References

- Particle-Based Fluid Simulation for Interactive Applications (Müller et al., 2003)
- Optimized Spatial Hashing for Collision Detection of Deformable Objects (Teschner et al., 2003)
- GPU Gems 3, Ch. 29 (Real-Time Rigid Body Simulation on GPUs)

**Try it:** `./catalogue/project_grader/pgrade init --project 94 && ./catalogue/project_grader/pgrade grade --project 94`

---

<a id="p095-hardware-accelerated-video"></a>

## 95 — Hardware-Accelerated Video Transcoder & Compositor

**ID:** `p095_hardware_accelerated_video` | **Primary Stack:** `ash (Vulkan), rustix` | **Time Budget:** `1500 ms`

Build a real-time multi-track video pipeline using hardware decode/encode APIs (Vulkan Video / VA- API) and zero-copy DMA-BUF GPU compositing. Hardware silicon decoders and zero-copy memory sharing let you blend multiple 4K60 streams without touching CPU RAM.

- **Core Concepts:** Unsafe hardware FFI, GPU timeline semaphores, zero-copy surface sharing, and strict audio/video presentation-timestamp sync.
- **Milestone:** transcode and composite multiple 4K60 streams with minimal CPU usage.
- **Architecture:** Generic presentation-timestamp reorder queue (`PtsReorderBuffer<T>`) backed by a `BTreeMap<u64, T>` that buffers out-of-order decoded frames (such as B-frames), emits strictly ascending PTS frames once buffer depth exceeds `max_depth`, and drops stale or duplicate PTS values.
- **Starter / Tests / Reference:** [`templates/tier5/p095_hardware_accelerated_video.rs`](../templates/tier5/p095_hardware_accelerated_video.rs) · [`tests/tier5/p095_hardware_accelerated_video.rs`](../tests/tier5/p095_hardware_accelerated_video.rs) · [`solutions/tier5/p095_hardware_accelerated_video.rs`](../solutions/tier5/p095_hardware_accelerated_video.rs)

### Exercises

1. Add A/V sync matching pairing reordered video frames against an audio clock with drop/repeat decisions.
2. Track decoder-order vs. presentation-order latency statistics (min, max, average queue depth).
3. Support discontinuous PTS resets (e.g., stream seek) via an explicit `reset()` method.
4. Extend to hold frame metadata (I/P/B frame type) and handle keyframe-only fast-forward flushing.

### Progressive Hints

<details><summary>Hint 1</summary>

Reject incoming frames whenever `pts <= last_emitted` or `frames.contains_key(&pts)` to keep output strictly monotonic.

</details>
<details><summary>Hint 2</summary>

Use `BTreeMap::pop_first` to extract the minimum-PTS frame in `O(log n)` while updating `last_emitted`.

</details>
<details><summary>Hint 3</summary>

`flush()` drains all remaining frames at end-of-stream and advances `last_emitted` so post-flush stale frames remain rejected.

</details>

### References

- FFmpeg Documentation — Decoding/Presentation Timestamps (DTS/PTS)
- Vulkan Video Specification — Decode Picture Buffer (DPB) Reordering
- ITU-T H.264 / AVC Overview — B-Frame Reordering

**Try it:** `./catalogue/project_grader/pgrade init --project 95 && ./catalogue/project_grader/pgrade grade --project 95`

---

<a id="p096-formal-verification-smt-solver"></a>

## 96 — Formal Verification & SMT Solver Engine

**ID:** `p096_formal_verification_smt_solver` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Build a Conflict-Driven Clause Learning (CDCL) SAT solver extended with Equality/Uninterpreted Functions (EUF) and linear arithmetic theory solvers. SMT solvers are the mathematical engines powering formal verification, symbolic execution, and package resolvers.

- **Core Concepts:** Two-watched-literal propagation, VSIDS branching heuristics, congruence closure, and generating independently checkable UNSAT proofs.
- **Milestone:** solve real DIMACS competition benchmarks and verify bitvector invariants.
- **Architecture:** Pure-std DPLL SAT solver (`solve_dpll`) with iterative unit propagation, conflict detection, and recursive case-splitting over DIMACS-style signed integer clauses, paired with an independent `verify_model` checker.
- **Starter / Tests / Reference:** [`templates/tier5/p096_formal_verification_smt_solver.rs`](../templates/tier5/p096_formal_verification_smt_solver.rs) · [`tests/tier5/p096_formal_verification_smt_solver.rs`](../tests/tier5/p096_formal_verification_smt_solver.rs) · [`solutions/tier5/p096_formal_verification_smt_solver.rs`](../solutions/tier5/p096_formal_verification_smt_solver.rs)

### Exercises

1. Add pure-literal elimination before branching.
2. Upgrade unit propagation to use the two-watched-literals scheme.
3. Add Conflict-Driven Clause Learning (CDCL) with 1-UIP backjumping.
4. Write a DIMACS CNF parser to run standard benchmark files.

### Progressive Hints

<details><summary>Hint 1</summary>

Map signed literal `lit` to variable index `lit.unsigned_abs() as usize - 1` and expected truth value `lit > 0`.

</details>
<details><summary>Hint 2</summary>

Repeat unit propagation until no clause has exactly 1 unassigned literal and 0 true literals; return `false` immediately if any clause has 0 true and 0 unassigned literals.

</details>
<details><summary>Hint 3</summary>

Always verify returned models independently with `verify_model` to catch sign bugs.

</details>

### References

- Handbook of Satisfiability (Biere et al.), Ch. 4 (CDCL Solvers)
- The Art of Computer Programming, Vol. 4B — Satisfiability (Donald Knuth)
- MiniSat Design Paper (Eén & Sörensson, 2003)

**Try it:** `./catalogue/project_grader/pgrade init --project 96 && ./catalogue/project_grader/pgrade grade --project 96`

---

<a id="p097-autonomous-robotics-slam-motion"></a>

## 97 — Autonomous Robotics SLAM & Motion Planner

**ID:** `p097_autonomous_robotics_slam_motion` | **Primary Stack:** `nalgebra, optional #![no_std] control core` | **Time Budget:** `1500 ms`

Implement real-time Simultaneous Localization and Mapping (SLAM) fusing LiDAR/camera odometry and IMU data with nonlinear factor-graph optimization. SLAM solves the chicken-and-egg problem of building a 3D map while simultaneously tracking the robot's position inside it.

- **Core Concepts:** Sparse Cholesky/Gauss-Newton solvers, loop-closure detection, RRT*/MPC trajectory planning, and deterministic real-time loops.
- **Milestone:** map and navigate a simulated 3D indoor environment.
- **Architecture:** Implements planar rigid-body `SE(2)` pose algebra (`Pose2D`) with angle normalization, pose composition, inversion, relative transform (`between`), local-to-world point transformation, and pose-graph edge residual (`pose_error`).
- **Starter / Tests / Reference:** [`templates/tier5/p097_autonomous_robotics_slam_motion.rs`](../templates/tier5/p097_autonomous_robotics_slam_motion.rs) · [`tests/tier5/p097_autonomous_robotics_slam_motion.rs`](../tests/tier5/p097_autonomous_robotics_slam_motion.rs) · [`solutions/tier5/p097_autonomous_robotics_slam_motion.rs`](../solutions/tier5/p097_autonomous_robotics_slam_motion.rs)

### Exercises

1. Extend `Pose2D` with a `3×3` homogeneous matrix conversion and verify matrix multiplication agrees with `compose`.
2. Implement a 2D Gauss-Newton pose-graph optimizer minimizing `∑ pose_error^T Ω pose_error`.
3. Add a simple odometry noise simulator and loop-closure detector based on Euclidean distance.
4. Generalize to 3D `SE(3)` poses using unit quaternions.

### Progressive Hints

<details><summary>Hint 1</summary>

Use `rem_euclid(2.0 * PI)` to wrap arbitrary angles cleanly into `(-PI, PI]` even for large negative angles.

</details>
<details><summary>Hint 2</summary>

The inverse of `(x, y, θ)` is `(-(cos θ · x + sin θ · y), sin θ · x - cos θ · y, -θ)` so `p.compose(p.inverse())` equals identity.

</details>
<details><summary>Hint 3</summary>

The pose-graph residual between nodes `a`, `b` and measurement `z` is `z^-1 * (a^-1 * b)`, which equals `(0, 0, 0)` when the edge is exact.

</details>

### References

- A Tutorial on Graph-Based SLAM (Grisetti et al., 2010)
- State Estimation for Robotics (Timothy Barfoot), Ch. 7 (Matrix Lie Groups)
- GTSAM Documentation — Pose2 Factor Graphs

**Try it:** `./catalogue/project_grader/pgrade init --project 97 && ./catalogue/project_grader/pgrade grade --project 97`

---

<a id="p098-decentralized-p2p-mesh-kademlia"></a>

## 98 — Decentralized P2P Mesh & Kademlia DHT Network

**ID:** `p098_decentralized_p2p_mesh_kademlia` | **Primary Stack:** `tokio, ring` | **Time Budget:** `1500 ms`

Build a serverless peer-to-peer overlay with Kademlia distributed routing, UDP NAT hole-punching, gossipsub pub/sub, and layered onion routing. Kademlia uses XOR distance metrics to locate any peer or key in O(log N) hops without a central directory.

- **Core Concepts:** Sybil/eclipse attack resistance, encrypted multiplexed streams, peer-discovery bootstrapping, and churn resilience.
- **Milestone:** route encrypted messages reliably across a 50-node simulated NAT mesh.
- **Architecture:** Implements 256-bit Kademlia `NodeId` XOR distance, leading-zero k-bucket index mapping (`0..256`), and a bounded `RoutingTable` with `k`-peer buckets and XOR-distance `closest` lookup.
- **Starter / Tests / Reference:** [`templates/tier5/p098_decentralized_p2p_mesh_kademlia.rs`](../templates/tier5/p098_decentralized_p2p_mesh_kademlia.rs) · [`tests/tier5/p098_decentralized_p2p_mesh_kademlia.rs`](../tests/tier5/p098_decentralized_p2p_mesh_kademlia.rs) · [`solutions/tier5/p098_decentralized_p2p_mesh_kademlia.rs`](../solutions/tier5/p098_decentralized_p2p_mesh_kademlia.rs)

### Exercises

1. Add a ping-oldest eviction check so dead head peers can be replaced when a bucket is full.
2. Implement iterative `FIND_NODE` lookup simulating `α`-parallel hops across a 50-node in-memory mesh.
3. Add key-value `STORE` and `FIND_VALUE` RPCs with replication to the `k` closest peers.
4. Add bucket refresh timestamps to prevent stale routing entries under node churn.

### Progressive Hints

<details><summary>Hint 1</summary>

Count leading zero bits across the 32 XOR bytes; the first non-zero byte yields `leading_zeros`, mapping to bucket `255 - leading_zeros`.

</details>
<details><summary>Hint 2</summary>

Ignore the local node's own ID during `insert`; if a peer is already in its bucket, move it to the tail (most-recently seen).

</details>
<details><summary>Hint 3</summary>

In `closest`, sorting all known peers by the `[u8; 32]` big-endian XOR distance array compares exact 256-bit unsigned integers lexicographically.

</details>

### References

- Kademlia: A Peer-to-Peer Information System Based on the XOR Metric (Maymounkov & Mazières, 2002)
- libp2p Kademlia DHT Specification
- BitTorrent DHT Protocol (BEP 5)

**Try it:** `./catalogue/project_grader/pgrade init --project 98 && ./catalogue/project_grader/pgrade grade --project 98`

---

<a id="p099-distributed-build-remote-execution"></a>

## 99 — Distributed Build & Remote Execution System

**ID:** `p099_distributed_build_remote_execution` | **Primary Stack:** `tokio, rustix, tonic` | **Time Budget:** `1500 ms`

Build a Bazel/Buck2-style build orchestrator with content-addressed storage (CAS), Merkle-tree action digests, and Linux-sandboxed remote workers. Hashing every input file and compiler flag lets teams share cached build artifacts globally with guaranteed reproducibility.

- **Core Concepts:** Hermetic build sandboxing, distributed cache deduplication, speculative execution, and streaming build logs.
- **Milestone:** execute incremental polyglot builds with 100% cache hit reproducibility.
- **Architecture:** Models Bazel/Buck2 content-addressed input digests via a domain-separated Merkle tree (`hash_leaf` tagged `0x00`, `hash_node` tagged `0x01`) with odd-node duplication, inclusion proof generation, and verification.
- **Starter / Tests / Reference:** [`templates/tier5/p099_distributed_build_remote_execution.rs`](../templates/tier5/p099_distributed_build_remote_execution.rs) · [`tests/tier5/p099_distributed_build_remote_execution.rs`](../tests/tier5/p099_distributed_build_remote_execution.rs) · [`solutions/tier5/p099_distributed_build_remote_execution.rs`](../solutions/tier5/p099_distributed_build_remote_execution.rs)

### Exercises

1. Swap FNV-1a for a full pure-std SHA-256 digest (`[u8; 32]`).
2. Implement a directory-tree digest mapping sorted relative paths and file permissions to Merkle nodes.
3. Add an in-memory content-addressed storage (`CAS`) deduplicating identical file blobs across actions.
4. Build an action cache keyed by `(command_argv, env_vars, input_tree_root)` to skip redundant builds.

### Progressive Hints

<details><summary>Hint 1</summary>

Domain separation (`0x00` for leaves vs. `0x01` for internal nodes) prevents second-preimage attacks where an attacker feeds concatenated child digests as a fake leaf.

</details>
<details><summary>Hint 2</summary>

On odd tree levels, pair the final node with itself (`hash_node(last, last)`) both when computing the root and when recording its inclusion proof sibling.

</details>
<details><summary>Hint 3</summary>

Record `(sibling_digest, sibling_is_left)` at each level so `verify_proof` folds `hash_node` in the exact child order.

</details>

### References

- Remote Execution API (REAPI) Specification — Merkle Tree Directories
- RFC 6962 — Certificate Transparency (Domain-Separated Merkle Hash Trees)
- Buck2 Architecture Overview (Meta Engineering)

**Try it:** `./catalogue/project_grader/pgrade init --project 99 && ./catalogue/project_grader/pgrade grade --project 99`

---

<a id="p100-full-stack-capability-based"></a>

## 100 — Full-Stack Capability-Based Microkernel OS

**ID:** `p100_full_stack_capability_based` | **Primary Stack:** `#![no_std], QEMU` | **Time Budget:** `1500 ms`

Design a minimal seL4/Redox-inspired microkernel where memory, scheduling, and IPC live in kernel space while drivers, VFS, and TCP run in userspace. Moving drivers out of the kernel means a buggy network or disk driver simply restarts instead of crashing the entire OS.

- **Core Concepts:** Zero-copy IPC fast-paths, unforgeable capability tokens, isolated userspace NVMe/VirtIO drivers, and fault-restarting services.
- **Milestone:** crash and restart a userspace network driver without panicking the OS.
- **Architecture:** Models an unforgeable kernel capability table (`CapTable`) using generational tokens `(slot, generation)`, bitmask `Rights`, rights-attenuating `derive` delegation, and generation-bumping `revoke` invalidation.
- **Starter / Tests / Reference:** [`templates/tier5/p100_full_stack_capability_based.rs`](../templates/tier5/p100_full_stack_capability_based.rs) · [`tests/tier5/p100_full_stack_capability_based.rs`](../tests/tier5/p100_full_stack_capability_based.rs) · [`solutions/tier5/p100_full_stack_capability_based.rs`](../solutions/tier5/p100_full_stack_capability_based.rs)

### Exercises

1. Track parent-child derivation trees so revoking a root capability transitively revokes all descendants.
2. Add a synchronous IPC endpoint object type transferring attenuated capabilities between processes.
3. Build a minimal fault-restart supervisor that revokes a crashed driver's capabilities and respawns it cleanly.
4. Add an audit log recording every `allocate`, `derive`, `validate` failure, and `revoke` event.

### Progressive Hints

<details><summary>Hint 1</summary>

Store `(object_id, rights)` behind an `Option` alongside a monotonically increasing `generation` counter in each slot.

</details>
<details><summary>Hint 2</summary>

In `derive`, require `parent` to contain `Rights::GRANT` and ensure `parent_rights.contains(new_rights)` so delegated tokens can only attenuate, never escalate.

</details>
<details><summary>Hint 3</summary>

Increment `slot.generation` on `revoke` so even after slot reuse, stale or forged tokens fail validation with `CapError::InvalidToken`.

</details>

### References

- seL4 Reference Manual — Capabilities and CSpaces
- Capability Myths Demolished (Miller, Yee, and Shapiro, 2003)
- Redox OS Architecture — Schemes and Userspace Drivers

**Try it:** `./catalogue/project_grader/pgrade init --project 100 && ./catalogue/project_grader/pgrade grade --project 100`

---
