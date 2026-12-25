# Tier God — Frontier of Technology & Knowledge

Bleeding-edge research programs spanning formally verified kernels, FHE, post-quantum crypto, Sparse-MoE inference, 4D Gaussian splatting, QEC, zkVMs, HLS, and Proof-Carrying OSes.

> **Grader quick commands:** `./catalogue/project_grader/pgrade list --tier tier_god` · `./catalogue/project_grader/pgrade init --tier tier_god` · `./catalogue/project_grader/pgrade grade --tier tier_god`

Back to [Master Catalogue Hub](../README.md) · [Hints](../HINTS.md) · [Exercises](../EXERCISES.md) · [References](../REFERENCES.md) · [Progress Tracker](../PROGRESS_TRACKER.md)

## Index

| Code | Project | Core Concepts | Stack | Files |
|---|---|---|---|---|
| `101` | [Formally Verified Microkernel with Machine-Checked Proofs](#p101-formally-verified-microkernel-with) | Writing ghost specifications and refinement invariants in Verus, Creusot, or Kani alongside bare-metal MMU and scheduler code. | #![no_std], Verus / Kani, QEMU | [template](../templates/tier_god/p101_formally_verified_microkernel_with.rs) · [tests](../tests/tier_god/p101_formally_verified_microkernel_with.rs) · [solution](../solutions/tier_god/p101_formally_verified_microkernel_with.rs) |
| `102` | [Fully Homomorphic Encryption (FHE) Compute Engine (TFHE / CKKS)](#p102-fully-homomorphic-encryption-fhe) | Learning-With-Errors (LWE/RLWE) lattice arithmetic, fast NTT/FFT polynomial multiplication, programmable bootstrapping, and noise-budget management. | rayon, wide, optional wgpu compute | [template](../templates/tier_god/p102_fully_homomorphic_encryption_fhe.rs) · [tests](../tests/tier_god/p102_fully_homomorphic_encryption_fhe.rs) · [solution](../solutions/tier_god/p102_fully_homomorphic_encryption_fhe.rs) |
| `103` | [Post-Quantum Cryptographic Suite & Hybrid Protocol Stack](#p103-post-quantum-cryptographic-suite) | Strict side-channel resistance (zero secret-dependent branches or cache lookups), formal timing checks, and lattice polynomial packing. | subtle, zeroize, Kani, cargo-fuzz | [template](../templates/tier_god/p103_post_quantum_cryptographic_suite.rs) · [tests](../tests/tier_god/p103_post_quantum_cryptographic_suite.rs) · [solution](../solutions/tier_god/p103_post_quantum_cryptographic_suite.rs) |
| `104` | [Distributed Sparse-MoE & Speculative LLM Inference/Training Fabric](#p104-distributed-sparse-moe-speculative) | Overlapping all-to-all expert token routing with GEMM compute, paged KV-cache transfer over high-speed fabrics (RDMA/RoCE), and continuous batching. | tokio, ash / CUDA FFI, custom collective comms | [template](../templates/tier_god/p104_distributed_sparse_moe_speculative.rs) · [tests](../tests/tier_god/p104_distributed_sparse_moe_speculative.rs) · [solution](../solutions/tier_god/p104_distributed_sparse_moe_speculative.rs) |
| `105` | [Real-Time 4D Gaussian Splatting & Differentiable GPU Renderer](#p105-real-time-4d-gaussian-splatting) | GPU tile-based radix sorting, analytical backward-pass gradients in compute shaders, adaptive density control, and temporal motion fields. | wgpu or ash (Vulkan), bytemuck | [template](../templates/tier_god/p105_real_time_4d_gaussian_splatting.rs) · [tests](../tests/tier_god/p105_real_time_4d_gaussian_splatting.rs) · [solution](../solutions/tier_god/p105_real_time_4d_gaussian_splatting.rs) |
| `106` | [Fault-Tolerant Quantum Circuit Simulator & Surface-Code QEC Decoder](#p106-fault-tolerant-quantum-circuit) | High-throughput SVD/tensor contractions, sparse syndrome graph construction, and microsecond-latency MWPM or Union-Find decoding. | rayon, wide, wgpu | [template](../templates/tier_god/p106_fault_tolerant_quantum_circuit.rs) · [tests](../tests/tier_god/p106_fault_tolerant_quantum_circuit.rs) · [solution](../solutions/tier_god/p106_fault_tolerant_quantum_circuit.rs) |
| `107` | [Dependently Typed Proof Assistant & Verified Code Extractor](#p107-dependently-typed-proof-assistant) | Normalization by Evaluation (NbE), universe polymorphism, inductive families, unification/elaboration, and extracting verified programs to safe Rust. | std only | [template](../templates/tier_god/p107_dependently_typed_proof_assistant.rs) · [tests](../tests/tier_god/p107_dependently_typed_proof_assistant.rs) · [solution](../solutions/tier_god/p107_dependently_typed_proof_assistant.rs) |
| `108` | [RISC-V Zero-Knowledge Virtual Machine (zkVM)](#p108-risc-v-zero-knowledge-virtual) | Execution-trace arithmetization, memory-checking arguments, Lasso/LogUp lookup tables, and recursive proof aggregation across execution segments. | rayon, custom finite-field & polynomial math | [template](../templates/tier_god/p108_risc_v_zero_knowledge_virtual.rs) · [tests](../tests/tier_god/p108_risc_v_zero_knowledge_virtual.rs) · [solution](../solutions/tier_god/p108_risc_v_zero_knowledge_virtual.rs) |
| `109` | [Neuromorphic Spiking Neural Network (SNN) & Event-Camera Runtime](#p109-neuromorphic-spiking-neural) | Event-driven priority queues, sparse weight storage, zero-allocation real-time spike propagation, and #![no_std] edge-hardware execution. | rayon (desktop) + embassy / #![no_std] (edge) | [template](../templates/tier_god/p109_neuromorphic_spiking_neural.rs) · [tests](../tests/tier_god/p109_neuromorphic_spiking_neural.rs) · [solution](../solutions/tier_god/p109_neuromorphic_spiking_neural.rs) |
| `110` | [Whole-System Differentiable Multiphysics & Molecular Dynamics Engine](#p110-whole-system-differentiable) | Adjoint/checkpointed reverse-mode automatic differentiation through time, neighbor-list spatial hashing on GPU, and symplectic integrators. | wgpu / ash, wide | [template](../templates/tier_god/p110_whole_system_differentiable.rs) · [tests](../tests/tier_god/p110_whole_system_differentiable.rs) · [solution](../solutions/tier_god/p110_whole_system_differentiable.rs) |
| `111` | [Real-Time Brain-Computer Interface (BCI) Neural Decoder](#p111-real-time-brain-computer-interface) | Hard real-time lock-free DSP pipelines, bandpass/CAR filtering, template-matching spike sorting, and low-latency Kalman or recurrent state-space decoding. | rtrb, wide, nalgebra, optional #![no_std] DSP core | [template](../templates/tier_god/p111_real_time_brain_computer_interface.rs) · [tests](../tests/tier_god/p111_real_time_brain_computer_interface.rs) · [solution](../solutions/tier_god/p111_real_time_brain_computer_interface.rs) |
| `112` | [Autonomous Swarm Consensus & Spatial Mesh Operating System](#p112-autonomous-swarm-consensus-spatial) | Cooperative visual-inertial/UWB SLAM, distributed Model Predictive Control (DMPC), and intermittent Byzantine-resilient gossip over lossy wireless links. | nalgebra, tokio, ring | [template](../templates/tier_god/p112_autonomous_swarm_consensus_spatial.rs) · [tests](../tests/tier_god/p112_autonomous_swarm_consensus_spatial.rs) · [solution](../solutions/tier_god/p112_autonomous_swarm_consensus_spatial.rs) |
| `113` | [Rust-to-FPGA / ASIC High-Level Synthesis (HLS) Silicon Compiler](#p113-rust-to-fpga-asic-high-level) | Mapping Rust ownership and affine types to hardware wire/channel handshakes (AXI- Stream), loop pipelining, static timing estimation, and co-simulation. | Nightly rustc_driver, Verilator / Yosys | [template](../templates/tier_god/p113_rust_to_fpga_asic_high_level.rs) · [tests](../tests/tier_god/p113_rust_to_fpga_asic_high_level.rs) · [solution](../solutions/tier_god/p113_rust_to_fpga_asic_high_level.rs) |
| `114` | [DNA Data Storage Codec & Error-Correcting Synthesis Pipeline](#p114-dna-data-storage-codec-error) | Fountain/RaptorQ + Reed-Solomon/LDPC inner-outer coding, biochemical constraint enforcement (GC-balance, no long homopolymers), and consensus strand reconstruction. | std, rayon | [template](../templates/tier_god/p114_dna_data_storage_codec_error.rs) · [tests](../tests/tier_god/p114_dna_data_storage_codec_error.rs) · [solution](../solutions/tier_god/p114_dna_data_storage_codec_error.rs) |
| `115` | [Confidential Computing & Oblivious RAM (ORAM) Enclave Runtime](#p115-confidential-computing-oblivious) | Cryptographic attestation-chain verification, sealed key provisioning, Path ORAM / oblivious sorting to defeat memory-access side channels, and minimal TCB design. | rustix, tokio, ring | [template](../templates/tier_god/p115_confidential_computing_oblivious.rs) · [tests](../tests/tier_god/p115_confidential_computing_oblivious.rs) · [solution](../solutions/tier_god/p115_confidential_computing_oblivious.rs) |
| `116` | [Neuro-Symbolic Program Synthesizer & E-Graph Equality Prover](#p116-neuro-symbolic-program-synthesizer) | Term-rewriting e-graphs, cost-guided extraction, counterexample-guided inductive synthesis (CEGIS), and machine-checked equivalence proofs. | std, custom SMT or z3 | [template](../templates/tier_god/p116_neuro_symbolic_program_synthesizer.rs) · [tests](../tests/tier_god/p116_neuro_symbolic_program_synthesizer.rs) · [solution](../solutions/tier_god/p116_neuro_symbolic_program_synthesizer.rs) |
| `117` | [Photonic & Analog In-Memory Compute Graph Compiler](#p117-photonic-analog-in-memory-compute) | Unitary SVD decomposition, analog thermal/shot-noise modeling, DAC/ADC bit-precision allocation, and spatial-temporal crossbar mapping. | std, nalgebra, rayon | [template](../templates/tier_god/p117_photonic_analog_in_memory_compute.rs) · [tests](../tests/tier_god/p117_photonic_analog_in_memory_compute.rs) · [solution](../solutions/tier_god/p117_photonic_analog_in_memory_compute.rs) |
| `118` | [Interplanetary Delay-Tolerant Networking (DTN) Stack](#p118-interplanetary-delay-tolerant) | Store-and-forward custody transfer, CBOR wire framing, time-varying orbital topology routing, and #![no_std] flight-software compatibility. | #![no_std] Sans-I/O core + tokio terrestrial shell | [template](../templates/tier_god/p118_interplanetary_delay_tolerant.rs) · [tests](../tests/tier_god/p118_interplanetary_delay_tolerant.rs) · [solution](../solutions/tier_god/p118_interplanetary_delay_tolerant.rs) |
| `119` | [Real-Time Nanopore Basecaller & Pan-Genome Graph Aligner](#p119-real-time-nanopore-basecaller-pan) | Streaming SIMD/GPU neural basecalling, compressed r-index / BWT graph indexing, bit- parallel Myers/wavefront alignment, and memory-mapped terabyte-scale indices. | wide, wgpu, memmap2, rayon | [template](../templates/tier_god/p119_real_time_nanopore_basecaller_pan.rs) · [tests](../tests/tier_god/p119_real_time_nanopore_basecaller_pan.rs) · [solution](../solutions/tier_god/p119_real_time_nanopore_basecaller_pan.rs) |
| `120` | [Self-Verifying Proof-Carrying Autonomous Operating System](#p120-self-verifying-proof-carrying) | Proof-Carrying Code (PCC) verification in a tiny trusted kernel, live state-migration across hot-swapped modules, and formal resource/termination bounds. | #![no_std], Cranelift/custom JIT, SMT/type-proof checker | [template](../templates/tier_god/p120_self_verifying_proof_carrying.rs) · [tests](../tests/tier_god/p120_self_verifying_proof_carrying.rs) · [solution](../solutions/tier_god/p120_self_verifying_proof_carrying.rs) |

<a id="p101-formally-verified-microkernel-with"></a>

## 101 — Formally Verified Microkernel with Machine-Checked Proofs

**ID:** `p101_formally_verified_microkernel_with` | **Primary Stack:** `#![no_std], Verus / Kani, QEMU` | **Time Budget:** `1500 ms`

Build a minimal capability-based #![no_std] kernel paired with machine-checked formal specifications proving memory isolation, capability non-leakage, and panic-freedom. Rather than relying on tests, an SMT solver mathematically proves the kernel can never violate isolation for any possible input.

- **Core Concepts:** Writing ghost specifications and refinement invariants in Verus, Creusot, or Kani alongside bare-metal MMU and scheduler code.
- **Milestone:** machine-verify the page-table mapper and IPC fast-path with zero unproven unsafe assumptions.
- **Architecture:** Models a capability-based microkernel as a flat table of `Capability` entries binding an execution `domain`, a half-open physical `Region [start, end)`, and `Rights { read, write, grant }`. `derive_cap` enforces monotonic attenuation (parent must hold `grant`, child region must lie within parent, child rights must be a subset), while `verify_isolation` checks global invariants: valid non-empty regions, in-bounds domain IDs, and zero cross-domain overlaps involving any write permission.
- **Starter / Tests / Reference:** [`templates/tier_god/p101_formally_verified_microkernel_with.rs`](../templates/tier_god/p101_formally_verified_microkernel_with.rs) · [`tests/tier_god/p101_formally_verified_microkernel_with.rs`](../tests/tier_god/p101_formally_verified_microkernel_with.rs) · [`solutions/tier_god/p101_formally_verified_microkernel_with.rs`](../solutions/tier_god/p101_formally_verified_microkernel_with.rs)

### Exercises

1. Add capability revocation that removes a parent capability and cascades to all transitively derived children.
2. Track page-alignment invariants (4 KiB boundaries) and reject unaligned `Region` allocations.
3. Model an IPC endpoint capability and prove a message can only be sent when both endpoints have valid non-overlapping buffers.
4. Mirror `Region::overlaps` and `derive_cap` with Kani proof harnesses using `kani::any()` symbolic inputs.

### Progressive Hints

<details><summary>Hint 1</summary>

Represent `Rights::is_subset_of` as boolean implications `(!child || parent)` for each permission bit.

</details>
<details><summary>Hint 2</summary>

Half-open intervals `[s1, e1)` and `[s2, e2)` overlap iff both are valid and `s1 < e2 && s2 < e1`; adjacent regions sharing only a boundary byte do not overlap.

</details>
<details><summary>Hint 3</summary>

In `derive_cap`, validate parent existence and `grant` right before checking domain bounds, region validity, containment, and rights subset.

</details>

### References

- seL4: Formal Verification of an OS Kernel (Klein et al., SOSP 2009)
- Verus: Verifying Rust Programs using Linear Ghost Types (Lattuada et al., OOPSLA 2023)
- Kani Rust Verifier Documentation — model-checking.github.io/kani

**Try it:** `./catalogue/project_grader/pgrade init --project 101 && ./catalogue/project_grader/pgrade grade --project 101`

---

<a id="p102-fully-homomorphic-encryption-fhe"></a>

## 102 — Fully Homomorphic Encryption (FHE) Compute Engine (TFHE / CKKS)

**ID:** `p102_fully_homomorphic_encryption_fhe` | **Primary Stack:** `rayon, wide, optional wgpu compute` | **Time Budget:** `1500 ms`

Evaluate arbitrary boolean circuits or approximate floating-point neural layers directly over encrypted ciphertexts without ever decrypting them. FHE enables untrusted cloud servers to process private medical or financial data while remaining mathematically blind to its contents.

- **Core Concepts:** Learning-With-Errors (LWE/RLWE) lattice arithmetic, fast NTT/FFT polynomial multiplication, programmable bootstrapping, and noise-budget management.
- **Milestone:** run an encrypted inference pass of a quantized classifier and verify decrypted output matches plaintext.
- **Architecture:** Implements a symmetric Learning-With-Errors (LWE) scheme over `Z_q` with plaintext modulus `t` and scaling factor `delta = floor(q / t)`. Each ciphertext `(a, b)` satisfies `b = <a, s> + delta * m + e (mod q)`. Because the phase `<a, s>` is linear, `add`, `sub`, and `scale_plain` act component-wise modulo `q` while adding or scaling the embedded noise term `e`.
- **Starter / Tests / Reference:** [`templates/tier_god/p102_fully_homomorphic_encryption_fhe.rs`](../templates/tier_god/p102_fully_homomorphic_encryption_fhe.rs) · [`tests/tier_god/p102_fully_homomorphic_encryption_fhe.rs`](../tests/tier_god/p102_fully_homomorphic_encryption_fhe.rs) · [`solutions/tier_god/p102_fully_homomorphic_encryption_fhe.rs`](../solutions/tier_god/p102_fully_homomorphic_encryption_fhe.rs)

### Exercises

1. Compute the exact failure threshold where `|e| >= delta / 2` and add a test demonstrating decryption wrap-around.
2. Implement a public-key encryption routine that sums a random subset of zero-encryptions.
3. Add gadget decomposition and key-switching to support relinearization after ciphertext multiplication.
4. Implement a deterministic encrypted dot-product layer over quantized weights and compare against plaintext inference.

### Progressive Hints

<details><summary>Hint 1</summary>

Use `i128` / `u128` intermediates with `rem_euclid` so subtractions and scalar multiplications never overflow or produce negative residues.

</details>
<details><summary>Hint 2</summary>

Decryption rounds `(phase * t + q / 2) / q` modulo `t` to snap the noisy phase back to the nearest plaintext slot.

</details>
<details><summary>Hint 3</summary>

For `noise_estimate`, shift raw residue into the centered interval `(-q/2, q/2]` by subtracting `q` whenever `raw > q / 2`.

</details>

### References

- TFHE: Fast Fully Homomorphic Encryption over the Torus (Chillotti et al., J. Cryptology 2020)
- On Lattices, Learning with Errors, Random Linear Codes, and Cryptography (Regev, STOC 2005)
- A Decade (or So) of Fully Homomorphic Encryption (Brakerski / Halevi survey)

**Try it:** `./catalogue/project_grader/pgrade init --project 102 && ./catalogue/project_grader/pgrade grade --project 102`

---

<a id="p103-post-quantum-cryptographic-suite"></a>

## 103 — Post-Quantum Cryptographic Suite & Hybrid Protocol Stack

**ID:** `p103_post_quantum_cryptographic_suite` | **Primary Stack:** `subtle, zeroize, Kani, cargo-fuzz` | **Time Budget:** `1500 ms`

Implement NIST-standardized post-quantum algorithms (ML-KEM, ML-DSA, SLH-DSA) in constant- time #![no_std] Rust and integrate them into a hybrid classical/PQ handshake. Lattice- and hash- based cryptography resists Shor's algorithm on future fault-tolerant quantum computers.

- **Core Concepts:** Strict side-channel resistance (zero secret-dependent branches or cache lookups), formal timing checks, and lattice polynomial packing.
- **Milestone:** pass official NIST Known Answer Tests (KATs) and prove constant-time execution.
- **Architecture:** Implements the FIPS 203 ML-KEM Number-Theoretic Transform over the negacyclic polynomial ring `Z_3329[X]/(X^256 + 1)`. Using primitive 256th root `zeta = 17` and bit-reversed twiddle factors, Cooley-Tukey `ntt` splits polynomials into 128 quadratic residues modulo `X^2 - gamma_i`. `base_mul_ntt` multiplies each pair in `O(1)`, and Gentleman-Sande `inv_ntt` scales by `128^-1 mod 3329 = 3303` to recover the exact schoolbook product.
- **Starter / Tests / Reference:** [`templates/tier_god/p103_post_quantum_cryptographic_suite.rs`](../templates/tier_god/p103_post_quantum_cryptographic_suite.rs) · [`tests/tier_god/p103_post_quantum_cryptographic_suite.rs`](../tests/tier_god/p103_post_quantum_cryptographic_suite.rs) · [`solutions/tier_god/p103_post_quantum_cryptographic_suite.rs`](../solutions/tier_god/p103_post_quantum_cryptographic_suite.rs)

### Exercises

1. Replace `rem_euclid` in the butterfly hot loop with branchless Barrett or Montgomery reduction.
2. Implement ML-KEM `ByteEncode_d` / `ByteDecode_d` bit-packing for `d = 12` polynomial coefficients.
3. Add centered binomial distribution (CBD) sampling driven by a deterministic byte stream.
4. Combine your NTT multiplication with a toy Module-LWE key encapsulation round-trip and check shared secrets match.

### Progressive Hints

<details><summary>Hint 1</summary>

Verify `bitrev7` reverses the 7 least-significant bits so `zetas[k] = 17^bitrev7(k) mod 3329` aligns with each butterfly layer.

</details>
<details><summary>Hint 2</summary>

In `base_mul_ntt`, consecutive pairs use `+gamma` and `-gamma` from `zetas[64 + i]` because `(X^2 - gamma)` splits pairs of `(X^4 - gamma^2)`.

</details>
<details><summary>Hint 3</summary>

Write `ct_eq` with bitwise XOR-OR accumulation over the full slice so execution never branches on secret byte mismatches.

</details>

### References

- NIST FIPS 203: Module-Lattice-Based Key-Encapsulation Mechanism (ML-KEM) Standard
- CRYSTALS-Kyber Algorithm Specifications and Supporting Documentation (Avanzi et al.)
- Rust Cryptography Guidelines & Constant-Time Coding with `subtle`

**Try it:** `./catalogue/project_grader/pgrade init --project 103 && ./catalogue/project_grader/pgrade grade --project 103`

---

<a id="p104-distributed-sparse-moe-speculative"></a>

## 104 — Distributed Sparse-MoE & Speculative LLM Inference/Training Fabric

**ID:** `p104_distributed_sparse_moe_speculative` | **Primary Stack:** `tokio, ash / CUDA FFI, custom collective comms` | **Time Budget:** `1500 ms`

Orchestrate multi-node, multi-GPU inference and fine-tuning for Mixture-of-Experts transformers using disaggregated prefill/decode pools, FP4/FP8 quantization, and speculative draft verification. Sparse MoE activates only a fraction of parameters per token, trading compute for intense all-to-all network routing.

- **Core Concepts:** Overlapping all-to-all expert token routing with GEMM compute, paged KV-cache transfer over high-speed fabrics (RDMA/RoCE), and continuous batching.
- **Milestone:** demonstrate near- linear throughput scaling across a multi-GPU cluster.
- **Architecture:** Separates token routing from batch accounting and speculative decoding. `softmax` shifts logits by their maximum for numerical stability; `route_token` sorts expert indices deterministically, selects the top-`k`, and renormalizes their probabilities to sum to 1. `batch_route` computes expert load counts and the Switch load-balancing loss `N * sum(f_i * P_i)`. `verify_speculative` accepts the longest matching draft prefix plus one bonus/corrective token from the target model.
- **Starter / Tests / Reference:** [`templates/tier_god/p104_distributed_sparse_moe_speculative.rs`](../templates/tier_god/p104_distributed_sparse_moe_speculative.rs) · [`tests/tier_god/p104_distributed_sparse_moe_speculative.rs`](../tests/tier_god/p104_distributed_sparse_moe_speculative.rs) · [`solutions/tier_god/p104_distributed_sparse_moe_speculative.rs`](../solutions/tier_god/p104_distributed_sparse_moe_speculative.rs)

### Exercises

1. Add a per-expert capacity factor that drops or overflows tokens once an expert exceeds `ceil(cap_factor * T * k / N)`.
2. Implement simulated all-to-all dispatch latency modeling uneven vs balanced routing.
3. Extend speculative verification to probabilistic rejection sampling using draft and target probability vectors.
4. Add a router z-loss term penalizing excessively large logit magnitudes before softmax.

### Progressive Hints

<details><summary>Hint 1</summary>

Use `logits[b].total_cmp(&logits[a]).then_with(|| a.cmp(&b))` to sort floats deterministically without panicking on ties.

</details>
<details><summary>Hint 2</summary>

In `batch_route`, `f_i` is the fraction of routed assignments landing on expert `i`, while `P_i` is the mean full-softmax probability assigned to expert `i`.

</details>
<details><summary>Hint 3</summary>

For `verify_speculative`, stop at the first index where `draft_tokens[i] != target_tokens[i]` and append `target_tokens[i]` if still within bounds.

</details>

### References

- Switch Transformers: Scaling to Trillion Parameter Models (Fedus et al., JMLR 2022)
- Fast Inference from Transformers via Speculative Decoding (Leviathan et al., ICML 2023)
- Mixtral of Experts (Jiang et al., 2024)

**Try it:** `./catalogue/project_grader/pgrade init --project 104 && ./catalogue/project_grader/pgrade grade --project 104`

---

<a id="p105-real-time-4d-gaussian-splatting"></a>

## 105 — Real-Time 4D Gaussian Splatting & Differentiable GPU Renderer

**ID:** `p105_real_time_4d_gaussian_splatting` | **Primary Stack:** `wgpu or ash (Vulkan), bytemuck` | **Time Budget:** `1500 ms`

Implement a GPU-native differentiable rasterizer capable of reconstructing and rendering dynamic 3D/4D scenes from multi-view video streams in real time. Instead of triangle meshes, scenes are represented as millions of translucent, moving 3D ellipsoids optimized via gradient descent.

- **Core Concepts:** GPU tile-based radix sorting, analytical backward-pass gradients in compute shaders, adaptive density control, and temporal motion fields.
- **Milestone:** train and render a dynamic 4D scene at 60+ FPS with live novel-view synthesis.
- **Architecture:** Models a tile-based isotropic 2D Gaussian splat rasterizer with front-to-back Porter-Duff alpha compositing. `eval_alpha` scales the isotropic Gaussian falloff by opacity and clamps to `[0.0, 0.99]`. `composite_pixel` sorts splats by depth, accumulates weighted RGB `T * alpha * c`, updates transmittance `T *= (1 - alpha)`, and finishes with `T * bg`. `color_grad` caches the exact same front-to-back blending weights to produce analytical `dL/dcolor_i` in input slice order.
- **Starter / Tests / Reference:** [`templates/tier_god/p105_real_time_4d_gaussian_splatting.rs`](../templates/tier_god/p105_real_time_4d_gaussian_splatting.rs) · [`tests/tier_god/p105_real_time_4d_gaussian_splatting.rs`](../tests/tier_god/p105_real_time_4d_gaussian_splatting.rs) · [`solutions/tier_god/p105_real_time_4d_gaussian_splatting.rs`](../solutions/tier_god/p105_real_time_4d_gaussian_splatting.rs)

### Exercises

1. Extend `Splat2D` to anisotropic 2x2 covariance matrices `(cxx, cxy, cyy)` via inverse Mahalanobis distance.
2. Add analytical gradients with respect to splat position `(x, y)` and `opacity` using the reverse-mode transmittance recurrence.
3. Add a simple gradient-descent fitting loop that optimizes splat colors to reconstruct a target 8x8 RGB tile.
4. Bucket splats into 4x4 screen tiles by `3 * sigma` bounding box before rasterizing.

### Progressive Hints

<details><summary>Hint 1</summary>

Sort a vector of original indices rather than mutating the input slice so `color_grad` maps gradients back to each splat's original position.

</details>
<details><summary>Hint 2</summary>

Early-exit optimization is valid when `T` falls below a small threshold (e.g., `1e-4`), though keep exact accumulation for matching finite-difference tests.

</details>
<details><summary>Hint 3</summary>

Pixel center sampling in `render_tile` evaluates coordinates `(x + 0.5, y + 0.5)` in row-major order.

</details>

### References

- 3D Gaussian Splatting for Real-Time Radiance Field Rendering (Kerbl et al., SIGGRAPH 2023)
- 4D Gaussian Splatting for Real-Time Dynamic Scene Rendering (Wu et al., CVPR 2024)
- Porter & Duff, Compositing Digital Images (SIGGRAPH 1984)

**Try it:** `./catalogue/project_grader/pgrade init --project 105 && ./catalogue/project_grader/pgrade grade --project 105`

---

<a id="p106-fault-tolerant-quantum-circuit"></a>

## 106 — Fault-Tolerant Quantum Circuit Simulator & Surface-Code QEC Decoder

**ID:** `p106_fault_tolerant_quantum_circuit` | **Primary Stack:** `rayon, wide, wgpu` | **Time Budget:** `1500 ms`

Combine a tensor-network / Matrix Product State (MPS) quantum circuit simulator with a real-time Quantum Error Correction (QEC) decoder for rotated surface codes. Because physical qubits decohere in microseconds, QEC decoders must identify and correct errors faster than hardware cycle times.

- **Core Concepts:** High-throughput SVD/tensor contractions, sparse syndrome graph construction, and microsecond-latency MWPM or Union-Find decoding.
- **Milestone:** decode distance-11+ surface-code syndrome rounds faster than superconducting hardware cycle budgets.
- **Architecture:** Implements a 2D planar surface-code Union-Find decoder (Delfosse & Nickerson). A disjoint-set structure tracks cluster size, syndrome defect parity (mod 2), and frontier vertices. In each growth round, odd-parity clusters expand along lattice neighbors and merge into spanning trees until every cluster attains even parity. Finally, a bottom-up BFS peeling pass over each cluster's spanning tree flips tree edges wherever a child retains odd parity, cancelling all defects.
- **Starter / Tests / Reference:** [`templates/tier_god/p106_fault_tolerant_quantum_circuit.rs`](../templates/tier_god/p106_fault_tolerant_quantum_circuit.rs) · [`tests/tier_god/p106_fault_tolerant_quantum_circuit.rs`](../tests/tier_god/p106_fault_tolerant_quantum_circuit.rs) · [`solutions/tier_god/p106_fault_tolerant_quantum_circuit.rs`](../solutions/tier_god/p106_fault_tolerant_quantum_circuit.rs)

### Exercises

1. Add virtual boundary nodes along two opposite edges of the lattice to support odd-numbered syndrome configurations.
2. Compare decoded error weight against exact BFS shortest-path matching for random pairs of defects.
3. Introduce simulated erasure flags that pre-merge erased edges before cluster growth begins.
4. Benchmark decode latency across distance-11 and distance-15 grids with 1% independent depolarizing noise.

### Progressive Hints

<details><summary>Hint 1</summary>

Maintain a `tree_adj` adjacency list whenever a new vertex is activated or two disjoint clusters merge so peeling never encounters cycles.

</details>
<details><summary>Hint 2</summary>

Track cluster parity as `u8` XORed (`^= 1`) during unions; growth terminates as soon as zero active roots have parity `1`.

</details>
<details><summary>Hint 3</summary>

In the peeling pass, process BFS vertices in reverse discovery order so each node's defect parity is pushed up to its parent via one flipped edge.

</details>

### References

- Almost-linear time decoding algorithm for topological codes (Delfosse & Nickerson, Quantum 2021)
- Surface codes: Towards practical large-scale quantum computation (Fowler et al., PRA 2012)
- PyMatching / Sparse Blossom (Higgott & Gidney, 2023)

**Try it:** `./catalogue/project_grader/pgrade init --project 106 && ./catalogue/project_grader/pgrade grade --project 106`

---

<a id="p107-dependently-typed-proof-assistant"></a>

## 107 — Dependently Typed Proof Assistant & Verified Code Extractor

**ID:** `p107_dependently_typed_proof_assistant` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Build a self-contained proof assistant based on Martin-Löf Type Theory or the Calculus of Inductive Constructions with a minimal trusted type-checking kernel. In dependent type theory, types can depend on runtime values—allowing mathematical theorems to be expressed as types and verified by type-checking.

- **Core Concepts:** Normalization by Evaluation (NbE), universe polymorphism, inductive families, unification/elaboration, and extracting verified programs to safe Rust.
- **Milestone:** formalize and mechanically prove a non-trivial algorithm and extract runnable Rust.
- **Architecture:** Provides a compact, trusted typed lambda calculus kernel with `Nat`, `Bool`, and function arrows (`Arrow`). `typecheck` recursively checks expressions against a lexical environment slice, enforcing exact type equality on `Add`, `IsZero`, `If` branches, and `App` arguments. `normalize` executes call-by-value beta reduction using structural substitution while shadowing bound variable names.
- **Starter / Tests / Reference:** [`templates/tier_god/p107_dependently_typed_proof_assistant.rs`](../templates/tier_god/p107_dependently_typed_proof_assistant.rs) · [`tests/tier_god/p107_dependently_typed_proof_assistant.rs`](../tests/tier_god/p107_dependently_typed_proof_assistant.rs) · [`solutions/tier_god/p107_dependently_typed_proof_assistant.rs`](../solutions/tier_god/p107_dependently_typed_proof_assistant.rs)

### Exercises

1. Upgrade substitution to full capture-avoiding substitution using fresh variable renaming (or switch to de Bruijn indices).
2. Add product types (`Pair`, `Fst`, `Snd`) and unit type (`Unit`) with matching typing and reduction rules.
3. Add dependent function types (`Pi`) and Normalization by Evaluation (NbE) for value-level type equality.
4. Emit safe Rust source strings from well-typed closed expressions.

### Progressive Hints

<details><summary>Hint 1</summary>

Search `env` in reverse (`env.iter().rev()`) so inner lambda bindings shadow outer variables of the same name.

</details>
<details><summary>Hint 2</summary>

Stop `subst` from descending under a `Lam` whose `param` equals the substituted variable name.

</details>
<details><summary>Hint 3</summary>

In call-by-value `step`, reduce the function to a value, then the argument to a value, before beta-reducing `App(Lam, arg)`.

</details>

### References

- Types and Programming Languages (Benjamin C. Pierce, MIT Press)
- Checking Dependent Types with Normalization by Evaluation (Christiansen, 2019)
- Implementing Dependent Types (Andrej Bauer, PLZoo)

**Try it:** `./catalogue/project_grader/pgrade init --project 107 && ./catalogue/project_grader/pgrade grade --project 107`

---

<a id="p108-risc-v-zero-knowledge-virtual"></a>

## 108 — RISC-V Zero-Knowledge Virtual Machine (zkVM)

**ID:** `p108_risc_v_zero_knowledge_virtual` | **Primary Stack:** `rayon, custom finite-field & polynomial math` | **Time Budget:** `1500 ms`

Execute arbitrary compiled Rust programs (riscv32im targets) and generate succinct cryptographic proofs of correct execution using STARKs, lookup arguments, and folding schemes. A zkVM lets anyone write normal Rust code and produce a tiny cryptographic receipt proving it ran honestly.

- **Core Concepts:** Execution-trace arithmetization, memory-checking arguments, Lasso/LogUp lookup tables, and recursive proof aggregation across execution segments.
- **Milestone:** compile a real Rust crate to RISC-V, execute it in your zkVM, and verify its proof in milliseconds.
- **Architecture:** Models a zkVM front-end over a minimal 8-register RISC-V-inspired ISA with hardwired zero register `x0`. `execute` records a `TraceRow` per cycle containing `(step, pc, regs, next_pc)`. `verify_trace` acts as the Algebraic Intermediate Representation (AIR) checker: it enforces sequential steps, `x0 == 0` on every row, exact instruction semantics via `step_state`, valid `pc` and `regs` continuity between adjacent rows, and `Halt` termination.
- **Starter / Tests / Reference:** [`templates/tier_god/p108_risc_v_zero_knowledge_virtual.rs`](../templates/tier_god/p108_risc_v_zero_knowledge_virtual.rs) · [`tests/tier_god/p108_risc_v_zero_knowledge_virtual.rs`](../tests/tier_god/p108_risc_v_zero_knowledge_virtual.rs) · [`solutions/tier_god/p108_risc_v_zero_knowledge_virtual.rs`](../solutions/tier_god/p108_risc_v_zero_knowledge_virtual.rs)

### Exercises

1. Add a small word-addressed memory array and a sorted memory-checking permutation argument over `(addr, clk, value)` tuples.
2. Commit each trace column to a polynomial or hash-based Merkle tree and check Fiat-Shamir random-point evaluations.
3. Add `Slt` (set less than) and `Jal` instructions and verify their range-check lookup constraints.
4. Measure constraint verification time for a 10,000-step Fibonacci trace.

### Progressive Hints

<details><summary>Hint 1</summary>

Force `regs[0] = 0` both before execution and after every instruction write so `Addi { rd: 0, .. }` cannot mutate `x0`.

</details>
<details><summary>Hint 2</summary>

Use `wrapping_add`, `wrapping_sub`, and `wrapping_mul` to match deterministic modular arithmetic across all 64-bit values.

</details>
<details><summary>Hint 3</summary>

Check both intra-row (`row.next_pc == expected_next_pc`) and inter-row (`next_row.pc == expected_next_pc`, `next_row.regs == expected_regs`) constraints.

</details>

### References

- RISC Zero zkVM Architecture & Whitepaper — dev.risczero.com
- SP1: Fast, Open-Source zkVM (Succinct Labs) — docs.succinct.xyz
- STARKs Whitepaper (Ben-Sasson, Bentov, Horesh, Riabzev, 2018)

**Try it:** `./catalogue/project_grader/pgrade init --project 108 && ./catalogue/project_grader/pgrade grade --project 108`

---

<a id="p109-neuromorphic-spiking-neural"></a>

## 109 — Neuromorphic Spiking Neural Network (SNN) & Event-Camera Runtime

**ID:** `p109_neuromorphic_spiking_neural` | **Primary Stack:** `rayon (desktop) + embassy / #![no_std] (edge)` | **Time Budget:** `1500 ms`

Process asynchronous microsecond-resolution event streams (DVS cameras) through sparse Spiking Neural Networks with local synaptic plasticity (STDP). Unlike frame-based cameras and dense neural nets, event-driven SNNs compute only when pixels change, slashing power consumption by orders of magnitude.

- **Core Concepts:** Event-driven priority queues, sparse weight storage, zero-allocation real-time spike propagation, and #![no_std] edge-hardware execution.
- **Milestone:** perform real-time high-speed object tracking on DVS event streams at sub-millisecond latency.
- **Architecture:** Implements the core computational primitives of an event-driven Spiking Neural Network: Euler integration of the Leaky Integrate-and-Fire (LIF) membrane equation (`dv = (-(v - v_rest) + R * I) / tau_m`), asymmetric exponential pair-based STDP plasticity (`dt = t_post - t_pre`), and sparse event fanout summing synaptic weights only for active pre-synaptic spikes.
- **Starter / Tests / Reference:** [`templates/tier_god/p109_neuromorphic_spiking_neural.rs`](../templates/tier_god/p109_neuromorphic_spiking_neural.rs) · [`tests/tier_god/p109_neuromorphic_spiking_neural.rs`](../tests/tier_god/p109_neuromorphic_spiking_neural.rs) · [`solutions/tier_god/p109_neuromorphic_spiking_neural.rs`](../solutions/tier_god/p109_neuromorphic_spiking_neural.rs)

### Exercises

1. Add a refractory counter to `LifNeuron` that suppresses integration for `t_ref` ms after each spike.
2. Replace dense `Vec<Vec<f32>>` weights with a compressed sparse row (CSR) synaptic layout for zero-skipping fanout.
3. Simulate a stream of timestamped `(x, y, polarity, t_us)` DVS camera events driving a 2D motion detector.
4. Track eligibility traces per synapse so STDP updates run in O(1) per spike instead of pairing all past spikes.

### Progressive Hints

<details><summary>Hint 1</summary>

Reset `self.v` to `self.params.v_reset` (not `v_rest`) immediately on spike threshold crossing to model after-hyperpolarization.

</details>
<details><summary>Hint 2</summary>

In `stdp_delta`, positive `dt_ms` (pre before post) produces LTP `+a_plus * exp(-dt / tau_plus)`, while negative `dt_ms` produces LTD `-a_minus * exp(dt / tau_minus)`.

</details>
<details><summary>Hint 3</summary>

Guard against empty weight matrices and out-of-bounds pre-synaptic indices in `propagate_spikes`.

</details>

### References

- Neuronal Dynamics: From Single Neurons to Networks and Models of Cognition (Gerstner et al.)
- Loihi: A Neuromorphic Manycore Processor with On-Chip Learning (Davies et al., IEEE Micro 2018)
- Event-based Vision: A Survey (Gallego et al., IEEE TPAMI 2022)

**Try it:** `./catalogue/project_grader/pgrade init --project 109 && ./catalogue/project_grader/pgrade grade --project 109`

---

<a id="p110-whole-system-differentiable"></a>

## 110 — Whole-System Differentiable Multiphysics & Molecular Dynamics Engine

**ID:** `p110_whole_system_differentiable` | **Primary Stack:** `wgpu / ash, wide` | **Time Budget:** `1500 ms`

Build a GPU-accelerated continuum/particle physics or molecular dynamics engine where every simulation step is end-to-end differentiable. Differentiable physics lets gradient descent automatically optimize robot shapes, control policies, or molecular force fields directly through physical laws.

- **Core Concepts:** Adjoint/checkpointed reverse-mode automatic differentiation through time, neighbor-list spatial hashing on GPU, and symplectic integrators.
- **Milestone:** optimize a soft-robot actuator geometry or force-field parameter set via gradients flowing through 500+ simulation steps.
- **Architecture:** Simulates a 1D harmonic spring-mass system via semi-implicit (symplectic) Euler integration, which preserves bounded phase-space energy over long horizons. `spring_loss_and_grad_k` records the forward state trajectory `(x_t, v_t)` and walks backward in reverse time propagating adjoint sensitivities `(adj_x, adj_v)` through both update equations to accumulate the exact analytical gradient `dL / dk`.
- **Starter / Tests / Reference:** [`templates/tier_god/p110_whole_system_differentiable.rs`](../templates/tier_god/p110_whole_system_differentiable.rs) · [`tests/tier_god/p110_whole_system_differentiable.rs`](../tests/tier_god/p110_whole_system_differentiable.rs) · [`solutions/tier_god/p110_whole_system_differentiable.rs`](../solutions/tier_god/p110_whole_system_differentiable.rs)

### Exercises

1. Add viscous damping `-c * v` and compute joint gradients `(dL/dk, dL/dc)` simultaneously.
2. Generalize to a coupled chain of N masses connected by Hooke springs with distinct stiffnesses.
3. Implement checkpointing that stores only every `sqrt(T)`-th state and recomputes intermediate segments during the backward pass.
4. Optimize an initial launch velocity `v0` so a damped projectile lands exactly on a target coordinate.

### Progressive Hints

<details><summary>Hint 1</summary>

In symplectic Euler, `x_{t+1}` uses the *newly updated* `v_{t+1}`, so in reverse mode `adj_v += adj_x * dt` must run before `adj_k` and `adj_x` updates.

</details>
<details><summary>Hint 2</summary>

Initialize the terminal adjoint to `adj_x = x_T - target_x` and `adj_v = 0.0` matching `L = 0.5 * (x_T - target_x)^2`.

</details>
<details><summary>Hint 3</summary>

Always validate analytical adjoint gradients against central finite differences `(L(k+eps) - L(k-eps)) / (2*eps)`.

</details>

### References

- DiffTaichi: Differentiable Programming for Physical Simulation (Hu et al., ICLR 2020)
- Hairer, Lubich & Wanner, Geometric Numerical Integration (Springer)
- Automatic Differentiation in Machine Learning: a Survey (Baydin et al., JMLR 2018)

**Try it:** `./catalogue/project_grader/pgrade init --project 110 && ./catalogue/project_grader/pgrade grade --project 110`

---

<a id="p111-real-time-brain-computer-interface"></a>

## 111 — Real-Time Brain-Computer Interface (BCI) Neural Decoder

**ID:** `p111_real_time_brain_computer_interface` | **Primary Stack:** `rtrb, wide, nalgebra, optional #![no_std] DSP core` | **Time Budget:** `1500 ms`

Ingest high-channel-count simulated or open-dataset electrophysiology streams (EEG/ECoG/Neuropixels), perform online spike sorting, and decode intended motor trajectories in a closed loop. Closed-loop BCIs require hard real-time signal processing so prosthetic or cursor feedback feels instantaneous.

- **Core Concepts:** Hard real-time lock-free DSP pipelines, bandpass/CAR filtering, template-matching spike sorting, and low-latency Kalman or recurrent state-space decoding.
- **Milestone:** sustain sub- 10 ms end-to-end decoding latency across 256+ channels.
- **Architecture:** Structures a zero-allocation-per-sample streaming electrophysiology DSP pipeline: `common_average_reference` cancels shared environmental noise by subtracting the instantaneous cross-channel mean; `BandpassChannel` cascades unconditionally stable one-pole high-pass (DC blocking) and low-pass (anti-aliasing) IIR filters; and `detect_spikes` flags threshold crossings separated by a configurable refractory window.
- **Starter / Tests / Reference:** [`templates/tier_god/p111_real_time_brain_computer_interface.rs`](../templates/tier_god/p111_real_time_brain_computer_interface.rs) · [`tests/tier_god/p111_real_time_brain_computer_interface.rs`](../tests/tier_god/p111_real_time_brain_computer_interface.rs) · [`solutions/tier_god/p111_real_time_brain_computer_interface.rs`](../solutions/tier_god/p111_real_time_brain_computer_interface.rs)

### Exercises

1. Upgrade the one-pole cascade to a second-order Butterworth biquad using Direct Form II Transposed.
2. Replace global CAR with a median-based Common Median Reference (CMR) to stay robust against dead/noisy channels.
3. Implement a simple template-matching spike sorter classifying detected waveforms by Euclidean distance to unit templates.
4. Feed simulated spike counts into a 2D steady-state Kalman filter to decode cursor velocity.

### Progressive Hints

<details><summary>Hint 1</summary>

Compute one-pole time constants as `RC = 1 / (2 * pi * f_c)`, then `hp_alpha = RC_hp / (RC_hp + dt)` and `lp_alpha = dt / (RC_lp + dt)`.

</details>
<details><summary>Hint 2</summary>

Save `prev_x`, `prev_hp`, and `prev_lp` inside `BandpassChannel` so every sample runs in constant O(1) time.

</details>
<details><summary>Hint 3</summary>

Set `cooldown = refractory_samples` on each detected spike so a single wide action potential is never double-counted.

</details>

### References

- Real-time neural decoding for brain-computer interfaces (Hochberg / Shenoy lab tutorials)
- Common Average Referencing for high-density microelectrode arrays (Ludwig et al., J. Neural Eng. 2009)
- The Scientist and Engineer's Guide to Digital Signal Processing (Steven W. Smith)

**Try it:** `./catalogue/project_grader/pgrade init --project 111 && ./catalogue/project_grader/pgrade grade --project 111`

---

<a id="p112-autonomous-swarm-consensus-spatial"></a>

## 112 — Autonomous Swarm Consensus & Spatial Mesh Operating System

**ID:** `p112_autonomous_swarm_consensus_spatial` | **Primary Stack:** `nalgebra, tokio, ring` | **Time Budget:** `1500 ms`

Coordinate a decentralized fleet of autonomous drones or rovers sharing a unified 3D map, collision- free trajectories, and task assignments without a central server. Swarms must maintain global coordination despite intermittent radio links and individual robot failures.

- **Core Concepts:** Cooperative visual-inertial/UWB SLAM, distributed Model Predictive Control (DMPC), and intermittent Byzantine-resilient gossip over lossy wireless links.
- **Milestone:** simulate 25+ autonomous agents collaboratively mapping a 3D space while surviving node failures.
- **Architecture:** Combines cooperative localization and fault-tolerant spatial consensus. `trilaterate_2d` eliminates quadratic terms by subtracting anchor 0's circle equation from anchors `1..k`, forming an overdetermined linear system `A p = b` solved via closed-form 2x2 normal equations `A^T A p = A^T b`. `trimmed_mean_consensus` discards the `trim` extreme coordinates on each axis independently so up to `trim` Byzantine agents cannot skew the swarm centroid.
- **Starter / Tests / Reference:** [`templates/tier_god/p112_autonomous_swarm_consensus_spatial.rs`](../templates/tier_god/p112_autonomous_swarm_consensus_spatial.rs) · [`tests/tier_god/p112_autonomous_swarm_consensus_spatial.rs`](../tests/tier_god/p112_autonomous_swarm_consensus_spatial.rs) · [`solutions/tier_god/p112_autonomous_swarm_consensus_spatial.rs`](../solutions/tier_god/p112_autonomous_swarm_consensus_spatial.rs)

### Exercises

1. Refine the linearized trilateration estimate using 5 Gauss-Newton iterations on the exact nonlinear range residuals.
2. Extend `trilaterate_2d` to 3D with a 3x3 normal-equation solver requiring at least 4 non-coplanar anchors.
3. Implement a multi-round gossip simulation where agents converge toward the trimmed-mean consensus over a sparse graph.
4. Add Gaussian ranging noise and verify estimation RMSE shrinks as more beacons are added.

### Progressive Hints

<details><summary>Hint 1</summary>

Reject fewer than 3 anchors or ill-conditioned geometry where `|det(A^T A)| < 1e-10` (e.g., collinear beacons).

</details>
<details><summary>Hint 2</summary>

Be careful with signs in the linearized right-hand side: `(r0^2 - ri^2) + ||pi||^2 - ||p0||^2` matches `2 * (pi - p0) . p`.

</details>
<details><summary>Hint 3</summary>

Return `None` from `trimmed_mean_consensus` when `estimates.len() <= 2 * trim` so no empty slice is averaged.

</details>

### References

- Ultra-Wideband Localization Systems: Survey & Least-Squares Trilateration (Zafari et al., IEEE COMST 2019)
- Resilient Asymptotic Consensus in Robust Networks (LeBlanc et al., IEEE JSAC 2013)
- Probabilistic Robotics (Thrun, Burgard & Fox, MIT Press)

**Try it:** `./catalogue/project_grader/pgrade init --project 112 && ./catalogue/project_grader/pgrade grade --project 112`

---

<a id="p113-rust-to-fpga-asic-high-level"></a>

## 113 — Rust-to-FPGA / ASIC High-Level Synthesis (HLS) Silicon Compiler

**ID:** `p113_rust_to_fpga_asic_high_level` | **Primary Stack:** `Nightly rustc_driver, Verilator / Yosys` | **Time Budget:** `1500 ms`

Hook into rustc MIR to compile a synthesizable subset of safe Rust directly into cycle-accurate SystemVerilog or FIRRTL hardware circuits. Rust's ownership model maps naturally to hardware dataflow pipelines, eliminating entire classes of race conditions in custom silicon.

- **Core Concepts:** Mapping Rust ownership and affine types to hardware wire/channel handshakes (AXI- Stream), loop pipelining, static timing estimation, and co-simulation.
- **Milestone:** synthesize a Rust-authored cryptographic accelerator or packet parser and run it on an FPGA or Verilator sim.
- **Architecture:** Models the scheduling phase of an HLS silicon compiler over a dataflow DAG (`IrNode`). `topo_order` uses Kahn's algorithm to validate dependency IDs, detect cycles, and emit a valid topological ordering. `schedule_asap` assigns each operator to its earliest dependency-free clock cycle, while `schedule_resource_constrained` adds a cycle-indexed multiplier resource table capping concurrent `OpKind::Mul` starts at `max_muls_per_cycle`.
- **Starter / Tests / Reference:** [`templates/tier_god/p113_rust_to_fpga_asic_high_level.rs`](../templates/tier_god/p113_rust_to_fpga_asic_high_level.rs) · [`tests/tier_god/p113_rust_to_fpga_asic_high_level.rs`](../tests/tier_god/p113_rust_to_fpga_asic_high_level.rs) · [`solutions/tier_god/p113_rust_to_fpga_asic_high_level.rs`](../solutions/tier_god/p113_rust_to_fpga_asic_high_level.rs)

### Exercises

1. Implement As-Late-As-Possible (ALAP) scheduling from `total_latency` and compute per-node scheduling slack (mobility).
2. Identify and return the exact critical path of zero-slack nodes from input to output.
3. Add initiation-interval (II) modulo scheduling to model pipelined loop iterations overlapping across cycles.
4. Emit simple combinational/registered Verilog assignment statements from the computed `Schedule`.

### Progressive Hints

<details><summary>Hint 1</summary>

Map sparse node `id` values to dense `0..nodes.len()` slice indices before running Kahn's algorithm.

</details>
<details><summary>Hint 2</summary>

Each dependency `d` finishes at `start_cycles[d] + nodes[d].latency`, so the earliest start of `u` is the maximum over all `d`.

</details>
<details><summary>Hint 3</summary>

Return an error immediately if `max_muls_per_cycle == 0` when the DAG contains any `OpKind::Mul` node.

</details>

### References

- Synthesis and Optimization of Digital Circuits (Giovanni De Micheli, McGraw-Hill)
- High-Level Synthesis for FPGAs: From Prototyping to Deployment (Cong et al., IEEE TCAD 2011)
- CIRCT / FIRRTL Specification — circt.llvm.org

**Try it:** `./catalogue/project_grader/pgrade init --project 113 && ./catalogue/project_grader/pgrade grade --project 113`

---

<a id="p114-dna-data-storage-codec-error"></a>

## 114 — DNA Data Storage Codec & Error-Correcting Synthesis Pipeline

**ID:** `p114_dna_data_storage_codec_error` | **Primary Stack:** `std, rayon` | **Time Budget:** `1500 ms`

Encode arbitrary binary archives into synthetic DNA nucleotide sequences (A/C/G/T) engineered to survive biochemical synthesis, PCR amplification bias, and sequencing indels. DNA offers exabyte- per-gram archival density, but requires specialized error correction for insertions, deletions, and strand dropouts.

- **Core Concepts:** Fountain/RaptorQ + Reed-Solomon/LDPC inner-outer coding, biochemical constraint enforcement (GC-balance, no long homopolymers), and consensus strand reconstruction.
- **Milestone:** recover 100% of an encoded file after simulating realistic 5– 10% substitution, insertion, deletion, and strand-dropout rates.
- **Architecture:** Implements a Goldman-style rotating ternary DNA codec. Every byte (`0..=255`) is written as 6 base-3 digits (`3^6 = 729 >= 256`). Each trit selects the next nucleotide from the 3 bases *other* than the previous base via `(prev + 1 + trit) % 4`. This guarantees a strict maximum homopolymer run length of 1 for every possible input—including runs of all-zero bytes—while column-wise majority voting recovers clean strands from substitution noise.
- **Starter / Tests / Reference:** [`templates/tier_god/p114_dna_data_storage_codec_error.rs`](../templates/tier_god/p114_dna_data_storage_codec_error.rs) · [`tests/tier_god/p114_dna_data_storage_codec_error.rs`](../tests/tier_god/p114_dna_data_storage_codec_error.rs) · [`solutions/tier_god/p114_dna_data_storage_codec_error.rs`](../solutions/tier_god/p114_dna_data_storage_codec_error.rs)

### Exercises

1. Pack bytes into 5-trit / variable-length Huffman ternary symbols to raise storage density from 1.33 toward ~1.58 bits/nt.
2. Add XOR fountain droplet encoding so the full file recovers even after 20% random strand dropouts.
3. Implement Needleman-Wunsch or banded edit-distance alignment to handle insertion/deletion errors in `consensus_strand`.
4. Reject DNA strands whose sliding 20-nt GC fraction drifts outside `[0.40, 0.60]`.

### Progressive Hints

<details><summary>Hint 1</summary>

Start the encoder and decoder with the exact same virtual previous base (`0` representing `'A'`).

</details>
<details><summary>Hint 2</summary>

Invert the rotating step with `trit = (cur + 4 - prev - 1) % 4`, rejecting `cur == prev` or `trit >= 3` as invalid input.

</details>
<details><summary>Hint 3</summary>

Validate that all reads share the same length before computing column-wise majority votes in `consensus_strand`.

</details>

### References

- Towards practical, high-capacity, low-maintenance information storage in synthesized DNA (Goldman et al., Nature 2013)
- DNA Fountain enables a robust and efficient storage architecture (Erlich & Zielinski, Science 2017)
- Organick et al., Random access in large-scale DNA data storage (Nature Biotechnology 2018)

**Try it:** `./catalogue/project_grader/pgrade init --project 114 && ./catalogue/project_grader/pgrade grade --project 114`

---

<a id="p115-confidential-computing-oblivious"></a>

## 115 — Confidential Computing & Oblivious RAM (ORAM) Enclave Runtime

**ID:** `p115_confidential_computing_oblivious` | **Primary Stack:** `rustix, tokio, ring` | **Time Budget:** `1500 ms`

Build a zero-trust distributed execution environment running on hardware TEEs (AMD SEV-SNP / Intel TDX / ARM CCA) with remote attestation and access-pattern-hiding memory. Even when RAM is encrypted, an attacker watching which memory addresses are accessed can leak secrets—ORAM shuffles memory on every read to hide access patterns.

- **Core Concepts:** Cryptographic attestation-chain verification, sealed key provisioning, Path ORAM / oblivious sorting to defeat memory-access side channels, and minimal TCB design.
- **Milestone:** run a confidential multi-party query inside an attested enclave where a compromised host OS cannot infer access patterns.
- **Architecture:** Implements deterministic Path ORAM (Stefanov et al.) over a 1-indexed complete binary tree of height `H` (`2^H` leaves). Every access fetches the entire path from root to `old_leaf` into the trusted enclave `stash`, remaps `block_id` to `new_leaf`, reads or updates its payload, and greedily evicts stash blocks back onto the *old* path from leaf-most level up to root while obeying bucket capacity and subtree-path invariants.
- **Starter / Tests / Reference:** [`templates/tier_god/p115_confidential_computing_oblivious.rs`](../templates/tier_god/p115_confidential_computing_oblivious.rs) · [`tests/tier_god/p115_confidential_computing_oblivious.rs`](../tests/tier_god/p115_confidential_computing_oblivious.rs) · [`solutions/tier_god/p115_confidential_computing_oblivious.rs`](../solutions/tier_god/p115_confidential_computing_oblivious.rs)

### Exercises

1. Measure peak and average stash occupancy across 10,000 random accesses with `bucket_size = 2, 3, 4`.
2. Simulate an untrusted host trace logger recording every accessed bucket index and verify accesses appear uniformly random.
3. Add a fixed-size dummy-block pad so every tree write always emits exactly `bucket_size` encrypted blocks per level.
4. Add recursive position maps so even the enclave position map fits in O(1) trusted memory.

### Progressive Hints

<details><summary>Hint 1</summary>

For a 1-indexed binary tree of height `H`, leaf `l` lives at node index `(1 << H) + l`; shifting right repeatedly walks straight to root `1`.

</details>
<details><summary>Hint 2</summary>

A node at depth `d` covers `leaf` iff `((1 << H) + leaf) >> (H - d) == node`.

</details>
<details><summary>Hint 3</summary>

Use `stash.swap_remove(idx)` when evicting a matching block into a bucket, incrementing `idx` only when the block stays in the stash.

</details>

### References

- Path ORAM: An Extremely Simple Oblivious RAM Protocol (Stefanov et al., ACM CCS 2013)
- Practical Oblivious Data Structures (Wang et al., ACM CCS 2014)
- AMD SEV-SNP / Intel TDX Confidential Computing Architecture Whitepapers

**Try it:** `./catalogue/project_grader/pgrade init --project 115 && ./catalogue/project_grader/pgrade grade --project 115`

---

<a id="p116-neuro-symbolic-program-synthesizer"></a>

## 116 — Neuro-Symbolic Program Synthesizer & E-Graph Equality Prover

**ID:** `p116_neuro_symbolic_program_synthesizer` | **Primary Stack:** `std, custom SMT or z3` | **Time Budget:** `1500 ms`

Combine an e-graph equality saturation engine, an SMT/superposition theorem prover, and guided search to automatically synthesize and superoptimize verified Rust code from formal specs. E-graphs compactly represent millions of equivalent program rewrites simultaneously, letting you extract the fastest provably equivalent version.

- **Core Concepts:** Term-rewriting e-graphs, cost-guided extraction, counterexample-guided inductive synthesis (CEGIS), and machine-checked equivalence proofs.
- **Milestone:** automatically discover branchless SIMD or bit- twiddling optimizations and prove bit-exact equivalence to naive references.
- **Architecture:** Implements a compact `egg`-style e-graph combining union-find equivalence classes, hashconsing (`memo`), and congruence closure (`rebuild`). `add` canonicalizes child `Id`s before checking `memo`, deduplicating structurally identical expressions. `union` merges e-classes lazily, and `rebuild` loops until no further parent nodes collide under canonicalization. `extract_min_cost` runs bottom-up fixed-point dynamic programming to select the lowest-cost equivalent expression tree.
- **Starter / Tests / Reference:** [`templates/tier_god/p116_neuro_symbolic_program_synthesizer.rs`](../templates/tier_god/p116_neuro_symbolic_program_synthesizer.rs) · [`tests/tier_god/p116_neuro_symbolic_program_synthesizer.rs`](../tests/tier_god/p116_neuro_symbolic_program_synthesizer.rs) · [`solutions/tier_god/p116_neuro_symbolic_program_synthesizer.rs`](../solutions/tier_god/p116_neuro_symbolic_program_synthesizer.rs)

### Exercises

1. Add a rewrite-rule engine applying patterns such as `(* x 2) -> (<< x 1)` and `(+ x 0) -> x` until equality saturation.
2. Add commutative/associative rules for `Add` and `Mul` and bound saturation by an iteration or node-count limit.
3. Extend `ENode` with bitwise `And`/`Or`/`Xor` and synthesize branchless bit-twiddling identities.
4. Emit a step-by-step rewrite proof trace connecting the input expression to the extracted minimum-cost form.

### Progressive Hints

<details><summary>Hint 1</summary>

In `rebuild`, collect colliding `(er, root)` pairs into a `merges` vector while iterating, then apply unions after updating `memo` and `classes`.

</details>
<details><summary>Hint 2</summary>

Always call `self.rebuild()` at the start of `extract_min_cost` so all node children reference canonical roots.

</details>
<details><summary>Hint 3</summary>

Fixed-point extraction naturally handles cyclic e-graphs because costs strictly increase along recursive operators.

</details>

### References

- egg: Fast and Extensible Equality Saturation (Willsey et al., POPL 2021)
- Equality Saturation: A New Approach to Optimization (Tate et al., POPL 2009)
- The `egg` Rust Crate Documentation — egraphs-good.github.io

**Try it:** `./catalogue/project_grader/pgrade init --project 116 && ./catalogue/project_grader/pgrade grade --project 116`

---

<a id="p117-photonic-analog-in-memory-compute"></a>

## 117 — Photonic & Analog In-Memory Compute Graph Compiler

**ID:** `p117_photonic_analog_in_memory_compute` | **Primary Stack:** `std, nalgebra, rayon` | **Time Budget:** `1500 ms`

Build a compiler that lowers neural or linear-algebra compute graphs onto simulated optical (Mach- Zehnder interferometer) or resistive crossbar analog accelerators. Analog and photonic chips perform matrix multiplication at the speed of light or Ohm's law, but require noise-aware compilation to maintain accuracy.

- **Core Concepts:** Unitary SVD decomposition, analog thermal/shot-noise modeling, DAC/ADC bit-precision allocation, and spatial-temporal crossbar mapping.
- **Milestone:** compile a real neural network to a noisy analog hardware model while preserving target accuracy via noise-aware calibration.
- **Architecture:** Simulates an analog resistive-crossbar / photonic matrix-vector multiplier with explicit precision modeling. `QuantParams` computes symmetric signed integer bounds `[-qmax, qmax]` and step size `max_abs / qmax`. `analog_matvec` quantizes both weights and inputs, accumulates exact integer dot products in the crossbar domain, rescales to analog current, injects thermal/shot noise, and passes the result through an `adc_bits`-bit ADC quantizer.
- **Starter / Tests / Reference:** [`templates/tier_god/p117_photonic_analog_in_memory_compute.rs`](../templates/tier_god/p117_photonic_analog_in_memory_compute.rs) · [`tests/tier_god/p117_photonic_analog_in_memory_compute.rs`](../tests/tier_god/p117_photonic_analog_in_memory_compute.rs) · [`solutions/tier_god/p117_photonic_analog_in_memory_compute.rs`](../solutions/tier_god/p117_photonic_analog_in_memory_compute.rs)

### Exercises

1. Add per-row weight quantization scales and quantify the SNR improvement over a single global matrix scale.
2. Implement 2x2 Mach-Zehnder Interferometer (MZI) unitary decomposition (Clements mesh) for optical matrix multiplication.
3. Search for the lowest `(weight_bits, adc_bits)` pair meeting a target SNR threshold (e.g., 30 dB).
4. Add Monte Carlo thermal-noise trials and report mean/99th-percentile output classification accuracy.

### Progressive Hints

<details><summary>Hint 1</summary>

Return `scale = 1.0` when `max_abs == 0.0` to avoid division by zero on all-zero matrices or vectors.

</details>
<details><summary>Hint 2</summary>

Clamp rounded integer values to `[-qmax, qmax]` so extreme inputs saturate cleanly instead of wrapping.

</details>
<details><summary>Hint 3</summary>

Compute SNR in decibels as `10 * log10(sum(ref^2) / sum((ref - noisy)^2))`, returning `f64::INFINITY` on zero error.

</details>

### References

- Deep learning with coherent nanophotonic circuits (Shen et al., Nature Photonics 2017)
- Analog in-memory computing for deep learning (Sebastian et al., Nature Nanotechnology 2020)
- Quantization and Training of Neural Networks for Efficient Integer-Arithmetic-Only Inference (Jacob et al., CVPR 2018)

**Try it:** `./catalogue/project_grader/pgrade init --project 117 && ./catalogue/project_grader/pgrade grade --project 117`

---

<a id="p118-interplanetary-delay-tolerant"></a>

## 118 — Interplanetary Delay-Tolerant Networking (DTN) Stack

**ID:** `p118_interplanetary_delay_tolerant` | **Primary Stack:** `#![no_std] Sans-I/O core + tokio terrestrial shell` | **Time Budget:** `1500 ms`

Implement RFC 9171 Bundle Protocol v7 (BPv7), Licklider Transmission Protocol (LTP), and Contact Graph Routing (CGR) for networks with hours-long light-time delays and scheduled orbital blackouts. Standard TCP fails in deep space because round-trip handshakes take tens of minutes and links vanish behind planets.

- **Core Concepts:** Store-and-forward custody transfer, CBOR wire framing, time-varying orbital topology routing, and #![no_std] flight-software compatibility.
- **Milestone:** reliably route multi- megabyte bundles across a simulated Earth–Moon–Mars relay network.
- **Architecture:** Implements Contact Graph Routing (CGR) over time-varying deep-space links. Each directional `Contact` is open during `[start, end)` with propagation delay `owlt`. Because link arrivals are monotonic and non-decreasing in departure time (FIFO property), time-dependent Dijkstra finds the exact earliest arrival time from `src` to `dst` while waiting passively at intermediate relays whenever the next orbital window has not yet opened.
- **Starter / Tests / Reference:** [`templates/tier_god/p118_interplanetary_delay_tolerant.rs`](../templates/tier_god/p118_interplanetary_delay_tolerant.rs) · [`tests/tier_god/p118_interplanetary_delay_tolerant.rs`](../tests/tier_god/p118_interplanetary_delay_tolerant.rs) · [`solutions/tier_god/p118_interplanetary_delay_tolerant.rs`](../solutions/tier_god/p118_interplanetary_delay_tolerant.rs)

### Exercises

1. Add per-contact bandwidth capacity and bundle size so large bundles cannot exceed `rate * (end - depart)`.
2. Extend route selection to prefer fewer hops when multiple routes share the same earliest arrival time.
3. Add minimal CBOR encoding/decoding for RFC 9171 Bundle Protocol v7 primary blocks.
4. Simulate a periodic Earth–Moon–Mars orbital schedule with occultation blackouts and verify bundle custody delivery.

### Progressive Hints

<details><summary>Hint 1</summary>

Compute departure time on contact `c` as `depart = now.max(c.start)` and skip the contact if `depart >= c.end`.

</details>
<details><summary>Hint 2</summary>

Use `BinaryHeap<Reverse<(u64, usize)>>` as a min-heap keyed by arrival time, ignoring stale popped entries with `now > best[node]`.

</details>
<details><summary>Hint 3</summary>

Record `(parent_node, contact)` in a `prev` map whenever an arrival improves so `earliest_arrival` can reconstruct the exact hop sequence.

</details>

### References

- RFC 9171: Bundle Protocol Version 7 (BPv7) — IETF
- Contact Graph Routing in Delay-Tolerant Networks (Araniti et al., IEEE Comm. Magazine 2015)
- NASA JPL Interplanetary Overlay Network (ION) DTN Architecture

**Try it:** `./catalogue/project_grader/pgrade init --project 118 && ./catalogue/project_grader/pgrade grade --project 118`

---

<a id="p119-real-time-nanopore-basecaller-pan"></a>

## 119 — Real-Time Nanopore Basecaller & Pan-Genome Graph Aligner

**ID:** `p119_real_time_nanopore_basecaller_pan` | **Primary Stack:** `wide, wgpu, memmap2, rayon` | **Time Budget:** `1500 ms`

Decode raw electrical squiggle signals into DNA reads and align them in real time against a compressed pangenome variation graph (GFA) representing thousands of reference genomes. Aligning against a graph instead of a single linear reference eliminates reference bias in clinical genomics.

- **Core Concepts:** Streaming SIMD/GPU neural basecalling, compressed r-index / BWT graph indexing, bit- parallel Myers/wavefront alignment, and memory-mapped terabyte-scale indices.
- **Milestone:** basecall and align streaming reads against a multi-genome variation graph at real-time sequencing speed.
- **Architecture:** Implements the core compressed-index primitives of bioinformatics read aligners: suffix-array construction over the DNA alphabet `{'$', 'A', 'C', 'G', 'T'}`, Burrows-Wheeler Transform (`build_bwt`), LF-mapping inversion (`invert_bwt`), and FM-index backward search (`FmIndex`) returning exact suffix-array intervals `[lo, hi)`, occurrence counts, and sorted genomic coordinates.
- **Starter / Tests / Reference:** [`templates/tier_god/p119_real_time_nanopore_basecaller_pan.rs`](../templates/tier_god/p119_real_time_nanopore_basecaller_pan.rs) · [`tests/tier_god/p119_real_time_nanopore_basecaller_pan.rs`](../tests/tier_god/p119_real_time_nanopore_basecaller_pan.rs) · [`solutions/tier_god/p119_real_time_nanopore_basecaller_pan.rs`](../solutions/tier_god/p119_real_time_nanopore_basecaller_pan.rs)

### Exercises

1. Replace the naive `O(n^2 log n)` suffix sort with prefix doubling (`O(n log^2 n)`) to index megabase sequences.
2. Add `O(1)`-spaced suffix-array checkpoints and recover unstored positions via LF-mapping walks.
3. Extend backward search to allow up to `k` substitutions (backtracking seed-and-extend alignment).
4. Add a minimal GFA variation-graph parser and run k-mer seed lookup across branching paths.

### Progressive Hints

<details><summary>Hint 1</summary>

In `invert_bwt`, row `0` corresponds to the smallest suffix `'$'`, so `bwt[0]` is always the last character immediately preceding `'$'`.

</details>
<details><summary>Hint 2</summary>

Use the `C[r]` cumulative counts table plus `Occ[row][r]` prefix counts so `LF(row) = C[r] + Occ[row][r]` runs in O(1).

</details>
<details><summary>Hint 3</summary>

In `backward_search`, iterate over `pattern` bytes in reverse, shrinking `[lo, hi)` until either the pattern completes or `lo >= hi`.

</details>

### References

- Opportunistic Data Structures with Applications (Ferragina & Manzini, FOCS 2000)
- Fast and accurate short read alignment with Burrows-Wheeler transform (Li & Durbin, Bioinformatics 2009)
- Graph Indexing for Pangenomes: Giraffe / r-index (Sirén et al., Science 2021)

**Try it:** `./catalogue/project_grader/pgrade init --project 119 && ./catalogue/project_grader/pgrade grade --project 119`

---

<a id="p120-self-verifying-proof-carrying"></a>

## 120 — Self-Verifying Proof-Carrying Autonomous Operating System

**ID:** `p120_self_verifying_proof_carrying` | **Primary Stack:** `#![no_std], Cranelift/custom JIT, SMT/type-proof checker` | **Time Budget:** `1500 ms`

Design a capability-based OS that can synthesize or accept untrusted driver/scheduler patches at runtime, mechanically verify their safety proofs before loading, and JIT-hot-swap them without rebooting. Proof-Carrying Code shifts the heavy verification work to the producer while the kernel runs a tiny, fast proof checker.

- **Core Concepts:** Proof-Carrying Code (PCC) verification in a tiny trusted kernel, live state-migration across hot-swapped modules, and formal resource/termination bounds.
- **Milestone:** hot-swap a running network scheduler or block driver under live load with zero dropped connections.
- **Architecture:** Models Proof-Carrying Code (PCC) admission control in a minimal kernel. Untrusted stack bytecode arrives paired with a `Certificate { max_stack, step_bound }`. `verify_pcc` statically simulates abstract stack depth across every instruction—rejecting empty programs, missing `Halt`, stack underflows, peak depths exceeding `max_stack`, and step counts exceeding `step_bound`—in a single linear pass. `execute_verified` refuses to interpret any program until verification succeeds.
- **Starter / Tests / Reference:** [`templates/tier_god/p120_self_verifying_proof_carrying.rs`](../templates/tier_god/p120_self_verifying_proof_carrying.rs) · [`tests/tier_god/p120_self_verifying_proof_carrying.rs`](../tests/tier_god/p120_self_verifying_proof_carrying.rs) · [`solutions/tier_god/p120_self_verifying_proof_carrying.rs`](../solutions/tier_god/p120_self_verifying_proof_carrying.rs)

### Exercises

1. Add conditional forward jumps (`JmpIfZero`) and verify both branches agree on stack depth at every merge point.
2. Attach a linear fuel/gas cost per opcode and enforce a worst-case execution-time certificate.
3. Add a live hot-swap state-transfer function that validates schema compatibility between old and new stack snapshots.
4. Compile verified stack bytecode down to an emitted C or x86-64/AArch64 straight-line instruction buffer.

### Progressive Hints

<details><summary>Hint 1</summary>

Check `steps > cert.step_bound` before decoding each instruction, counting `Halt` as a step.

</details>
<details><summary>Hint 2</summary>

Update abstract stack depth per opcode: `Push`/`Dup` add 1, `Add`/`Sub`/`Pop` remove 1, `Swap` preserves depth (requires >= 2).

</details>
<details><summary>Hint 3</summary>

Verify peak depth against `cert.max_stack` after every non-halting instruction so transient overflows are caught immediately.

</details>

### References

- Proof-Carrying Code (George C. Necula, POPL 1997)
- Typed Assembly Language (Morrisett et al., POPL 1998)
- Linux eBPF Verifier Design — docs.kernel.org/bpf/verifier.html

**Try it:** `./catalogue/project_grader/pgrade init --project 120 && ./catalogue/project_grader/pgrade grade --project 120`

---
