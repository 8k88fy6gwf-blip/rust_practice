# Tier 3 — Interop, WebAssembly, Data, Embedded & Security

Take Rust beyond standalone native binaries—bridging C/Python, targeting WASM/WASI, exploiting SIMD lanes, running `#![no_std]` on hardware, and building domain-specific engines.

> **Grader quick commands:** `./catalogue/project_grader/pgrade list --tier tier3` · `./catalogue/project_grader/pgrade init --tier tier3` · `./catalogue/project_grader/pgrade grade --tier tier3`

Back to [Master Catalogue Hub](../README.md) · [Hints](../HINTS.md) · [Exercises](../EXERCISES.md) · [References](../REFERENCES.md) · [Progress Tracker](../PROGRESS_TRACKER.md)

## Index

| Code | Project | Core Concepts | Stack | Files |
|---|---|---|---|---|
| `41` | [C FFI Safe Wrapper & Polyglot Native Extension](#p041-c-ffi-safe-wrapper-polyglot-native) | #[repr(C)] ABI, extern "C", opaque handles, CStr, panic guards at FFI boundaries, and GIL-free parallelism. | bindgen, pyo3 + maturin | [template](../templates/tier3/p041_c_ffi_safe_wrapper_polyglot_native.rs) · [tests](../tests/tier3/p041_c_ffi_safe_wrapper_polyglot_native.rs) · [solution](../solutions/tier3/p041_c_ffi_safe_wrapper_polyglot_native.rs) |
| `42` | [WebAssembly Compute App & WASI Plugin Host](#p042-webassembly-compute-app-wasi) | wasm32 targets, binary size tuning, zero-copy linear memory, WIT interfaces, and fuel- metered sandboxes. | wasm-bindgen, wasmtime | [template](../templates/tier3/p042_webassembly_compute_app_wasi.rs) · [tests](../tests/tier3/p042_webassembly_compute_app_wasi.rs) · [solution](../solutions/tier3/p042_webassembly_compute_app_wasi.rs) |
| `43` | [Columnar Query Engine & SIMD Vectorized Analytics](#p043-columnar-query-engine-simd) | SoA memory layouts, #[repr(align(64))], portable SIMD, branchless masks, and morsel-driven parallelism. | wide / std::simd, rayon, memmap2 | [template](../templates/tier3/p043_columnar_query_engine_simd.rs) · [tests](../tests/tier3/p043_columnar_query_engine_simd.rs) · [solution](../solutions/tier3/p043_columnar_query_engine_simd.rs) |
| `44` | [Async Embedded Firmware (#![no_std] Hardware)](#p044-async-embedded-firmware-no-std) | #![no_std] / #![no_main], heapless collections, interrupt-driven async tasks, DMA ownership, and HAL typestates. | embassy, embedded-hal, probe-rs | [template](../templates/tier3/p044_async_embedded_firmware_no_std.rs) · [tests](../tests/tier3/p044_async_embedded_firmware_no_std.rs) · [solution](../solutions/tier3/p044_async_embedded_firmware_no_std.rs) |
| `45` | [Constant-Time Cryptography & Minimal TLS 1.3](#p045-constant-time-cryptography-minimal) | Branchless constant-time ops, scrubbing secrets on Drop, panic-free record parsing, and strict state machines. | subtle, zeroize, proptest, cargo-fuzz | [template](../templates/tier3/p045_constant_time_cryptography_minimal.rs) · [tests](../tests/tier3/p045_constant_time_cryptography_minimal.rs) · [solution](../solutions/tier3/p045_constant_time_cryptography_minimal.rs) |
| `46` | [Distributed Message Broker (Mini-Kafka)](#p046-distributed-message-broker-mini) | Segmented log files with sparse offset indexes, batch compression, backpressure, and OS zero-copy I/O. | tokio, bytes, crc32fast | [template](../templates/tier3/p046_distributed_message_broker_mini.rs) · [tests](../tests/tier3/p046_distributed_message_broker_mini.rs) · [solution](../solutions/tier3/p046_distributed_message_broker_mini.rs) |
| `47` | [Time-Series Database (TSDB)](#p047-time-series-database-tsdb) | Bit-packed chunk encoders, time-partitioned storage blocks, tag inverted indexes, and retention-policy eviction. | std::fs, rayon | [template](../templates/tier3/p047_time_series_database_tsdb.rs) · [tests](../tests/tier3/p047_time_series_database_tsdb.rs) · [solution](../solutions/tier3/p047_time_series_database_tsdb.rs) |
| `48` | [Physically Based (PBR) Monte Carlo Path Tracer](#p048-physically-based-pbr-monte-carlo) | SIMD ray-box intersection, Surface Area Heuristic (SAH) BVH construction, and progressive tile-based rendering. | glam, rayon, exr | [template](../templates/tier3/p048_physically_based_pbr_monte_carlo.rs) · [tests](../tests/tier3/p048_physically_based_pbr_monte_carlo.rs) · [solution](../solutions/tier3/p048_physically_based_pbr_monte_carlo.rs) |
| `49` | [Zero-Copy Binary Serialization Framework (Mini-rkyv)](#p049-zero-copy-binary-serialization) | Relative pointers, strict alignment checks, byte-level validation passes, and companion # [derive] proc-macros. | std, syn, quote | [template](../templates/tier3/p049_zero_copy_binary_serialization.rs) · [tests](../tests/tier3/p049_zero_copy_binary_serialization.rs) · [solution](../solutions/tier3/p049_zero_copy_binary_serialization.rs) |
| `50` | [Vector Database & HNSW Nearest-Neighbor Index](#p050-vector-database-hnsw-nearest) | SIMD-accelerated cosine/L2 distance kernels, memory-mapped vector pages, and quantized (int8/binary) vector compression. | wide, rayon, memmap2 | [template](../templates/tier3/p050_vector_database_hnsw_nearest.rs) · [tests](../tests/tier3/p050_vector_database_hnsw_nearest.rs) · [solution](../solutions/tier3/p050_vector_database_hnsw_nearest.rs) |
| `51` | [Tensor Autograd Engine & Neural Network Runtime](#p051-tensor-autograd-engine-neural) | Strided view broadcasting without copies, tape-based computation graphs, cache-blocked GEMM, and SIMD kernels. | rayon, wide | [template](../templates/tier3/p051_tensor_autograd_engine_neural.rs) · [tests](../tests/tier3/p051_tensor_autograd_engine_neural.rs) · [solution](../solutions/tier3/p051_tensor_autograd_engine_neural.rs) |
| `52` | [SSH Client & Server Implementation](#p052-ssh-client-server-implementation) | Binary packet encryption/MAC framing, async channel multiplexing, and Unix pseudoterminal (PTY) integration. | tokio, ring / RustCrypto | [template](../templates/tier3/p052_ssh_client_server_implementation.rs) · [tests](../tests/tier3/p052_ssh_client_server_implementation.rs) · [solution](../solutions/tier3/p052_ssh_client_server_implementation.rs) |
| `53` | [Recursive DNS Resolver & Authoritative Server](#p053-recursive-dns-resolver) | Cycle-safe pointer decompression on untrusted packets, UDP/TCP fallback, and concurrent expiring caches. | tokio, bytes | [template](../templates/tier3/p053_recursive_dns_resolver.rs) · [tests](../tests/tier3/p053_recursive_dns_resolver.rs) · [solution](../solutions/tier3/p053_recursive_dns_resolver.rs) |
| `54` | [Static Analysis Linter & Auto-Formatter](#p054-static-analysis-linter-auto) | Trivia-preserving CSTs, visitor traits, Wadler-Lindig pretty-printing algebra, and rich terminal error spans. | std, miette | [template](../templates/tier3/p054_static_analysis_linter_auto.rs) · [tests](../tests/tier3/p054_static_analysis_linter_auto.rs) · [solution](../solutions/tier3/p054_static_analysis_linter_auto.rs) |
| `55` | [Zero-Dependency LLM Inference Engine (GGUF)](#p055-zero-dependency-llm-inference) | On-the-fly 4-bit/8-bit dequantization, SIMD dot-product kernels, memory-bandwidth optimization, and BPE tokenization. | memmap2, wide, rayon | [template](../templates/tier3/p055_zero_dependency_llm_inference.rs) · [tests](../tests/tier3/p055_zero_dependency_llm_inference.rs) · [solution](../solutions/tier3/p055_zero_dependency_llm_inference.rs) |
| `56` | [Low-Latency Limit Order Book & Matching Engine](#p056-low-latency-limit-order-book) | Pre-allocated slab pools, intrusive/flat price levels, cache-line alignment, and binary FIX/SBE wire framing. | std, criterion | [template](../templates/tier3/p056_low_latency_limit_order_book.rs) · [tests](../tests/tier3/p056_low_latency_limit_order_book.rs) · [solution](../solutions/tier3/p056_low_latency_limit_order_book.rs) |
| `57` | [Userspace VPN Tunnel (WireGuard-Style)](#p057-userspace-vpn-tunnel-wireguard) | Sliding replay-window bitmasks, key rotation timers, zero-copy packet buffers, and OS routing table integration. | tun-tap, tokio, ring | [template](../templates/tier3/p057_userspace_vpn_tunnel_wireguard.rs) · [tests](../tests/tier3/p057_userspace_vpn_tunnel_wireguard.rs) · [solution](../solutions/tier3/p057_userspace_vpn_tunnel_wireguard.rs) |
| `58` | [Graph Database & Datalog Query Engine](#p058-graph-database-datalog-query) | Cache-friendly CSR adjacency arrays, bitset frontiers for parallel BFS, and worst-case optimal join algorithms. | std, memmap2, rayon | [template](../templates/tier3/p058_graph_database_datalog_query.rs) · [tests](../tests/tier3/p058_graph_database_datalog_query.rs) · [solution](../solutions/tier3/p058_graph_database_datalog_query.rs) |
| `59` | [Geospatial R-Tree Index & Vector Tile Server](#p059-geospatial-r-tree-index-vector) | Spatial bounding-box splitting, geodesic distance math, polygon clipping, and protobuf wire encoding. | tokio, bytes | [template](../templates/tier3/p059_geospatial_r_tree_index_vector.rs) · [tests](../tests/tier3/p059_geospatial_r_tree_index_vector.rs) · [solution](../solutions/tier3/p059_geospatial_r_tree_index_vector.rs) |
| `60` | [Video Codec & MP4 Container Demuxer](#p060-video-codec-mp4-container-demuxer) | Bit-exact reader/writer streams, YUV-to-RGB color conversion, SIMD 8 × 8 DCT transforms, and frame reference buffers. | std, wide | [template](../templates/tier3/p060_video_codec_mp4_container_demuxer.rs) · [tests](../tests/tier3/p060_video_codec_mp4_container_demuxer.rs) · [solution](../solutions/tier3/p060_video_codec_mp4_container_demuxer.rs) |

<a id="p041-c-ffi-safe-wrapper-polyglot-native"></a>

## 41 — C FFI Safe Wrapper & Polyglot Native Extension

**ID:** `p041_c_ffi_safe_wrapper_polyglot_native` | **Primary Stack:** `bindgen, pyo3 + maturin` | **Time Budget:** `1000 ms`

Wrap a C library in an idiomatic safe Rust crate, then expose a Rust compute engine directly to Python or Node.js.

- **Core Concepts:** #[repr(C)] ABI, extern "C", opaque handles, CStr, panic guards at FFI boundaries, and GIL-free parallelism.
- **Stretch:** export a C header via cbindgen and link it into a C++ harness.
- **Architecture:** Separates raw C ABI entry points (`#[repr(C)]` types, `extern "C"` functions returning integer status codes) from idiomatic safe Rust wrappers. Raw pointers are checked for null, C strings are validated via `CStr::from_ptr().to_str()`, and every boundary call is wrapped in `std::panic::catch_unwind` to prevent undefined behavior from unwinding across C frames.
- **Starter / Tests / Reference:** [`templates/tier3/p041_c_ffi_safe_wrapper_polyglot_native.rs`](../templates/tier3/p041_c_ffi_safe_wrapper_polyglot_native.rs) · [`tests/tier3/p041_c_ffi_safe_wrapper_polyglot_native.rs`](../tests/tier3/p041_c_ffi_safe_wrapper_polyglot_native.rs) · [`solutions/tier3/p041_c_ffi_safe_wrapper_polyglot_native.rs`](../solutions/tier3/p041_c_ffi_safe_wrapper_polyglot_native.rs)

### Exercises

1. Add an opaque heap-allocated handle (`Box::into_raw` / `Box::from_raw`) with `create` and `free` C functions and a safe `Drop` wrapper.
2. Export a C header with `cbindgen` and call `c_point_distance` and `c_greeting_len` from a small C program.
3. Add a `c_polyline_length(pts: *const CPoint, len: usize, out: *mut f64) -> CStatus` function that handles zero-length slices safely.
4. Expose the distance engine to Python with PyO3 and release the GIL for batch calculations.

### Progressive Hints

<details><summary>Hint 1</summary>

Represent every error condition in a `#[repr(C)]` status enum so C callers never have to inspect Rust `Result` types or catch panics.

</details>
<details><summary>Hint 2</summary>

Inside `extern "C"`, wrap body logic in `guard_ffi(AssertUnwindSafe(|| { ... }))` and check all pointer arguments with `.is_null()` before dereferencing.

</details>
<details><summary>Hint 3</summary>

In the safe wrapper `greeting_len`, use `CString::new(name)` to catch interior NUL bytes before handing a pointer to `c_greeting_len`.

</details>

### References

- The Rustonomicon — Foreign Function Interface (https://doc.rust-lang.org/nomicon/ffi.html)
- Rust `std::ffi::CStr` and `CString` documentation
- PyO3 User Guide (https://pyo3.rs/)

**Try it:** `./catalogue/project_grader/pgrade init --project 41 && ./catalogue/project_grader/pgrade grade --project 41`

---

<a id="p042-webassembly-compute-app-wasi"></a>

## 42 — WebAssembly Compute App & WASI Plugin Host

**ID:** `p042_webassembly_compute_app_wasi` | **Primary Stack:** `wasm-bindgen, wasmtime` | **Time Budget:** `1000 ms`

Compile a Rust compute module for the browser, then build a native host executing untrusted WASI plugins inside strict resource limits.

- **Core Concepts:** wasm32 targets, binary size tuning, zero-copy linear memory, WIT interfaces, and fuel- metered sandboxes.
- **Stretch:** enforce per-plugin memory caps and execution timeouts.
- **Architecture:** Implements the core front-end of a WebAssembly binary validator: unsigned LEB128 integer decoding, 8-byte magic/version header validation, zero-copy section slicing (`WasmSection<'a>`), and a saturating `FuelMeter` for sandboxed execution budgets.
- **Starter / Tests / Reference:** [`templates/tier3/p042_webassembly_compute_app_wasi.rs`](../templates/tier3/p042_webassembly_compute_app_wasi.rs) · [`tests/tier3/p042_webassembly_compute_app_wasi.rs`](../tests/tier3/p042_webassembly_compute_app_wasi.rs) · [`solutions/tier3/p042_webassembly_compute_app_wasi.rs`](../solutions/tier3/p042_webassembly_compute_app_wasi.rs)

### Exercises

1. Decode the Export section (id 7) to list exported function names and indices from a compiled `.wasm` binary.
2. Enforce a maximum linear memory page cap by parsing the Memory section (id 5) limits.
3. Add a signed LEB128 (`i32`) decoder for WASM constant expressions and branch offsets.
4. Compile a compute kernel to `wasm32-unknown-unknown` and run it inside `wasmtime` with fuel metering enabled.

### Progressive Hints

<details><summary>Hint 1</summary>

Decode LEB128 7 bits at a time (`byte & 0x7F`); reject shift >= 35 or a 5th byte with bits above `0x0F` to prevent `u32` overflow.

</details>
<details><summary>Hint 2</summary>

After checking `\0asm` and little-endian version `1`, loop from byte offset 8, reading section ID, LEB128 payload length, and slicing with checked arithmetic.

</details>
<details><summary>Hint 3</summary>

In `FuelMeter::consume`, use `checked_sub` so an out-of-fuel call saturates remaining fuel to 0 and returns `false`.

</details>

### References

- WebAssembly Core Specification 2.0 — Binary Format (https://webassembly.github.io/spec/core/binary/)
- Wasmtime Documentation — Fuel and Resource Limiting (https://docs.wasmtime.dev/)
- LEB128 encoding reference

**Try it:** `./catalogue/project_grader/pgrade init --project 42 && ./catalogue/project_grader/pgrade grade --project 42`

---

<a id="p043-columnar-query-engine-simd"></a>

## 43 — Columnar Query Engine & SIMD Vectorized Analytics

**ID:** `p043_columnar_query_engine_simd` | **Primary Stack:** `wide / std::simd, rayon, memmap2` | **Time Budget:** `1000 ms`

Build a mini analytical engine (Polars/DuckDB-style) that scans columnar tables, filters bitmasks, and aggregates using SIMD lanes.

- **Core Concepts:** SoA memory layouts, #[repr(align(64))], portable SIMD, branchless masks, and morsel-driven parallelism.
- **Stretch:** add dictionary encoding and late materialization.
- **Architecture:** Uses Structure-of-Arrays (`ColumnBatch`) storage for cache-friendly scans, builds a boolean predicate mask, and reduces selected values through an `#[repr(align(64))]` 8-lane accumulator to eliminate loop-carried floating-point dependencies and encourage auto-vectorization.
- **Starter / Tests / Reference:** [`templates/tier3/p043_columnar_query_engine_simd.rs`](../templates/tier3/p043_columnar_query_engine_simd.rs) · [`tests/tier3/p043_columnar_query_engine_simd.rs`](../tests/tier3/p043_columnar_query_engine_simd.rs) · [`solutions/tier3/p043_columnar_query_engine_simd.rs`](../solutions/tier3/p043_columnar_query_engine_simd.rs)

### Exercises

1. Add a dictionary-encoded string column (`dict: Vec<String>`, `codes: Vec<u32>`) and filter directly on integer codes.
2. Benchmark branchy vs. branchless `masked_sum` across low, medium, and high selectivity ratios.
3. Implement late materialization: filter multiple predicate columns using packed `u64` bitmasks before touching payload columns.
4. Parallelize morsel-sized chunks (e.g., 64K rows) with `rayon` and merge per-thread group accumulators.

### Progressive Hints

<details><summary>Hint 1</summary>

Process `values` and `mask` with `chunks_exact(8)` into an 8-element aligned accumulator array, then handle `remainder()` separately.

</details>
<details><summary>Hint 2</summary>

Replace `if mask[i] { acc += values[i]; }` with branchless `acc += values[i] * (mask[i] as u8 as f64)`.

</details>
<details><summary>Hint 3</summary>

Pre-allocate `vec![0.0; num_groups]` for bounded group-by aggregation so updates are single indexed additions.

</details>

### References

- DuckDB Execution Format & Vectorized Processing Papers
- Rust `std::simd` / `wide` crate documentation
- Boncz et al. — MonetDB/X100: Hyper-Pipelining Query Execution

**Try it:** `./catalogue/project_grader/pgrade init --project 43 && ./catalogue/project_grader/pgrade grade --project 43`

---

<a id="p044-async-embedded-firmware-no-std"></a>

## 44 — Async Embedded Firmware (#![no_std] Hardware)

**ID:** `p044_async_embedded_firmware_no_std` | **Primary Stack:** `embassy, embedded-hal, probe-rs` | **Time Budget:** `1000 ms`

Write real-time firmware for RP2040, STM32, ESP32, or QEMU Cortex-M driving sensors, PWM/UART, and interrupts with zero heap allocation.

- **Core Concepts:** #![no_std] / #![no_main], heapless collections, interrupt-driven async tasks, DMA ownership, and HAL typestates.
- **Stretch:** publish a mock-tested, hardware- agnostic I2C sensor driver.
- **Architecture:** Provides a zero-heap-allocation, const-generic circular queue (`RingBuffer<T, N>`) backed by fixed stack/static arrays, keeping all indexing modular and safe for interrupt/producer-consumer boundaries, paired with a zero-allocation `moving_average` reader.
- **Starter / Tests / Reference:** [`templates/tier3/p044_async_embedded_firmware_no_std.rs`](../templates/tier3/p044_async_embedded_firmware_no_std.rs) · [`tests/tier3/p044_async_embedded_firmware_no_std.rs`](../tests/tier3/p044_async_embedded_firmware_no_std.rs) · [`solutions/tier3/p044_async_embedded_firmware_no_std.rs`](../solutions/tier3/p044_async_embedded_firmware_no_std.rs)

### Exercises

1. Convert `RingBuffer` to a lock-free SPSC ring buffer using `AtomicUsize` indices and `Ordering::Acquire`/`Release`.
2. Remove the `Copy + Default` bound by storing `[MaybeUninit<T>; N]` and implementing `Drop` safely.
3. Add an embedded-hal-style typestate UART/I2C mock driver with compile-time pin-mode transitions.
4. Run the ring buffer inside a `#![no_std]` crate targeting `thumbv7em-none-eabihf` under QEMU.

### Progressive Hints

<details><summary>Hint 1</summary>

Track `head`, `tail`, and `len` separately so you can distinguish full (`len == N`) from empty (`len == 0`) without sacrificing a slot.

</details>
<details><summary>Hint 2</summary>

Advance `tail` on `push` and `head` on `pop` using `(idx + 1) % N`, returning `Err(item)` if full to avoid silently dropping data.

</details>
<details><summary>Hint 3</summary>

In `moving_average`, iterate `0..buf.len` and index `buf.buf[(buf.head + i) % N]` so wrapped buffers yield the exact mean.

</details>

### References

- The Embedded Rust Book (https://docs.rust-embedded.org/book/)
- heapless crate design (`heapless::spsc::Queue`)
- Embassy async embedded framework (https://embassy.dev/)

**Try it:** `./catalogue/project_grader/pgrade init --project 44 && ./catalogue/project_grader/pgrade grade --project 44`

---

<a id="p045-constant-time-cryptography-minimal"></a>

## 45 — Constant-Time Cryptography & Minimal TLS 1.3

**ID:** `p045_constant_time_cryptography_minimal` | **Primary Stack:** `subtle, zeroize, proptest, cargo-fuzz` | **Time Budget:** `1000 ms`

Implement SHA-256, HKDF, and ChaCha20-Poly1305, then wire them into a minimal educational TLS 1.3 client handshake.

- **Core Concepts:** Branchless constant-time ops, scrubbing secrets on Drop, panic-free record parsing, and strict state machines.
- **Stretch:** fuzz the parser and verify RFC 8448 test vectors.
- **Architecture:** Combines branchless constant-time primitives (`ct_eq`, `ct_select` guarded with `std::hint::black_box`) with a faithful pure-Rust FIPS 180-4 SHA-256 compression function, RFC 2104 HMAC-SHA256, and RFC 5869 HKDF extract/expand key derivation.
- **Starter / Tests / Reference:** [`templates/tier3/p045_constant_time_cryptography_minimal.rs`](../templates/tier3/p045_constant_time_cryptography_minimal.rs) · [`tests/tier3/p045_constant_time_cryptography_minimal.rs`](../tests/tier3/p045_constant_time_cryptography_minimal.rs) · [`solutions/tier3/p045_constant_time_cryptography_minimal.rs`](../solutions/tier3/p045_constant_time_cryptography_minimal.rs)

### Exercises

1. Add a `SecretBytes` wrapper that overwrites its buffer with volatile zero writes in `Drop`.
2. Implement ChaCha20 quarter-round stream encryption and verify against RFC 8439 test vectors.
3. Add RFC 5869 Test Cases 2 and 3 (long inputs and empty salt/info) to the test suite.
4. Wire HKDF-Expand-Label into the TLS 1.3 key schedule and verify against RFC 8448 vectors.

### Progressive Hints

<details><summary>Hint 1</summary>

In `ct_eq`, accumulate `diff |= x ^ y` across every byte pair without early returns, then compare `black_box(diff) == 0`.

</details>
<details><summary>Hint 2</summary>

For `ct_select`, construct an all-ones or all-zeros mask via `0_u8.wrapping_sub(choice as u8)` and blend `(a & mask) | (b & !mask)`.

</details>
<details><summary>Hint 3</summary>

In `hkdf_expand`, feed `T(i-1) || info || i` into HMAC-SHA256 using an owned `[u8; 32]` previous block so iteration stays borrow-clean.

</details>

### References

- FIPS 180-4 — Secure Hash Standard (SHA-256)
- RFC 5869 — HMAC-based Extract-and-Expand Key Derivation Function (HKDF)
- RFC 8446 — The Transport Layer Security (TLS) Protocol Version 1.3

**Try it:** `./catalogue/project_grader/pgrade init --project 45 && ./catalogue/project_grader/pgrade grade --project 45`

---

<a id="p046-distributed-message-broker-mini"></a>

## 46 — Distributed Message Broker (Mini-Kafka)

**ID:** `p046_distributed_message_broker_mini` | **Primary Stack:** `tokio, bytes, crc32fast` | **Time Budget:** `1000 ms`

Build a partitioned, append-only commit-log broker with consumer groups, offset commits, and zero- copy disk-to-socket streaming.

- **Core Concepts:** Segmented log files with sparse offset indexes, batch compression, backpressure, and OS zero-copy I/O.
- **Stretch:** add leader-follower partition replication and log compaction.
- **Architecture:** Models a Kafka-style segmented append-only commit log. Records are framed with offset, length, and an FNV-1a checksum; new segments roll automatically past `max_segment_bytes`; a sparse index records every `index_stride`th offset so reads binary-search the segment and index before scanning a short tail.
- **Starter / Tests / Reference:** [`templates/tier3/p046_distributed_message_broker_mini.rs`](../templates/tier3/p046_distributed_message_broker_mini.rs) · [`tests/tier3/p046_distributed_message_broker_mini.rs`](../tests/tier3/p046_distributed_message_broker_mini.rs) · [`solutions/tier3/p046_distributed_message_broker_mini.rs`](../solutions/tier3/p046_distributed_message_broker_mini.rs)

### Exercises

1. Replace the in-memory `Vec<u8>` segments with `std::fs::File` append/seek and add a crash-recovery tail scanner.
2. Upgrade the checksum from FNV-1a to CRC32C and add a test that flips a payload bit to prove corruption rejection.
3. Implement consumer-group offset commits stored in an internal compacted `__consumer_offsets` topic.
4. Add key-based log compaction that retains only the latest record per message key.

### Progressive Hints

<details><summary>Hint 1</summary>

Roll to a new `LogSegment` with `base_offset = self.next_offset` when the active segment is non-empty and adding the record exceeds `max_segment_bytes`.

</details>
<details><summary>Hint 2</summary>

On `read(offset)`, use `binary_search_by_key` first on `segments` (`base_offset`) and then on `seg.index` (`offset`) to jump directly near the target record.

</details>
<details><summary>Hint 3</summary>

Always verify the stored checksum before returning the payload slice so torn or corrupted writes return `None`.

</details>

### References

- Apache Kafka Design Documentation — Storage Internals
- Jay Kreps — The Log: What Every Software Engineer Should Know
- Designing Data-Intensive Applications, Chapter 11

**Try it:** `./catalogue/project_grader/pgrade init --project 46 && ./catalogue/project_grader/pgrade grade --project 46`

---

<a id="p047-time-series-database-tsdb"></a>

## 47 — Time-Series Database (TSDB)

**ID:** `p047_time_series_database_tsdb` | **Primary Stack:** `std::fs, rayon` | **Time Budget:** `1000 ms`

Ingest high-frequency metrics and compress timestamps and floats using Gorilla delta-of-delta and XOR bit-packing.

- **Core Concepts:** Bit-packed chunk encoders, time-partitioned storage blocks, tag inverted indexes, and retention-policy eviction.
- **Stretch:** add a PromQL-style aggregation engine supporting downsampling rollups.
- **Architecture:** Implements Facebook Gorilla's bit-packed delta-of-delta timestamp compression using custom MSB-first `BitWriter` and `BitReader` streams. Regular intervals collapse to a single `0` bit per sample, while irregular jumps select progressively wider biased buckets (`7`, `9`, `12`, or `64` bits).
- **Starter / Tests / Reference:** [`templates/tier3/p047_time_series_database_tsdb.rs`](../templates/tier3/p047_time_series_database_tsdb.rs) · [`tests/tier3/p047_time_series_database_tsdb.rs`](../tests/tier3/p047_time_series_database_tsdb.rs) · [`solutions/tier3/p047_time_series_database_tsdb.rs`](../solutions/tier3/p047_time_series_database_tsdb.rs)

### Exercises

1. Add Gorilla XOR floating-point value compression tracking leading and trailing zero counts.
2. Measure compression ratio (bits per sample) on real 1s-interval telemetry with ±2s jitter.
3. Partition chunks by 2-hour windows and add an inverted tag index mapping `(key, value)` to series IDs.
4. Implement retention-policy eviction that drops expired blocks while keeping active chunks writable.

### Progressive Hints

<details><summary>Hint 1</summary>

Store `t0` raw (64 bits) and `delta1 = t1 - t0` raw (64 bits); for each subsequent timestamp encode `dod = delta - prev_delta`.

</details>
<details><summary>Hint 2</summary>

Use biased unsigned offsets when writing bucketed delta-of-deltas (`dod + 63`, `dod + 255`, `dod + 2047`) and subtract the same bias on decode.

</details>
<details><summary>Hint 3</summary>

Use `wrapping_add` / `wrapping_sub` so edge-case signed deltas never trigger debug overflow panics.

</details>

### References

- Pelkonen et al. — Gorilla: A Fast, Scalable, In-Memory Time Series Database (VLDB 2015)
- Prometheus TSDB Storage Format Documentation
- VictoriaMetrics Blog — Compression in Time Series Databases

**Try it:** `./catalogue/project_grader/pgrade init --project 47 && ./catalogue/project_grader/pgrade grade --project 47`

---

<a id="p048-physically-based-pbr-monte-carlo"></a>

## 48 — Physically Based (PBR) Monte Carlo Path Tracer

**ID:** `p048_physically_based_pbr_monte_carlo` | **Primary Stack:** `glam, rayon, exr` | **Time Budget:** `1000 ms`

Upgrade a basic ray tracer to full global illumination with microfacet GGX BRDFs, HDR environment maps, and Multiple Importance Sampling.

- **Core Concepts:** SIMD ray-box intersection, Surface Area Heuristic (SAH) BVH construction, and progressive tile-based rendering.
- **Stretch:** add volumetric fog participating media and spectral dispersion.
- **Architecture:** Contains the core mathematical kernels of a microfacet path tracer: slab-method ray-AABB intersection with safe parallel-ray handling, Schlick Fresnel reflectance, Trowbridge-Reitz GGX normal distribution, and Smith separable GGX shadowing-masking.
- **Starter / Tests / Reference:** [`templates/tier3/p048_physically_based_pbr_monte_carlo.rs`](../templates/tier3/p048_physically_based_pbr_monte_carlo.rs) · [`tests/tier3/p048_physically_based_pbr_monte_carlo.rs`](../tests/tier3/p048_physically_based_pbr_monte_carlo.rs) · [`solutions/tier3/p048_physically_based_pbr_monte_carlo.rs`](../solutions/tier3/p048_physically_based_pbr_monte_carlo.rs)

### Exercises

1. Combine `distribution_ggx`, `geometry_smith_ggx`, and `fresnel_schlick` into a full Cook-Torrance specular BRDF evaluator.
2. Build a BVH tree using the Surface Area Heuristic (SAH) and accelerate scene ray queries.
3. Add cosine-weighted hemisphere and GGX importance sampling with Multiple Importance Sampling (MIS).
4. Write a progressive tile-based renderer that outputs an HDR image (PPM or OpenEXR).

### Progressive Hints

<details><summary>Hint 1</summary>

For each axis in `ray_aabb_intersect`, if `dir.abs() < 1e-12`, reject immediately when the origin lies outside `[bmin, bmax]`; otherwise swap `t0`/`t1` when `inv < 0`.

</details>
<details><summary>Hint 2</summary>

Clamp `cos_theta` to `[0, 1]` in `fresnel_schlick` so grazing-angle rounding never produces negative or >1 reflectance.

</details>
<details><summary>Hint 3</summary>

Guard denominators with `.max(1e-12)` in `distribution_ggx` and `geometry_schlick_ggx` to avoid NaNs at zero roughness or perpendicular views.

</details>

### References

- Physically Based Rendering: From Theory to Implementation (pbr-book.org)
- Brian Karis — Real Shading in Unreal Engine 4 (SIGGRAPH 2013)
- Trowbridge & Reitz (1975) — Average irregularity representation of a roughened surface

**Try it:** `./catalogue/project_grader/pgrade init --project 48 && ./catalogue/project_grader/pgrade grade --project 48`

---

<a id="p049-zero-copy-binary-serialization"></a>

## 49 — Zero-Copy Binary Serialization Framework (Mini-rkyv)

**ID:** `p049_zero_copy_binary_serialization` | **Primary Stack:** `std, syn, quote` | **Time Budget:** `1000 ms`

Create a serialization format where archived structs can be read directly from a byte buffer without deserializing or allocating.

- **Core Concepts:** Relative pointers, strict alignment checks, byte-level validation passes, and companion # [derive] proc-macros.
- **Stretch:** fuzz the validator with cargo-fuzz to prove untrusted bytes never cause UB.
- **Architecture:** Demonstrates rkyv-style zero-copy archiving: records are emitted into an 8-byte-aligned buffer with a fixed 16-byte header storing a signed relative offset from the offset field to the payload bytes. The reader validates buffer alignment, header length, checked offset bounds, and UTF-8 before returning a lifetime-tied `&'a str` without allocating.
- **Starter / Tests / Reference:** [`templates/tier3/p049_zero_copy_binary_serialization.rs`](../templates/tier3/p049_zero_copy_binary_serialization.rs) · [`tests/tier3/p049_zero_copy_binary_serialization.rs`](../tests/tier3/p049_zero_copy_binary_serialization.rs) · [`solutions/tier3/p049_zero_copy_binary_serialization.rs`](../solutions/tier3/p049_zero_copy_binary_serialization.rs)

### Exercises

1. Extend the format with a zero-copy `ArchivedSlice<'a, u32>` validating element alignment (`addr % 4 == 0`).
2. Add an `ArchivedMap` or nested `ArchivedRecord` referencing another relative offset further in the buffer.
3. Write a `cargo-fuzz` harness feeding arbitrary byte slices into `read_record_zero_copy` to verify panic-freedom.
4. Create a companion proc-macro crate deriving zero-copy readers for plain `#[repr(C)]` structs.

### Progressive Hints

<details><summary>Hint 1</summary>

Compute `rel_offset` as `(payload_start - REL_FIELD_POS) as i32` so the header remains relocatable inside larger buffers.

</details>
<details><summary>Hint 2</summary>

Pad the output vector to a multiple of 8 bytes using `(total_unpadded + 7) & !7`.

</details>
<details><summary>Hint 3</summary>

Always use `checked_add` when resolving `REL_FIELD_POS + rel_offset` and `start + len` so malicious offsets cannot wrap around.

</details>

### References

- rkyv Architecture Book (https://rkyv.org/)
- FlatBuffers Internals — Relative Offsets
- Rust Reference — Type Layout and Alignment

**Try it:** `./catalogue/project_grader/pgrade init --project 49 && ./catalogue/project_grader/pgrade grade --project 49`

---

<a id="p050-vector-database-hnsw-nearest"></a>

## 50 — Vector Database & HNSW Nearest-Neighbor Index

**ID:** `p050_vector_database_hnsw_nearest` | **Primary Stack:** `wide, rayon, memmap2` | **Time Budget:** `1000 ms`

Store high-dimensional embeddings and run sub-millisecond approximate nearest-neighbor (ANN) queries using Hierarchical Navigable Small World graphs.

- **Core Concepts:** SIMD-accelerated cosine/L2 distance kernels, memory-mapped vector pages, and quantized (int8/binary) vector compression.
- **Stretch:** combine HNSW search with pre-filtered metadata bitmaps.
- **Architecture:** Implements vector distance kernels (`cosine_similarity`, `l2_distance_sq`), single-layer greedy descent (`greedy_search_layer`), and an HNSW-style beam search (`search_top_k`) maintaining a visited set, active candidate frontier, and bounded `ef` result pool.
- **Starter / Tests / Reference:** [`templates/tier3/p050_vector_database_hnsw_nearest.rs`](../templates/tier3/p050_vector_database_hnsw_nearest.rs) · [`tests/tier3/p050_vector_database_hnsw_nearest.rs`](../tests/tier3/p050_vector_database_hnsw_nearest.rs) · [`solutions/tier3/p050_vector_database_hnsw_nearest.rs`](../solutions/tier3/p050_vector_database_hnsw_nearest.rs)

### Exercises

1. Add multi-layer HNSW construction with exponential level assignment and heuristic neighbor pruning.
2. Replace `Vec::sort_by` candidate pops with `BinaryHeap` max/min heaps using a `TotalOrd` wrapper.
3. Implement scalar int8 quantization for embeddings and compare recall@10 against `f32` search.
4. Add metadata pre-filtering using a `Vec<u64>` bitset during graph traversal.

### Progressive Hints

<details><summary>Hint 1</summary>

Guard `cosine_similarity` against zero-norm vectors by returning `0.0` instead of `NaN`.

</details>
<details><summary>Hint 2</summary>

In `greedy_search_layer`, only move when a neighbor has strictly greater similarity than the current best, preventing cycles on plateaus.

</details>
<details><summary>Hint 3</summary>

In `search_top_k`, stop expanding once the best remaining candidate is worse than the `ef`-th best result already found, then sort descending and truncate to `k`.

</details>

### References

- Malkov & Yashunin — Efficient and Robust Approximate Nearest Neighbor Search Using HNSW (2018)
- Qdrant Internals — HNSW Indexing
- hnswlib reference implementation

**Try it:** `./catalogue/project_grader/pgrade init --project 50 && ./catalogue/project_grader/pgrade grade --project 50`

---

<a id="p051-tensor-autograd-engine-neural"></a>

## 51 — Tensor Autograd Engine & Neural Network Runtime

**ID:** `p051_tensor_autograd_engine_neural` | **Primary Stack:** `rayon, wide` | **Time Budget:** `1000 ms`

Build an N-dimensional strided tensor library with reverse-mode automatic differentiation capable of training an MLP or small transformer.

- **Core Concepts:** Strided view broadcasting without copies, tape-based computation graphs, cache-blocked GEMM, and SIMD kernels.
- **Stretch:** offload matrix multiplication to a wgpu compute shader backend.
- **Architecture:** Pairs a row-major 2D `Matrix` multiplier using cache-friendly `i-k-j` loop order with a tape-based reverse-mode automatic differentiation engine (`Tape`) that records primitive ops (`Leaf`, `Add`, `Mul`, `Relu`) in topological order and propagates adjoints backward.
- **Starter / Tests / Reference:** [`templates/tier3/p051_tensor_autograd_engine_neural.rs`](../templates/tier3/p051_tensor_autograd_engine_neural.rs) · [`tests/tier3/p051_tensor_autograd_engine_neural.rs`](../tests/tier3/p051_tensor_autograd_engine_neural.rs) · [`solutions/tier3/p051_tensor_autograd_engine_neural.rs`](../solutions/tier3/p051_tensor_autograd_engine_neural.rs)

### Exercises

1. Verify `Tape::backward` automatically against centered finite differences `(f(x+h) - f(x-h)) / (2h)`.
2. Add `exp`, `log`, and `div` ops and train a small XOR MLP using SGD on `Tape`.
3. Lift `Tape` from scalar `f64` nodes to `Matrix` nodes with matmul and bias-broadcast backward rules.
4. Add cache blocking (tiling) to `matmul` and benchmark on 512×512 matrices.

### Progressive Hints

<details><summary>Hint 1</summary>

In `matmul`, hoist `a[i, k]` out of the inner `j` loop so both `b[k, j]` and `out[i, j]` stride sequentially through memory.

</details>
<details><summary>Hint 2</summary>

Because every node in `Tape` only references earlier indices, iterating `(0..=loss).rev()` is guaranteed to visit consumers before inputs.

</details>
<details><summary>Hint 3</summary>

Use `+=` (never `=`) when accumulating gradients into input slots so shared variables (like `x * x`) sum all incoming paths.

</details>

### References

- Andrej Karpathy — micrograd
- Baydin et al. — Automatic Differentiation in Machine Learning: a Survey
- BLIS / Matrix Multiplication Cache Blocking Notes

**Try it:** `./catalogue/project_grader/pgrade init --project 51 && ./catalogue/project_grader/pgrade grade --project 51`

---

<a id="p052-ssh-client-server-implementation"></a>

## 52 — SSH Client & Server Implementation

**ID:** `p052_ssh_client_server_implementation` | **Primary Stack:** `tokio, ring / RustCrypto` | **Time Budget:** `1000 ms`

Implement the SSH-2 transport layer, Diffie-Hellman key exchange, public-key authentication, and multiplexed interactive PTY channels.

- **Core Concepts:** Binary packet encryption/MAC framing, async channel multiplexing, and Unix pseudoterminal (PTY) integration.
- **Stretch:** add local/remote TCP port forwarding and SFTP file transfer.
- **Architecture:** Implements RFC 4253 Section 6 binary packet framing: a 4-byte big-endian `packet_length`, 1-byte `padding_length`, payload, deterministic padding aligned to `max(block_size, 8)` with at least 4 padding bytes, and a sequence-number-bound MAC verified in constant time.
- **Starter / Tests / Reference:** [`templates/tier3/p052_ssh_client_server_implementation.rs`](../templates/tier3/p052_ssh_client_server_implementation.rs) · [`tests/tier3/p052_ssh_client_server_implementation.rs`](../tests/tier3/p052_ssh_client_server_implementation.rs) · [`solutions/tier3/p052_ssh_client_server_implementation.rs`](../solutions/tier3/p052_ssh_client_server_implementation.rs)

### Exercises

1. Swap the FNV-1a tag for HMAC-SHA256 (reusing Project 45) to match real cryptographic MAC strength.
2. Implement SSH `SSH_MSG_KEXINIT` and `SSH_MSG_NEWKEYS` message parsing on top of `decode_packet`.
3. Add CSPRNG random padding bytes and verify that length checks are safe against untrusted oversized packets.
4. Build a minimal async multiplexed channel table (`SSH_MSG_CHANNEL_DATA` / window adjust) over `tokio::net::TcpStream`.

### Progressive Hints

<details><summary>Hint 1</summary>

Remember that `packet_length` counts `padding_length` (1) + `payload` + `padding`, NOT the 4-byte length prefix itself or the MAC.

</details>
<details><summary>Hint 2</summary>

Ensure `(4 + 1 + payload.len() + pad_len) % align == 0` AND `pad_len >= 4` by adding `align` if the initial remainder leaves fewer than 4 bytes.

</details>
<details><summary>Hint 3</summary>

On decode, verify alignment and the MAC tag over `(key || seq || frame_without_mac)` using a constant-time comparison before trusting `pad_len`.

</details>

### References

- RFC 4253 — The Secure Shell (SSH) Transport Layer Protocol, Section 6
- RFC 4254 — The Secure Shell (SSH) Connection Protocol
- OpenSSH Protocol Extensions (PROTOCOL)

**Try it:** `./catalogue/project_grader/pgrade init --project 52 && ./catalogue/project_grader/pgrade grade --project 52`

---

<a id="p053-recursive-dns-resolver"></a>

## 53 — Recursive DNS Resolver & Authoritative Server

**ID:** `p053_recursive_dns_resolver` | **Primary Stack:** `tokio, bytes` | **Time Budget:** `1000 ms`

Parse and serialize DNS wire packets (including label compression pointers), resolve queries recursively from root servers, and cache by TTL.

- **Core Concepts:** Cycle-safe pointer decompression on untrusted packets, UDP/TCP fallback, and concurrent expiring caches.
- **Stretch:** implement DNS-over-HTTPS (DoH) and DNSSEC signature chain verification.
- **Architecture:** Encodes dotted domain names into RFC 1035 length-prefixed labels and parses untrusted wire packets with full compression pointer support (`0xC0` tag). Tracks both a `HashSet` of visited byte offsets and a jump cap to guarantee cycle-freedom and bounded work, while preserving the return offset immediately after the first pointer.
- **Starter / Tests / Reference:** [`templates/tier3/p053_recursive_dns_resolver.rs`](../templates/tier3/p053_recursive_dns_resolver.rs) · [`tests/tier3/p053_recursive_dns_resolver.rs`](../tests/tier3/p053_recursive_dns_resolver.rs) · [`solutions/tier3/p053_recursive_dns_resolver.rs`](../solutions/tier3/p053_recursive_dns_resolver.rs)

### Exercises

1. Add full 12-byte DNS header and Question/Resource Record (`A`, `AAAA`, `NS`, `CNAME`) parsers.
2. Build a UDP DNS server with automatic TCP fallback when the `TC` (truncated) flag is set.
3. Add a TTL-aware in-memory response cache that decrements TTLs on cache hits.
4. Implement iterative resolution starting from the root nameserver hints.

### Progressive Hints

<details><summary>Hint 1</summary>

Reject labels longer than 63 bytes during encoding, and reject reserved length prefixes where `(len & 0xC0)` is neither `0x00` nor `0xC0`.

</details>
<details><summary>Hint 2</summary>

Save `next_offset = Some(pos + 2)` only on the first compression jump so subsequent chained jumps do not overwrite the caller's stream cursor.

</details>
<details><summary>Hint 3</summary>

Check both `visited.insert(pos)` (catches direct and mutual cycles) and `jumps > MAX_JUMPS` (bounds long pointer chains).

</details>

### References

- RFC 1035 — Domain Names - Implementation and Specification, Section 4.1.4
- Emil Hernvall — Building a DNS Server in Rust
- RFC 8484 — DNS Queries over HTTPS (DoH)

**Try it:** `./catalogue/project_grader/pgrade init --project 53 && ./catalogue/project_grader/pgrade grade --project 53`

---

<a id="p054-static-analysis-linter-auto"></a>

## 54 — Static Analysis Linter & Auto-Formatter

**ID:** `p054_static_analysis_linter_auto` | **Primary Stack:** `std, miette` | **Time Budget:** `1000 ms`

Build a developer tool that parses a language into a lossless syntax tree, detects anti-patterns with auto-fixes, and formats code cleanly.

- **Core Concepts:** Trivia-preserving CSTs, visitor traits, Wadler-Lindig pretty-printing algebra, and rich terminal error spans.
- **Stretch:** support parallel workspace linting with configurable rule severity.
- **Architecture:** Implements the classic Wadler-Lindig document pretty-printing algebra (`Doc`) using an explicit work stack instead of recursion. Each `Group` speculatively attempts `Mode::Flat`, calling `fits(remaining_width, &stack)` and falling back to `Mode::Break` with accumulated indentation when the flat layout overflows.
- **Starter / Tests / Reference:** [`templates/tier3/p054_static_analysis_linter_auto.rs`](../templates/tier3/p054_static_analysis_linter_auto.rs) · [`tests/tier3/p054_static_analysis_linter_auto.rs`](../tests/tier3/p054_static_analysis_linter_auto.rs) · [`solutions/tier3/p054_static_analysis_linter_auto.rs`](../solutions/tier3/p054_static_analysis_linter_auto.rs)

### Exercises

1. Add a `Doc::FlatAlt(Doc, Doc)` node so trailing commas appear only when a group breaks across lines.
2. Build a small expression parser producing a trivia-preserving CST and format it through `Doc`.
3. Add a lint rule visitor that emits source-span diagnostics and auto-fix text edits.
4. Memoize or short-circuit `Group` flatness checks to guarantee linear rendering time on deeply nested ASTs.

### Progressive Hints

<details><summary>Hint 1</summary>

Push `Concat(a, b)` children onto the stack in reverse order (`b` first, then `a`) so popping visits `a` before `b`.

</details>
<details><summary>Hint 2</summary>

`fits` returns `true` as soon as it encounters a `Line` in `Break` mode or a `HardLine`, because the rest of the line is unaffected.

</details>
<details><summary>Hint 3</summary>

Track the current output column `col` (resetting to `indent` after every newline) and pass `width as isize - col as isize` to `fits`.

</details>

### References

- Philip Wadler — A Prettier Printer (2003)
- Christian Lindig — Strictly Pretty (2000)
- rowan / rust-analyzer Syntax Tree Architecture

**Try it:** `./catalogue/project_grader/pgrade init --project 54 && ./catalogue/project_grader/pgrade grade --project 54`

---

<a id="p055-zero-dependency-llm-inference"></a>

## 55 — Zero-Dependency LLM Inference Engine (GGUF)

**ID:** `p055_zero_dependency_llm_inference` | **Primary Stack:** `memmap2, wide, rayon` | **Time Budget:** `1000 ms`

Load quantized GGUF transformer weights via mmap, implement RoPE, RMSNorm, KV-cache paging, and run local token generation.

- **Core Concepts:** On-the-fly 4-bit/8-bit dequantization, SIMD dot-product kernels, memory-bandwidth optimization, and BPE tokenization.
- **Stretch:** accelerate matrix-vector multiplies using wgpu compute shaders.
- **Architecture:** Implements the core quantization and normalization primitives of a GGUF-style inference engine: symmetric 32-element `Q8_0` block quantization/dequantization, RMSNorm layer scaling, and on-the-fly `matvec_q8_0` multiplying quantized weight rows directly against `f32` activations without unpacking the matrix.
- **Starter / Tests / Reference:** [`templates/tier3/p055_zero_dependency_llm_inference.rs`](../templates/tier3/p055_zero_dependency_llm_inference.rs) · [`tests/tier3/p055_zero_dependency_llm_inference.rs`](../tests/tier3/p055_zero_dependency_llm_inference.rs) · [`solutions/tier3/p055_zero_dependency_llm_inference.rs`](../solutions/tier3/p055_zero_dependency_llm_inference.rs)

### Exercises

1. Quantize the activation vector `x` to `Q8_0` as well and compute the block inner product using pure integer `i32` accumulation.
2. Implement Rotary Positional Embeddings (RoPE) for attention query/key vectors.
3. Add a `Q4_0` 4-bit block packer storing two signed nibbles per byte with an `f16`-style scale.
4. Parse a real GGUF header (magic, version, tensor metadata table) via `std::fs::File`.

### Progressive Hints

<details><summary>Hint 1</summary>

For each 32-element chunk, compute `max_abs`, set `scale = max_abs / 127.0`, and round each element clamped to `[-127, 127]` (handling all-zero blocks without dividing by zero).

</details>
<details><summary>Hint 2</summary>

In `matvec_q8_0`, multiply the inner integer-to-float dot sum by `block.scale` once per 32-element block rather than per weight.

</details>
<details><summary>Hint 3</summary>

In `rms_norm`, compute `inv_rms = 1.0 / (mean_sq + eps).sqrt()` once and scale each element by `inv_rms * weight[i]`.

</details>

### References

- llama.cpp / GGML Quantization Formats (Q8_0, Q4_0)
- Zhang & Sennrich — Root Mean Square Layer Normalization (RMSNorm, 2019)
- Andrej Karpathy — llama2.c

**Try it:** `./catalogue/project_grader/pgrade init --project 55 && ./catalogue/project_grader/pgrade grade --project 55`

---

<a id="p056-low-latency-limit-order-book"></a>

## 56 — Low-Latency Limit Order Book & Matching Engine

**ID:** `p056_low_latency_limit_order_book` | **Primary Stack:** `std, criterion` | **Time Budget:** `1000 ms`

Implement a price-time priority financial matching engine with zero heap allocations on the hot path and nanosecond tail-latency tracking.

- **Core Concepts:** Pre-allocated slab pools, intrusive/flat price levels, cache-line alignment, and binary FIX/SBE wire framing.
- **Stretch:** profile p99.9 latency under 1M orders/sec with hardware performance counters.
- **Architecture:** Implements a deterministic price-time priority matching engine using sorted `BTreeMap<u64, VecDeque<Order>>` books for bids and asks. Incoming orders sweep opposite best prices (`asks.keys().next()` for bids, `bids.keys().next_back()` for asks), draining FIFO queues at each level, emitting `Fill` records, resting any remainder, and removing empty levels.
- **Starter / Tests / Reference:** [`templates/tier3/p056_low_latency_limit_order_book.rs`](../templates/tier3/p056_low_latency_limit_order_book.rs) · [`tests/tier3/p056_low_latency_limit_order_book.rs`](../tests/tier3/p056_low_latency_limit_order_book.rs) · [`solutions/tier3/p056_low_latency_limit_order_book.rs`](../solutions/tier3/p056_low_latency_limit_order_book.rs)

### Exercises

1. Add an `order_id -> (Side, price)` index so `cancel` avoids scanning unrelated price levels.
2. Support Market, IOC (Immediate-or-Cancel), and FOK (Fill-or-Kill) order types.
3. Replace `VecDeque` heap allocations with a pre-allocated slab arena and intrusive doubly-linked list nodes.
4. Add a latency histogram (HDR-style buckets) measuring p50, p99, and p99.9 submit latency over 1M synthetic orders.

### Progressive Hints

<details><summary>Hint 1</summary>

Always execute fills at `maker.price`, never `taker.price`, and pop the front maker only when its remaining quantity reaches zero.

</details>
<details><summary>Hint 2</summary>

Remove a price level immediately once its `VecDeque` becomes empty so `best_bid()` and `best_ask()` stay O(log P) exact.

</details>
<details><summary>Hint 3</summary>

Guard `submit` against `qty == 0` so zero-sized ghost orders never rest on the book.

</details>

### References

- WK Selph — How to Build a Fast Limit Order Book
- Nasdaq ITCH / OUCH Protocol Specifications
- LMAX Disruptor Mechanical Sympathy Notes

**Try it:** `./catalogue/project_grader/pgrade init --project 56 && ./catalogue/project_grader/pgrade grade --project 56`

---

<a id="p057-userspace-vpn-tunnel-wireguard"></a>

## 57 — Userspace VPN Tunnel (WireGuard-Style)

**ID:** `p057_userspace_vpn_tunnel_wireguard` | **Primary Stack:** `tun-tap, tokio, ring` | **Time Budget:** `1000 ms`

Route encrypted IP packets across a virtual TUN interface using a Noise Protocol handshake, ChaCha20-Poly1305 AEAD, and UDP encapsulation.

- **Core Concepts:** Sliding replay-window bitmasks, key rotation timers, zero-copy packet buffers, and OS routing table integration.
- **Stretch:** tunnel real TCP/HTTP traffic between two Linux hosts.
- **Architecture:** Models WireGuard/IPsec anti-replay protection using a 64-bit sliding bitmap anchored at `max_seq`. The least-significant bit represents `max_seq`, bit `diff` represents `max_seq - diff`, sequences ahead shift or reset the window, sequences `>= 64` behind are rejected as stale, and already-set bits are rejected as duplicates.
- **Starter / Tests / Reference:** [`templates/tier3/p057_userspace_vpn_tunnel_wireguard.rs`](../templates/tier3/p057_userspace_vpn_tunnel_wireguard.rs) · [`tests/tier3/p057_userspace_vpn_tunnel_wireguard.rs`](../tests/tier3/p057_userspace_vpn_tunnel_wireguard.rs) · [`solutions/tier3/p057_userspace_vpn_tunnel_wireguard.rs`](../solutions/tier3/p057_userspace_vpn_tunnel_wireguard.rs)

### Exercises

1. Expand the replay window to 2048 bits using a `[u64; 32]` circular word array matching RFC 6479.
2. Pair `ReplayWindow` with an AEAD packet encrypt/decrypt stub rejecting replayed nonces before touching decrypt state.
3. Add a stateful key-rotation timer tracking `rekey_after_time` and `reject_after_messages` thresholds.
4. Write a property test checking arbitrary shuffled permutations never accept the same sequence number twice.

### Progressive Hints

<details><summary>Hint 1</summary>

Track an explicit `initialized: bool` flag so the very first packet can legally have sequence number `0` and still reject a duplicate `0`.

</details>
<details><summary>Hint 2</summary>

Never shift a `u64` by `>= 64` (panics in debug, wraps in release): branch explicitly on `diff >= 64` to reset `bitmap = 1`.

</details>
<details><summary>Hint 3</summary>

For in-window packets (`seq <= max_seq` and `diff < 64`), test `(bitmap & (1_u64 << diff)) != 0` before setting the bit.

</details>

### References

- RFC 6479 — IPsec Anti-Replay Algorithm without Bit Shifting
- WireGuard Whitepaper — Next Generation Kernel Network Tunnel (Donenfeld, 2017)
- Noise Protocol Framework Specification

**Try it:** `./catalogue/project_grader/pgrade init --project 57 && ./catalogue/project_grader/pgrade grade --project 57`

---

<a id="p058-graph-database-datalog-query"></a>

## 58 — Graph Database & Datalog Query Engine

**ID:** `p058_graph_database_datalog_query` | **Primary Stack:** `std, memmap2, rayon` | **Time Budget:** `1000 ms`

Store property graphs in Compressed Sparse Row (CSR) format and evaluate recursive path queries using semi-naive Datalog fixpoint iteration.

- **Core Concepts:** Cache-friendly CSR adjacency arrays, bitset frontiers for parallel BFS, and worst-case optimal join algorithms.
- **Stretch:** persist graph snapshots and run PageRank/Louvain community detection.
- **Architecture:** Stores directed graphs in cache-friendly Compressed Sparse Row (`row_ptr`, `col_idx`) format with sorted, deduplicated adjacency lists, and evaluates reachability (`reachable_from`) and transitive closure (`transitive_closure`) using semi-naive frontier expansion that only visits newly discovered delta nodes each iteration.
- **Starter / Tests / Reference:** [`templates/tier3/p058_graph_database_datalog_query.rs`](../templates/tier3/p058_graph_database_datalog_query.rs) · [`tests/tier3/p058_graph_database_datalog_query.rs`](../tests/tier3/p058_graph_database_datalog_query.rs) · [`solutions/tier3/p058_graph_database_datalog_query.rs`](../solutions/tier3/p058_graph_database_datalog_query.rs)

### Exercises

1. Store the `seen` frontier as a packed `Vec<u64>` bitset and measure speedup on dense graphs.
2. Implement bottom-up semi-naive evaluation for a general two-rule Datalog program (e.g., `same_generation(x, y)`).
3. Add triangle counting using sorted CSR neighbor-slice intersection (`merge join`).
4. Implement iterative PageRank over the CSR arrays and verify rank sum converges to `1.0`.

### Progressive Hints

<details><summary>Hint 1</summary>

Build `adj: Vec<Vec<usize>>` first, sort and dedup each row, then flatten into `col_idx` while pushing cumulative lengths into `row_ptr`.

</details>
<details><summary>Hint 2</summary>

Keep `row_ptr.len() == num_nodes + 1` so `neighbors(u)` is always a branch-free slice `&self.col_idx[row_ptr[u]..row_ptr[u + 1]]`.

</details>
<details><summary>Hint 3</summary>

In `reachable_from`, seed `frontier` with `graph.neighbors(start)` rather than `start` so cycles return `start` only when a non-empty cycle actually exists.

</details>

### References

- Compressed Sparse Row (CSR) Graph Representation
- Abiteboul, Hull & Vianu — Foundations of Databases (Semi-Naive Datalog Evaluation)
- McSherry et al. — Differential Dataflow

**Try it:** `./catalogue/project_grader/pgrade init --project 58 && ./catalogue/project_grader/pgrade grade --project 58`

---

<a id="p059-geospatial-r-tree-index-vector"></a>

## 59 — Geospatial R-Tree Index & Vector Tile Server

**ID:** `p059_geospatial_r_tree_index_vector` | **Primary Stack:** `tokio, bytes` | **Time Budget:** `1000 ms`

Index millions of geographic coordinates and polygons in an R*-Tree and serve Mapbox Vector Tiles (MVT) dynamically over HTTP.

- **Core Concepts:** Spatial bounding-box splitting, geodesic distance math, polygon clipping, and protobuf wire encoding.
- **Stretch:** render your live vector tiles in a browser map client.
- **Architecture:** Implements a 2D R-Tree spatial index over axis-aligned bounding boxes (`BBox`). Insertions choose the child requiring minimum bounding-box enlargement (breaking ties by smaller area); overflowing nodes (`> 4` entries) split along the wider axis sorted by box center; queries prune entire subtrees whenever `node_bbox.intersects(region)` is false.
- **Starter / Tests / Reference:** [`templates/tier3/p059_geospatial_r_tree_index_vector.rs`](../templates/tier3/p059_geospatial_r_tree_index_vector.rs) · [`tests/tier3/p059_geospatial_r_tree_index_vector.rs`](../tests/tier3/p059_geospatial_r_tree_index_vector.rs) · [`solutions/tier3/p059_geospatial_r_tree_index_vector.rs`](../solutions/tier3/p059_geospatial_r_tree_index_vector.rs)

### Exercises

1. Upgrade node splitting from center-sort median split to Guttman's quadratic split or R*-Tree overlap-minimizing split.
2. Implement k-nearest-neighbor (`k-NN`) search using a min-heap ordered by minimum distance from point to `BBox`.
3. Add Haversine great-circle distance calculation for geographic `(lon, lat)` queries.
4. Encode queried points and clipped polylines into Mapbox Vector Tile (MVT) protobuf wire format.

### Progressive Hints

<details><summary>Hint 1</summary>

Check overlap cleanly with `self.min_x <= other.max_x && self.max_x >= other.min_x && self.min_y <= other.max_y && self.max_y >= other.min_y`.

</details>
<details><summary>Hint 2</summary>

When a child splits during insertion, recompute the original child's MBR before pushing the sibling so parent bounding boxes stay tight.

</details>
<details><summary>Hint 3</summary>

If the root splits, wrap both the old root and new sibling inside a brand-new `Node::Internal` root to grow the tree height upward.

</details>

### References

- Antonin Guttman — R-Trees: A Dynamic Index Structure for Spatial Searching (SIGMOD 1984)
- Beckmann et al. — The R*-Tree: An Efficient and Robust Access Method (1990)
- Mapbox Vector Tile Specification 2.1

**Try it:** `./catalogue/project_grader/pgrade init --project 59 && ./catalogue/project_grader/pgrade grade --project 59`

---

<a id="p060-video-codec-mp4-container-demuxer"></a>

## 60 — Video Codec & MP4 Container Demuxer

**ID:** `p060_video_codec_mp4_container_demuxer` | **Primary Stack:** `std, wide` | **Time Budget:** `1000 ms`

Parse ISO BMFF (MP4) boxes, decode entropy-coded bitstreams, and implement a minimal intra/inter-frame video encoder with DCT and motion vectors.

- **Core Concepts:** Bit-exact reader/writer streams, YUV-to-RGB color conversion, SIMD 8 × 8 DCT transforms, and frame reference buffers.
- **Stretch:** play decoded frames in real time via a wgpu YUV shader.
- **Architecture:** Pairs an exact orthonormal 8-point 1D Type-II DCT and inverse Type-III DCT (the mathematical building block of JPEG/H.264/HEVC 8×8 separable transforms) with an ISO BMFF (MP4) top-level box parser supporting standard 32-bit sizes, 64-bit `largesize` (`size == 1`), and extend-to-EOF (`size == 0`) boxes.
- **Starter / Tests / Reference:** [`templates/tier3/p060_video_codec_mp4_container_demuxer.rs`](../templates/tier3/p060_video_codec_mp4_container_demuxer.rs) · [`tests/tier3/p060_video_codec_mp4_container_demuxer.rs`](../tests/tier3/p060_video_codec_mp4_container_demuxer.rs) · [`solutions/tier3/p060_video_codec_mp4_container_demuxer.rs`](../solutions/tier3/p060_video_codec_mp4_container_demuxer.rs)

### Exercises

1. Compose `dct_1d_8` across rows then columns to implement a separable 8×8 2D DCT and IDCT.
2. Add a quantization matrix + run-length zig-zag encoder and inspect reconstruction error vs. bitrate.
3. Recursively descend into container MP4 boxes (`moov`, `trak`, `mdia`, `minf`, `stbl`) to locate sample tables.
4. Add BT.601 YUV420-to-RGB conversion and output decoded frames as PPM images.

### Progressive Hints

<details><summary>Hint 1</summary>

Use `scale = 0.5 * FRAC_1_SQRT_2` for the DC coefficient (`k == 0`) and `scale = 0.5` for AC coefficients (`k > 0`) so DCT and IDCT are exact inverses.

</details>
<details><summary>Hint 2</summary>

In `parse_mp4_boxes`, check `total_size < header_len` to reject malformed boxes whose size does not even cover their own header.

</details>
<details><summary>Hint 3</summary>

Use `checked_add` and `usize::try_from` when advancing past 64-bit `largesize` boxes to avoid integer wraparound on untrusted inputs.

</details>

### References

- ISO/IEC 14496-12 — ISO Base Media File Format (ISOBMFF / MP4)
- Ahmed, Natarajan & Rao — Discrete Cosine Transform (1974)
- ITU-T T.81 (JPEG) 8×8 DCT Specification

**Try it:** `./catalogue/project_grader/pgrade init --project 60 && ./catalogue/project_grader/pgrade grade --project 60`

---
