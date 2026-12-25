# Tier 2 — Production Architecture, Async & Metaprogramming

Production backend, tooling, and engine engineering: binary persistence, async I/O, cyclic graphs via arenas, GPU pipelines, physics, and procedural macros.

> **Grader quick commands:** `./catalogue/project_grader/pgrade list --tier tier2` · `./catalogue/project_grader/pgrade init --tier tier2` · `./catalogue/project_grader/pgrade grade --tier tier2`

Back to [Master Catalogue Hub](../README.md) · [Hints](../HINTS.md) · [Exercises](../EXERCISES.md) · [References](../REFERENCES.md) · [Progress Tracker](../PROGRESS_TRACKER.md)

## Index

| Code | Project | Core Concepts | Stack | Files |
|---|---|---|---|---|
| `21` | [LSM-Tree Storage Engine (Mini-RocksDB)](#p021-lsm-tree-storage-engine-mini) | Crash-safe binary formats, checksums, multi-way merge iterators, and background compaction threads. | std::fs, bytes, crc32fast | [template](../templates/tier2/p021_lsm_tree_storage_engine_mini.rs) · [tests](../tests/tier2/p021_lsm_tree_storage_engine_mini.rs) · [solution](../solutions/tier2/p021_lsm_tree_storage_engine_mini.rs) |
| `22` | [Async Reverse Proxy or BitTorrent Client](#p022-async-reverse-proxy-or-bittorrent) | tokio::select!, cancellation safety, bounded-channel backpressure, zero-copy codecs, and graceful shutdown. | tokio, bytes, tracing | [template](../templates/tier2/p022_async_reverse_proxy_or_bittorrent.rs) · [tests](../tests/tier2/p022_async_reverse_proxy_or_bittorrent.rs) · [solution](../solutions/tier2/p022_async_reverse_proxy_or_bittorrent.rs) |
| `23` | [Bytecode Virtual Machine & Garbage Collector](#p023-bytecode-virtual-machine-garbage) | Solving cyclic object graphs via typed arena handles and generational indices instead of Rc<RefCell>. | std only | [template](../templates/tier2/p023_bytecode_virtual_machine_garbage.rs) · [tests](../tests/tier2/p023_bytecode_virtual_machine_garbage.rs) · [solution](../solutions/tier2/p023_bytecode_virtual_machine_garbage.rs) |
| `24` | [GPU-Driven wgpu Renderer](#p024-gpu-driven-wgpu-renderer) | Flat resource pools, #[repr(C)] alignment via bytemuck, draw_indexed_indirect, and render graphs. | wgpu, winit, glam, bytemuck | [template](../templates/tier2/p024_gpu_driven_wgpu_renderer.rs) · [tests](../tests/tier2/p024_gpu_driven_wgpu_renderer.rs) · [solution](../solutions/tier2/p024_gpu_driven_wgpu_renderer.rs) |
| `25` | [Production Web API & gRPC Microservice Gateway](#p025-production-web-api-grpc) | Type-safe extractors, composable tower middleware, compile-time SQL checks, and structured tracing spans. | axum, tonic, tower, sqlx, tracing | [template](../templates/tier2/p025_production_web_api_grpc.rs) · [tests](../tests/tier2/p025_production_web_api_grpc.rs) · [solution](../solutions/tier2/p025_production_web_api_grpc.rs) |
| `26` | [Custom Procedural Macro & Compile-Time DSL Crate](#p026-custom-procedural-macro-compile) | Parsing Rust ASTs with syn, hygienic codegen with quote, span preservation, and trybuild UI tests. | proc-macro2, syn, quote, trybuild | [template](../templates/tier2/p026_custom_procedural_macro_compile.rs) · [tests](../tests/tier2/p026_custom_procedural_macro_compile.rs) · [solution](../solutions/tier2/p026_custom_procedural_macro_compile.rs) |
| `27` | [B-Tree Relational Database Engine (Mini-SQLite)](#p027-b-tree-relational-database-engine) | Page-pinned buffer pool management, interior mutability with RwLock, iterator-based query plans, and WAL recovery. | std::fs, bytes | [template](../templates/tier2/p027_b_tree_relational_database_engine.rs) · [tests](../tests/tier2/p027_b_tree_relational_database_engine.rs) · [solution](../solutions/tier2/p027_b_tree_relational_database_engine.rs) |
| `28` | [GameBoy (DMG) Cycle-Accurate Emulator](#p028-gameboy-dmg-cycle-accurate) | Bitfield registers, cycle-stepped bus architecture, trait-based cartridge mappers, and deterministic frame pacing. | std, wgpu, cpal | [template](../templates/tier2/p028_gameboy_dmg_cycle_accurate.rs) · [tests](../tests/tier2/p028_gameboy_dmg_cycle_accurate.rs) · [solution](../solutions/tier2/p028_gameboy_dmg_cycle_accurate.rs) |
| `29` | [Real-Time Audio Synthesizer & DSP Pipeline](#p029-real-time-audio-synthesizer-dsp) | Hard real-time constraints (zero heap allocations, zero mutexes on the audio thread) and lock-free SPSC parameter queues. | cpal, rtrb, midir | [template](../templates/tier2/p029_real_time_audio_synthesizer_dsp.rs) · [tests](../tests/tier2/p029_real_time_audio_synthesizer_dsp.rs) · [solution](../solutions/tier2/p029_real_time_audio_synthesizer_dsp.rs) |
| `30` | [Archetype Entity Component System (ECS)](#p030-archetype-entity-component-system) | TypeId / Layout type erasure, safe dynamic borrow checking for disjoint queries (Query<(&mut Pos, &Vel)>), and tuple macros. | std only | [template](../templates/tier2/p030_archetype_entity_component_system.rs) · [tests](../tests/tier2/p030_archetype_entity_component_system.rs) · [solution](../solutions/tier2/p030_archetype_entity_component_system.rs) |
| `31` | [Full-Text Inverted Index & BM25 Search Engine](#p031-full-text-inverted-index-bm25) | Memory-mapped index segments, variable-byte/delta integer compression, stemming pipelines, and top-K min-heaps. | std, memmap2, rayon | [template](../templates/tier2/p031_full_text_inverted_index_bm25.rs) · [tests](../tests/tier2/p031_full_text_inverted_index_bm25.rs) · [solution](../solutions/tier2/p031_full_text_inverted_index_bm25.rs) |
| `32` | [Collaborative Text Editor (CRDT & Rope)](#p032-collaborative-text-editor-crdt) | Balanced tree indexing by UTF-8 bytes and UTF-16 code units, Lamport timestamps, and compact delta-state serialization. | std, tokio | [template](../templates/tier2/p032_collaborative_text_editor_crdt.rs) · [tests](../tests/tier2/p032_collaborative_text_editor_crdt.rs) · [solution](../solutions/tier2/p032_collaborative_text_editor_crdt.rs) |
| `33` | [HTTP/2 & WebSocket Server from Scratch](#p033-http-2-websocket-server-from) | Stateful async codecs, backpressure propagation across multiplexed streams, and zero- copy Bytes slicing. | tokio, bytes, tokio-rustls | [template](../templates/tier2/p033_http_2_websocket_server_from.rs) · [tests](../tests/tier2/p033_http_2_websocket_server_from.rs) · [solution](../solutions/tier2/p033_http_2_websocket_server_from.rs) |
| `34` | [Language Server Protocol (LSP) Implementation](#p034-language-server-protocol-lsp) | Lossless concrete syntax trees (CSTs), error-resilient parsing, incremental query memoization, and JSON-RPC framing. | tower-lsp, rowan (or salsa) | [template](../templates/tier2/p034_language_server_protocol_lsp.rs) · [tests](../tests/tier2/p034_language_server_protocol_lsp.rs) · [solution](../solutions/tier2/p034_language_server_protocol_lsp.rs) |
| `35` | [Incremental Computation Engine (Salsa-Style)](#p035-incremental-computation-engine) | Revision counters, early-cutoff durability, cycle-recovery protocols, and ergonomic trait- based query databases. | std only | [template](../templates/tier2/p035_incremental_computation_engine.rs) · [tests](../tests/tier2/p035_incremental_computation_engine.rs) · [solution](../solutions/tier2/p035_incremental_computation_engine.rs) |
| `36` | [GPU-Accelerated Terminal Emulator](#p036-gpu-accelerated-terminal-emulator) | Zero-allocation escape state machines, Unicode grapheme/ligature shaping, and instanced wgpu text quad batching. | wgpu, winit, cosmic-text | [template](../templates/tier2/p036_gpu_accelerated_terminal_emulator.rs) · [tests](../tests/tier2/p036_gpu_accelerated_terminal_emulator.rs) · [solution](../solutions/tier2/p036_gpu_accelerated_terminal_emulator.rs) |
| `37` | [3D Rigid-Body Physics Engine (XPBD)](#p037-3d-rigid-body-physics-engine-xpbd) | Data-oriented SoA body arrays, GJK/EPA narrow-phase collision detection, quaternion integration, and SIMD math. | glam, rayon | [template](../templates/tier2/p037_3d_rigid_body_physics_engine_xpbd.rs) · [tests](../tests/tier2/p037_3d_rigid_body_physics_engine_xpbd.rs) · [solution](../solutions/tier2/p037_3d_rigid_body_physics_engine_xpbd.rs) |
| `38` | [Immediate / Retained GPU GUI Framework](#p038-immediate-retained-gpu-gui) | Avoiding OOP widget pointer tangles via arena-indexed node trees, declarative diffing, and SDF rounded-rect shaders. | wgpu, winit | [template](../templates/tier2/p038_immediate_retained_gpu_gui.rs) · [tests](../tests/tier2/p038_immediate_retained_gpu_gui.rs) · [solution](../solutions/tier2/p038_immediate_retained_gpu_gui.rs) |
| `39` | [Geometry Kernel, CSG & 3D Mesh Slicer](#p039-geometry-kernel-csg-3d-mesh-slicer) | Arena-backed half-edge topology, robust floating-point predicates, contour polygon offsetting, and STL/G-code I/O. | glam, rayon | [template](../templates/tier2/p039_geometry_kernel_csg_3d_mesh_slicer.rs) · [tests](../tests/tier2/p039_geometry_kernel_csg_3d_mesh_slicer.rs) · [solution](../solutions/tier2/p039_geometry_kernel_csg_3d_mesh_slicer.rs) |
| `40` | [Package Manager & SAT Dependency Resolver](#p040-package-manager-sat-dependency) | Conflict-driven clause learning, human-readable incompatibility error chains, content hashing, and parallel async downloads. | tokio, serde, semver | [template](../templates/tier2/p040_package_manager_sat_dependency.rs) · [tests](../tests/tier2/p040_package_manager_sat_dependency.rs) · [solution](../solutions/tier2/p040_package_manager_sat_dependency.rs) |

<a id="p021-lsm-tree-storage-engine-mini"></a>

## 21 — LSM-Tree Storage Engine (Mini-RocksDB)

**ID:** `p021_lsm_tree_storage_engine_mini` | **Primary Stack:** `std::fs, bytes, crc32fast` | **Time Budget:** `1000 ms`

Build an embedded persistent key-value store backed by a sorted memtable, Write-Ahead Log (WAL), and immutable SSTables on disk.

- **Core Concepts:** Crash-safe binary formats, checksums, multi-way merge iterators, and background compaction threads.
- **Stretch:** add per-SSTable Bloom filters and leveled compaction.
- **Architecture:** Separates durability (append-only length-prefixed WAL frames protected by IEEE CRC32) from ordered in-memory buffering (`MemTable` using `BTreeMap<Vec<u8>, Option<Vec<u8>>>` for puts and tombstones) and compaction (`merge_sstables` applying oldest-to-newest override semantics and dropping tombstones).
- **Starter / Tests / Reference:** [`templates/tier2/p021_lsm_tree_storage_engine_mini.rs`](../templates/tier2/p021_lsm_tree_storage_engine_mini.rs) · [`tests/tier2/p021_lsm_tree_storage_engine_mini.rs`](../tests/tier2/p021_lsm_tree_storage_engine_mini.rs) · [`solutions/tier2/p021_lsm_tree_storage_engine_mini.rs`](../solutions/tier2/p021_lsm_tree_storage_engine_mini.rs)

### Exercises

1. Extend `merge_sstables` to stream via a `BinaryHeap` k-way merge iterator instead of materializing all runs into a single `BTreeMap`.
2. Add a fixed-size Bloom filter helper per SSTable run using double hashing to short-circuit negative point lookups.
3. Persist flushed SSTable runs to disk with a trailing sparse key index block and binary search lookups.
4. Benchmark WAL replay throughput with buffered I/O vs per-record `fsync` group commit.

### Progressive Hints

<details><summary>Hint 1</summary>

Implement `crc32` with the reflected polynomial `0xEDB8_8320`, starting from `0xFFFF_FFFF` and inverting at the end; verify against the standard check vector `"123456789" -> 0xCBF4_3926`.

</details>
<details><summary>Hint 2</summary>

Use `checked_add` when advancing past `klen`, `vlen`, and the 4-byte checksum trailer in `decode_records` so corrupted lengths return `WalError::Truncated` instead of panicking.

</details>
<details><summary>Hint 3</summary>

Store deletes as `Some(None)` tombstones in `MemTable` so older SSTable entries are shadowed during `merge_sstables`, then strip `None` values only in the final merged output.

</details>

### References

- O'Neil et al., The Log-Structured Merge-Tree (LSM-Tree) (1996)
- RocksDB Wiki: Write Ahead Log Format & MemTable
- RFC 1952 / IEEE 802.3 CRC-32 specification

**Try it:** `./catalogue/project_grader/pgrade init --project 21 && ./catalogue/project_grader/pgrade grade --project 21`

---

<a id="p022-async-reverse-proxy-or-bittorrent"></a>

## 22 — Async Reverse Proxy or BitTorrent Client

**ID:** `p022_async_reverse_proxy_or_bittorrent` | **Primary Stack:** `tokio, bytes, tracing` | **Time Budget:** `1000 ms`

Write a high-concurrency network service that juggles dozens of slow, unreliable peers simultaneously without leaking tasks or memory.

- **Core Concepts:** tokio::select!, cancellation safety, bounded-channel backpressure, zero-copy codecs, and graceful shutdown.
- **Stretch:** add connection pooling and token-bucket rate limiting.
- **Architecture:** Combines a lazy-refill `TokenBucket` rate limiter (computing elapsed refill on demand without background timers) with a `ProxyRouter` performing longest-prefix route selection, optional prefix stripping, and circular round-robin load balancing that skips unhealthy backends.
- **Starter / Tests / Reference:** [`templates/tier2/p022_async_reverse_proxy_or_bittorrent.rs`](../templates/tier2/p022_async_reverse_proxy_or_bittorrent.rs) · [`tests/tier2/p022_async_reverse_proxy_or_bittorrent.rs`](../tests/tier2/p022_async_reverse_proxy_or_bittorrent.rs) · [`solutions/tier2/p022_async_reverse_proxy_or_bittorrent.rs`](../solutions/tier2/p022_async_reverse_proxy_or_bittorrent.rs)

### Exercises

1. Wire `ProxyRouter` into a `tokio::net::TcpListener` accepting HTTP/1.1 requests and forwarding via `tokio::io::copy_bidirectional`.
2. Add per-client `TokenBucket` eviction using an LRU map keyed by peer IP address.
3. Implement active health-check probes with exponential backoff and a half-open circuit breaker state.
4. Add graceful shutdown using a `tokio::sync::watch` channel to drain in-flight connections before exit.

### Progressive Hints

<details><summary>Hint 1</summary>

In `TokenBucket::refill`, guard `now_secs > self.last_refill` so clock jitter cannot subtract tokens, and clamp replenished tokens at `self.capacity`.

</details>
<details><summary>Hint 2</summary>

Pick the matching route using `max_by_key(|(_, r)| r.prefix.len())` so `/api/v1` beats `/` regardless of insertion order.

</details>
<details><summary>Hint 3</summary>

Start the healthy backend scan at `route.next_idx`, advance modulo `n` for each attempt, and store `(idx + 1) % n` once a healthy peer is selected.

</details>

### References

- Tokio Tutorial: Select, Graceful Shutdown, and Framing
- RFC 9110: HTTP Semantics — Proxies and Intermediaries
- Token Bucket Algorithm (Tanenbaum, Computer Networks)

**Try it:** `./catalogue/project_grader/pgrade init --project 22 && ./catalogue/project_grader/pgrade grade --project 22`

---

<a id="p023-bytecode-virtual-machine-garbage"></a>

## 23 — Bytecode Virtual Machine & Garbage Collector

**ID:** `p023_bytecode_virtual_machine_garbage` | **Primary Stack:** `std only` | **Time Budget:** `1000 ms`

Compile a dynamically typed language into compact bytecode and execute it on a stack or register VM with a mark-and-sweep GC.

- **Core Concepts:** Solving cyclic object graphs via typed arena handles and generational indices instead of Rc<RefCell>.
- **Stretch:** implement NaN-boxing to pack floats and handles into 64-bit values.
- **Architecture:** Pairs a flat-arena `Vec<Option<Pair>>` heap indexed by `Handle(usize)` with a stack/local bytecode interpreter (`Vm::exec`) and a non-recursive mark-and-sweep collector (`gc_collect`) that traces reachability from stack and local roots so reference cycles are reclaimed safely.
- **Starter / Tests / Reference:** [`templates/tier2/p023_bytecode_virtual_machine_garbage.rs`](../templates/tier2/p023_bytecode_virtual_machine_garbage.rs) · [`tests/tier2/p023_bytecode_virtual_machine_garbage.rs`](../tests/tier2/p023_bytecode_virtual_machine_garbage.rs) · [`solutions/tier2/p023_bytecode_virtual_machine_garbage.rs`](../solutions/tier2/p023_bytecode_virtual_machine_garbage.rs)

### Exercises

1. Upgrade `Handle(usize)` to generational indices `(slot, generation)` to detect dangling handles after reuse.
2. Add call frames (`Call` / `Return` opcodes) with separate operand stack bases and trace all active frames as GC roots.
3. Pack `Value` into a single 64-bit NaN-boxed integer representing IEEE 754 floats, small ints, booleans, and arena handles.
4. Trigger `gc_collect` automatically when heap occupancy crosses a dynamic growth factor threshold.

### Progressive Hints

<details><summary>Hint 1</summary>

Reuse freed arena slots (`None` entries) in `alloc_pair` and reset the corresponding `marks[idx]` flag to `false`.

</details>
<details><summary>Hint 2</summary>

Use an explicit worklist `Vec<Handle>` during the mark phase and check `!marks[h.0]` before pushing children so cyclic pairs terminate cleanly.

</details>
<details><summary>Hint 3</summary>

For `Op::SetCdr` and `Op::SetCar`, pop the value first and the target `Handle` second to match standard stack-order conventions.

</details>

### References

- Robert Nystrom, Crafting Interpreters — Chapter 26: Garbage Collection
- Jones, Hosking, Moss, The Garbage Collection Handbook
- Rust Book: Arena Allocation & Indices vs Rc<RefCell<T>>

**Try it:** `./catalogue/project_grader/pgrade init --project 23 && ./catalogue/project_grader/pgrade grade --project 23`

---

<a id="p024-gpu-driven-wgpu-renderer"></a>

## 24 — GPU-Driven wgpu Renderer

**ID:** `p024_gpu_driven_wgpu_renderer` | **Primary Stack:** `wgpu, winit, glam, bytemuck` | **Time Budget:** `1000 ms`

Evolve a graphics scaffold into a data-oriented renderer where compute shaders cull geometry and generate indirect draw commands.

- **Core Concepts:** Flat resource pools, #[repr(C)] alignment via bytemuck, draw_indexed_indirect, and render graphs.
- **Stretch:** add WGSL hot-reloading and GPU timestamp queries.
- **Architecture:** Models GPU-side frustum culling in CPU-verifiable form: six inward-facing half-space `Plane`s test each `Aabb` via its positive vertex (`p_vertex`), emitting `#[repr(C)]` 20-byte `DrawIndexedIndirectArgs` structs matching WebGPU/Vulkan indirect draw buffers.
- **Starter / Tests / Reference:** [`templates/tier2/p024_gpu_driven_wgpu_renderer.rs`](../templates/tier2/p024_gpu_driven_wgpu_renderer.rs) · [`tests/tier2/p024_gpu_driven_wgpu_renderer.rs`](../tests/tier2/p024_gpu_driven_wgpu_renderer.rs) · [`solutions/tier2/p024_gpu_driven_wgpu_renderer.rs`](../solutions/tier2/p024_gpu_driven_wgpu_renderer.rs)

### Exercises

1. Extract the six frustum planes directly from a 4×4 view-projection matrix using the Gribb-Hartmann method.
2. Port `cull_and_build_draws` to a WGSL compute shader writing into a `wgpu::Buffer` with `atomicAdd` on the draw count.
3. Add hierarchical Z-buffer (Hi-Z) occlusion culling by projecting each AABB onto screen space and sampling a depth mip chain.
4. Verify `bytemuck::Pod` / `Zeroable` alignment guarantees for `DrawIndexedIndirectArgs` and GPU uniform structs.

### Progressive Hints

<details><summary>Hint 1</summary>

For each plane normal, pick `max` along axes where `normal >= 0` and `min` otherwise; this positive vertex is the farthest corner toward the inside half-space.

</details>
<details><summary>Hint 2</summary>

If any plane has `signed_distance(p_vertex) < 0.0`, the entire AABB lies strictly outside that plane and can be culled immediately.

</details>
<details><summary>Hint 3</summary>

Preserve the original instance slice index in `first_instance` so shaders can index per-instance transform buffers without repacking.

</details>

### References

- Gribb & Hartmann, Fast Extraction of Viewing Frustum Planes (2001)
- WebGPU Specification: drawIndexedIndirect
- Learn wgpu: Instancing and Compute Shaders

**Try it:** `./catalogue/project_grader/pgrade init --project 24 && ./catalogue/project_grader/pgrade grade --project 24`

---

<a id="p025-production-web-api-grpc"></a>

## 25 — Production Web API & gRPC Microservice Gateway

**ID:** `p025_production_web_api_grpc` | **Primary Stack:** `axum, tonic, tower, sqlx, tracing` | **Time Budget:** `1000 ms`

Build an observable multi-protocol backend exposing both HTTP/JSON and streaming gRPC endpoints from one binary with PostgreSQL.

- **Core Concepts:** Type-safe extractors, composable tower middleware, compile-time SQL checks, and structured tracing spans.
- **Stretch:** export OpenTelemetry traces and drain on SIGTERM.
- **Architecture:** Implements segment-based HTTP method/path routing supporting static literals, `:param` captures, and `*wildcard` tail segments, wrapped by a `dispatch` pipeline that enforces bearer authentication and propagates `x-trace-id` correlation headers.
- **Starter / Tests / Reference:** [`templates/tier2/p025_production_web_api_grpc.rs`](../templates/tier2/p025_production_web_api_grpc.rs) · [`tests/tier2/p025_production_web_api_grpc.rs`](../tests/tier2/p025_production_web_api_grpc.rs) · [`solutions/tier2/p025_production_web_api_grpc.rs`](../solutions/tier2/p025_production_web_api_grpc.rs)

### Exercises

1. Replace the linear route scan with a compressed radix tree (trie) for O(path length) dispatch.
2. Introduce a composable `Middleware` trait wrapping handler execution for logging, timeouts, and CORS headers.
3. Add content-negotiated JSON error bodies with typed request extractors matching Axum's `FromRequestParts` pattern.
4. Track per-route status code counters and latency histograms for Prometheus exposition.

### Progressive Hints

<details><summary>Hint 1</summary>

Strip query strings (`path.split('?').next()`) and trim leading/trailing slashes before splitting segments so `/users/1/` and `/users/1?a=b` match identically.

</details>
<details><summary>Hint 2</summary>

When encountering a `*name` segment, join the remaining incoming segments with `'/'` and stop matching immediately.

</details>
<details><summary>Hint 3</summary>

Propagate `x-trace-id` on every response path—including `401 Unauthorized` and `404 Not Found`—so failed requests remain traceable.

</details>

### References

- Axum / Matchit Documentation: Radix-Tree Routing
- Tower Service & Layer Architecture Guide
- W3C Trace Context Specification

**Try it:** `./catalogue/project_grader/pgrade init --project 25 && ./catalogue/project_grader/pgrade grade --project 25`

---

<a id="p026-custom-procedural-macro-compile"></a>

## 26 — Custom Procedural Macro & Compile-Time DSL Crate

**ID:** `p026_custom_procedural_macro_compile` | **Primary Stack:** `proc-macro2, syn, quote, trybuild` | **Time Budget:** `1000 ms`

Write a workspace containing a proc-macro crate—such as a custom #[derive(WireEncode)] serializer or compile-time HTML/SQL DSL.

- **Core Concepts:** Parsing Rust ASTs with syn, hygienic codegen with quote, span preservation, and trybuild UI tests.
- **Stretch:** support generics, lifetime bounds, and field attributes.
- **Architecture:** Distills a `#[derive(WireEncode)]` proc-macro into two clean phases: parsing a simplified Rust struct syntax into typed `StructSpec`/`FieldSpec` IR (capturing `#[wire(skip)]` and `#[wire(tag = N)]` attributes), then lowering that IR into a deterministic `impl WireEncode` source string.
- **Starter / Tests / Reference:** [`templates/tier2/p026_custom_procedural_macro_compile.rs`](../templates/tier2/p026_custom_procedural_macro_compile.rs) · [`tests/tier2/p026_custom_procedural_macro_compile.rs`](../tests/tier2/p026_custom_procedural_macro_compile.rs) · [`solutions/tier2/p026_custom_procedural_macro_compile.rs`](../solutions/tier2/p026_custom_procedural_macro_compile.rs)

### Exercises

1. Move this logic into a real `proc-macro = true` crate using `syn::DeriveInput`, `quote!`, and `proc_macro2::Span` error reporting.
2. Emit a matching `WireDecode::decode_from` implementation and round-trip-test nested structs.
3. Add support for `enum` definitions with explicit discriminant tags and generic type parameters with trait bounds.
4. Write compile-fail UI tests using `trybuild` verifying clear errors on duplicate tags or unsupported attributes.

### Progressive Hints

<details><summary>Hint 1</summary>

Track `pending_skip` and `pending_tag` across attribute lines and reset both immediately after consuming the following field declaration.

</details>
<details><summary>Hint 2</summary>

Use `strip_prefix("#[wire(")` and `strip_suffix(")]")` to isolate attribute payloads cleanly without fragile regexes.

</details>
<details><summary>Hint 3</summary>

Handle `FieldType::Custom` by delegating recursively to `self.<field>.encode_into(buf);` so nested derived structs compose automatically.

</details>

### References

- The Rust Reference: Procedural Macros
- David Tolnay, proc-macro-workshop (derive builder & seq)
- syn & quote crate documentation

**Try it:** `./catalogue/project_grader/pgrade init --project 26 && ./catalogue/project_grader/pgrade grade --project 26`

---

<a id="p027-b-tree-relational-database-engine"></a>

## 27 — B-Tree Relational Database Engine (Mini-SQLite)

**ID:** `p027_b_tree_relational_database_engine` | **Primary Stack:** `std::fs, bytes` | **Time Budget:** `1000 ms`

Build a single-file relational database with a fixed-size slotted page cache, B+Tree indexes, a SQL parser, and a volcano-style query executor.

- **Core Concepts:** Page-pinned buffer pool management, interior mutability with RwLock, iterator-based query plans, and WAL recovery.
- **Stretch:** add hash joins, secondary indexes, and a basic cost-based query optimizer.
- **Architecture:** Models two foundational storage primitives of a relational engine: a fixed-size `SlottedPage` whose slot directory grows forward while record payloads pack backward from the page end, and a sorted `BPlusLeaf` that performs binary-search point lookups and median splits promoting `right.keys[0]` as the separator.
- **Starter / Tests / Reference:** [`templates/tier2/p027_b_tree_relational_database_engine.rs`](../templates/tier2/p027_b_tree_relational_database_engine.rs) · [`tests/tier2/p027_b_tree_relational_database_engine.rs`](../tests/tier2/p027_b_tree_relational_database_engine.rs) · [`solutions/tier2/p027_b_tree_relational_database_engine.rs`](../solutions/tier2/p027_b_tree_relational_database_engine.rs)

### Exercises

1. Add a `compact()` method to `SlottedPage` that reclaims space from deleted records while preserving live slot IDs.
2. Extend `BPlusLeaf` with internal separator nodes and sibling `next_leaf` pointers to form a full multi-level B+Tree supporting range scans.
3. Wrap fixed-size pages in a clock-replacement buffer pool manager with pin counts and dirty-page flushing.
4. Layer a Volcano-style `Iterator` executor (`SeqScan`, `Filter`, `Project`) over pages stored in a single database file.

### Progressive Hints

<details><summary>Hint 1</summary>

Compute `free_space()` as `free_end - (HEADER_LEN + slot_count * SLOT_LEN)` and require `SLOT_LEN + record.len()` bytes before inserting.

</details>
<details><summary>Hint 2</summary>

Mark deleted slots by setting their length field to `0` so existing slot IDs (tuple pointers) remain stable across deletions.

</details>
<details><summary>Hint 3</summary>

In `BPlusLeaf::insert`, check `binary_search` first to update duplicate keys in place; only split when `self.keys.len() > self.order`.

</details>

### References

- Database Internals (Alex Petrov) — Chapter 3 & 4: Slotted Pages and B-Trees
- CMU 15-445: Buffer Pool Manager & B+Tree Indexes
- SQLite Database File Format: B-tree Pages

**Try it:** `./catalogue/project_grader/pgrade init --project 27 && ./catalogue/project_grader/pgrade grade --project 27`

---

<a id="p028-gameboy-dmg-cycle-accurate"></a>

## 28 — GameBoy (DMG) Cycle-Accurate Emulator

**ID:** `p028_gameboy_dmg_cycle_accurate` | **Primary Stack:** `std, wgpu, cpal` | **Time Budget:** `1000 ms`

Emulate the Sharp LR35902 CPU, memory bank controllers (MBC1/MBC3), scanline PPU, joypad interrupts, and 4-channel audio APU.

- **Core Concepts:** Bitfield registers, cycle-stepped bus architecture, trait-based cartridge mappers, and deterministic frame pacing.
- **Stretch:** pass Blargg's CPU instruction and timing test ROM suites.
- **Architecture:** Implements table-free decoding and execution for a subset of Sharp LR35902 opcodes using the hardware's octal bitfield encoding (register codes `0..=7`), accurate Z/N/H/C flag arithmetic (including nibble half-carry), and T-cycle accounting with variable branch timing on `JP NZ`.
- **Starter / Tests / Reference:** [`templates/tier2/p028_gameboy_dmg_cycle_accurate.rs`](../templates/tier2/p028_gameboy_dmg_cycle_accurate.rs) · [`tests/tier2/p028_gameboy_dmg_cycle_accurate.rs`](../tests/tier2/p028_gameboy_dmg_cycle_accurate.rs) · [`solutions/tier2/p028_gameboy_dmg_cycle_accurate.rs`](../solutions/tier2/p028_gameboy_dmg_cycle_accurate.rs)

### Exercises

1. Implement the 16-bit register pair instructions (`AF`, `BC`, `DE`, `HL`), stack `PUSH`/`POP`, and `CALL`/`RET`.
2. Add a memory-mapped bus trait dispatching reads/writes to ROM, VRAM, WRAM, HRAM, and MBC1 bank registers.
3. Implement timer registers (`DIV`, `TIMA`, `TMA`, `TAC`) and interrupt servicing (`IE`, `IF`, `IME`).
4. Run Blargg's `cpu_instrs` ROMs and verify serial port output against expected pass signatures.

### Progressive Hints

<details><summary>Hint 1</summary>

Decode the 3-bit register index via `code & 0x07` where `0=B, 1=C, 2=D, 3=E, 4=H, 5=L, 7=A` and `6` represents indirect `(HL)`.

</details>
<details><summary>Hint 2</summary>

Half-carry for 8-bit addition is `((a & 0x0F) + (b & 0x0F)) > 0x0F`; half-borrow for subtraction is `(a & 0x0F) < (b & 0x0F)`.

</details>
<details><summary>Hint 3</summary>

`INC` and `DEC` must preserve the previous carry flag (`C`) while updating `Z`, `N`, and `H`.

</details>

### References

- Pan Docs: GameBoy CPU Instruction Set & Flags
- GameBoy Opcode Table (gbdev.io/gb-opcodes)
- Gekkio, GameBoy Technical Reference

**Try it:** `./catalogue/project_grader/pgrade init --project 28 && ./catalogue/project_grader/pgrade grade --project 28`

---

<a id="p029-real-time-audio-synthesizer-dsp"></a>

## 29 — Real-Time Audio Synthesizer & DSP Pipeline

**ID:** `p029_real_time_audio_synthesizer_dsp` | **Primary Stack:** `cpal, rtrb, midir` | **Time Budget:** `1000 ms`

Build a polyphonic MIDI synthesizer with oscillators, ADSR envelopes, biquad resonant filters, and delay/reverb effects running at 48 kHz.

- **Core Concepts:** Hard real-time constraints (zero heap allocations, zero mutexes on the audio thread) and lock-free SPSC parameter queues.
- **Stretch:** compile your DSP graph as a VST3/CLAP plugin using nih-plug.
- **Architecture:** Provides a strictly heap-allocation-free DSP building block trio: a stateful linear `Adsr` envelope FSM (`Idle -> Attack -> Decay -> Sustain -> Release`), a wrapping phase-accumulator `Oscillator` (`Sine`/`Square`/`Saw`), and an in-place `render_note` loop suited for real-time audio callbacks.
- **Starter / Tests / Reference:** [`templates/tier2/p029_real_time_audio_synthesizer_dsp.rs`](../templates/tier2/p029_real_time_audio_synthesizer_dsp.rs) · [`tests/tier2/p029_real_time_audio_synthesizer_dsp.rs`](../tests/tier2/p029_real_time_audio_synthesizer_dsp.rs) · [`solutions/tier2/p029_real_time_audio_synthesizer_dsp.rs`](../solutions/tier2/p029_real_time_audio_synthesizer_dsp.rs)

### Exercises

1. Add a resonant RBJ biquad low-pass filter processing samples in place with zero allocations.
2. Replace linear envelope ramps with exponential curves matching human loudness perception.
3. Build a fixed-size polyphonic voice allocator (e.g., 16 voices) with oldest-note stealing and MIDI note-to-Hz conversion.
4. Connect the DSP engine to `cpal` and pass UI parameter updates across a lock-free SPSC ring buffer (`rtrb`).

### Progressive Hints

<details><summary>Hint 1</summary>

Guard against zero-second attack, decay, or release times to avoid division by zero when computing per-sample increments.

</details>
<details><summary>Hint 2</summary>

Clamp `sustain_level` to `[0.0, 1.0]` and wrap oscillator phase with `% 1.0` after each step to maintain numeric stability over long notes.

</details>
<details><summary>Hint 3</summary>

In the Release stage, transition back to `Idle` and output exactly `0.0` once `level <= 0.0` so voices can be cleanly reclaimed.

</details>

### References

- Ross Bencina, Real-time Audio Programming 101
- Robert Bristow-Johnson, Audio EQ Cookbook (Biquad Filters)
- Julius O. Smith III, Physical Audio Signal Processing

**Try it:** `./catalogue/project_grader/pgrade init --project 29 && ./catalogue/project_grader/pgrade grade --project 29`

---

<a id="p030-archetype-entity-component-system"></a>

## 30 — Archetype Entity Component System (ECS)

**ID:** `p030_archetype_entity_component_system` | **Primary Stack:** `std only` | **Time Budget:** `1000 ms`

Design a data-oriented ECS that groups entities with identical component signatures into dense Structure-of-Arrays (SoA) archetype tables.

- **Core Concepts:** TypeId / Layout type erasure, safe dynamic borrow checking for disjoint queries (Query<(&mut Pos, &Vel)>), and tuple macros.
- **Stretch:** add parallel system scheduling that automatically runs non-conflicting queries concurrently.
- **Architecture:** Implements a safe, pure-`std` Structure-of-Arrays (SoA) archetype ECS: entities with identical sorted `TypeId` signatures share a dense table of type-erased `Vec<Box<dyn Any>>` columns, with generational handles preventing ABA bugs and `split_at_mut` enabling safe multi-column mutable queries.
- **Starter / Tests / Reference:** [`templates/tier2/p030_archetype_entity_component_system.rs`](../templates/tier2/p030_archetype_entity_component_system.rs) · [`tests/tier2/p030_archetype_entity_component_system.rs`](../tests/tier2/p030_archetype_entity_component_system.rs) · [`solutions/tier2/p030_archetype_entity_component_system.rs`](../solutions/tier2/p030_archetype_entity_component_system.rs)

### Exercises

1. Add dynamic `insert_component` / `remove_component` methods that migrate an entity's row between archetypes.
2. Replace `Vec<Box<dyn Any>>` with contiguous `Vec<u8>` blob columns aligned per `std::alloc::Layout` for cache locality.
3. Write a declarative macro generating `query_mut` for 2-, 3-, and 4-component tuples.
4. Build a parallel scheduler that inspects component read/write `TypeId` sets to execute disjoint systems concurrently.

### Progressive Hints

<details><summary>Hint 1</summary>

Sort and deduplicate the `Vec<TypeId>` key before hashing into `archetype_map` so `(A, B)` and `(B, A)` resolve to the same archetype.

</details>
<details><summary>Hint 2</summary>

When despawning via `swap_remove(row)`, update `locations` for the entity that moved into `row` (if `row < last_row`) and increment the despawned slot's generation.

</details>
<details><summary>Hint 3</summary>

In `query_pair_mut`, split `arch.columns` with `split_at_mut` based on whether `ca < cb` or `ca > cb` to obtain disjoint borrows without any `unsafe`.

</details>

### References

- Bevy ECS Architecture & Archetype Storage
- Sander Mertens, Building an ECS: Archetypes and Tables
- Rustonomicon: Splitting Borrows with split_at_mut

**Try it:** `./catalogue/project_grader/pgrade init --project 30 && ./catalogue/project_grader/pgrade grade --project 30`

---

<a id="p031-full-text-inverted-index-bm25"></a>

## 31 — Full-Text Inverted Index & BM25 Search Engine

**ID:** `p031_full_text_inverted_index_bm25` | **Primary Stack:** `std, memmap2, rayon` | **Time Budget:** `1000 ms`

Index millions of documents into compressed posting lists supporting boolean queries, phrase matching, and BM25 relevance scoring.

- **Core Concepts:** Memory-mapped index segments, variable-byte/delta integer compression, stemming pipelines, and top-K min-heaps.
- **Stretch:** add fuzzy Levenshtein automaton search for typo tolerance.
- **Architecture:** Combines variable-byte (`vbyte`) 7-bit continuation coding for compact posting lists with an in-memory `InvertedIndex` mapping lowercased ASCII alphanumeric tokens to `(doc_id, term_freq)` lists and scoring queries using Okapi BM25 (`k1 = 1.2`, `b = 0.75`).
- **Starter / Tests / Reference:** [`templates/tier2/p031_full_text_inverted_index_bm25.rs`](../templates/tier2/p031_full_text_inverted_index_bm25.rs) · [`tests/tier2/p031_full_text_inverted_index_bm25.rs`](../tests/tier2/p031_full_text_inverted_index_bm25.rs) · [`solutions/tier2/p031_full_text_inverted_index_bm25.rs`](../solutions/tier2/p031_full_text_inverted_index_bm25.rs)

### Exercises

1. Store posting lists as delta-encoded `vbyte` byte buffers and decode lazily during query evaluation.
2. Record token positions inside each `Posting` to support exact phrase queries and proximity scoring.
3. Replace the full sort at the end of `search` with a bounded min-heap (`BinaryHeap<Reverse<...>>`) of size `top_k`.
4. Add Porter stemming and a stop-word filter to the tokenization pipeline.

### Progressive Hints

<details><summary>Hint 1</summary>

Use the MSB (`0x80`) as the terminator flag in `vbyte_encode` (or continuation flag consistently in both encode and decode), and reject truncated streams or 32-bit overflow during decoding.

</details>
<details><summary>Hint 2</summary>

Deduplicate query terms before accumulating BM25 contributions so repeated query words don't inflate IDF weights unintentionally.

</details>
<details><summary>Hint 3</summary>

Use `f64::total_cmp` when sorting scores descending, tie-breaking by ascending `doc_id` for deterministic rankings.

</details>

### References

- Manning, Raghavan, Schütze, Introduction to Information Retrieval (Ch. 5 & 11)
- Robertson & Zaragoza, The Probabilistic Relevance Framework: BM25 and Beyond
- Tantivy Search Engine Architecture Docs

**Try it:** `./catalogue/project_grader/pgrade init --project 31 && ./catalogue/project_grader/pgrade grade --project 31`

---

<a id="p032-collaborative-text-editor-crdt"></a>

## 32 — Collaborative Text Editor (CRDT & Rope)

**ID:** `p032_collaborative_text_editor_crdt` | **Primary Stack:** `std, tokio` | **Time Budget:** `1000 ms`

Build a multi-user text editor backed by a Rope B-Tree for O(log N) edits and a sequence CRDT (RGA or Fugue) for conflict-free offline sync.

- **Core Concepts:** Balanced tree indexing by UTF-8 bytes and UTF-16 code units, Lamport timestamps, and compact delta-state serialization.
- **Stretch:** verify strong eventual consistency under arbitrary message reordering with proptest.
- **Architecture:** Implements an RGA-style sequence CRDT keyed by `(lamport, site)` `Stamp`s with tombstone deletions: inserting links a new node to its visible predecessor (`after`), and rendering performs a deterministic depth-first traversal ordering concurrent siblings in descending `Stamp` order to guarantee strong eventual consistency.
- **Starter / Tests / Reference:** [`templates/tier2/p032_collaborative_text_editor_crdt.rs`](../templates/tier2/p032_collaborative_text_editor_crdt.rs) · [`tests/tier2/p032_collaborative_text_editor_crdt.rs`](../tests/tier2/p032_collaborative_text_editor_crdt.rs) · [`solutions/tier2/p032_collaborative_text_editor_crdt.rs`](../solutions/tier2/p032_collaborative_text_editor_crdt.rs)

### Exercises

1. Replace the linear rebuild in `ordered_nodes` with a Rope B-Tree indexed by character count and UTF-8 byte offset.
2. Write a randomized property test (`proptest` or seeded PRNG) shuffling arbitrary concurrent ops and asserting convergence.
3. Add compact delta-state sync using per-site version vectors so peers transmit only unseen operations.
4. Implement tombstones garbage collection safe under a known causal stability frontier.

### Progressive Hints

<details><summary>Hint 1</summary>

Always advance `self.clock = self.clock.max(id.lamport)` when applying remote inserts so causal descendants receive strictly greater Lamport timestamps.

</details>
<details><summary>Hint 2</summary>

Store nodes in a `BTreeMap` and tombstones in a `BTreeSet` so both `apply` and `merge` are naturally idempotent under duplicate delivery.

</details>
<details><summary>Hint 3</summary>

Use an iterative DFS stack pushing children in reverse sorted order so the highest-`Stamp` sibling is always visited first.

</details>

### References

- Roh et al., Replicated Abstract Data Types (RGA) (2011)
- Matthew Weidner, The Art of the Fugue: Minimizing Interleaving in Collaborative Text Editing
- Shapiro et al., Conflict-Free Replicated Data Types (CRDTs)

**Try it:** `./catalogue/project_grader/pgrade init --project 32 && ./catalogue/project_grader/pgrade grade --project 32`

---

<a id="p033-http-2-websocket-server-from"></a>

## 33 — HTTP/2 & WebSocket Server from Scratch

**ID:** `p033_http_2_websocket_server_from` | **Primary Stack:** `tokio, bytes, tokio-rustls` | **Time Budget:** `1000 ms`

Implement binary frame parsing, stream multiplexing, HPACK header compression, per-stream flow control windows, and WebSocket upgrades.

- **Core Concepts:** Stateful async codecs, backpressure propagation across multiplexed streams, and zero- copy Bytes slicing.
- **Stretch:** pass the h2spec conformance suite.
- **Architecture:** Implements the exact RFC 9113 9-byte binary frame header layout (24-bit big-endian length, 8-bit type, 8-bit flags, 1-bit reserved, 31-bit stream ID) along with signed 64-bit `FlowControlWindow` accounting that enforces exhaustion and 2^31-1 overflow bounds.
- **Starter / Tests / Reference:** [`templates/tier2/p033_http_2_websocket_server_from.rs`](../templates/tier2/p033_http_2_websocket_server_from.rs) · [`tests/tier2/p033_http_2_websocket_server_from.rs`](../tests/tier2/p033_http_2_websocket_server_from.rs) · [`solutions/tier2/p033_http_2_websocket_server_from.rs`](../solutions/tier2/p033_http_2_websocket_server_from.rs)

### Exercises

1. Add payload framing and validation for `SETTINGS`, `PING`, `WINDOW_UPDATE`, and `GOAWAY` frame bodies.
2. Implement HPACK integer prefix coding and dynamic table lookups for `HEADERS` frames.
3. Build a per-stream state machine (`Idle`, `Open`, `HalfClosedRemote`, `Closed`) enforcing RFC 9113 transition errors.
4. Layer RFC 6455 WebSocket frame encoding/decoding and `Sec-WebSocket-Accept` handshake validation on top.

### Progressive Hints

<details><summary>Hint 1</summary>

Mask `stream_id` with `MAX_STREAM_ID` (`(1 << 31) - 1`) on both encode and decode so the reserved high bit is always cleared on write and ignored on read.

</details>
<details><summary>Hint 2</summary>

Check `hdr.length > MAX_FRAME_PAYLOAD` (`(1 << 24) - 1`) before truncating into 3 bytes.

</details>
<details><summary>Hint 3</summary>

Store window credit as `i64` so adding `u32` `WINDOW_UPDATE` increments cannot silently wrap past `2^31 - 1`.

</details>

### References

- RFC 9113: HTTP/2 — Frame Format & Flow Control
- RFC 7541: HPACK Header Compression for HTTP/2
- RFC 6455: The WebSocket Protocol

**Try it:** `./catalogue/project_grader/pgrade init --project 33 && ./catalogue/project_grader/pgrade grade --project 33`

---

<a id="p034-language-server-protocol-lsp"></a>

## 34 — Language Server Protocol (LSP) Implementation

**ID:** `p034_language_server_protocol_lsp` | **Primary Stack:** `tower-lsp, rowan (or salsa)` | **Time Budget:** `1000 ms`

Build an IDE language server providing live diagnostics, go-to-definition, hover types, and auto- completion for your own mini-language.

- **Core Concepts:** Lossless concrete syntax trees (CSTs), error-resilient parsing, incremental query memoization, and JSON-RPC framing.
- **Stretch:** wire it into VS Code or Neovim and test live editing latency.
- **Architecture:** Builds a byte-accurate lexer and symbol table for `let <name> = <expr>;` bindings: every identifier is recorded with its `(start, end, line, col)` `Span`, enabling O(n) go-to-definition lookup, undefined-symbol diagnostics, and sorted prefix completion.
- **Starter / Tests / Reference:** [`templates/tier2/p034_language_server_protocol_lsp.rs`](../templates/tier2/p034_language_server_protocol_lsp.rs) · [`tests/tier2/p034_language_server_protocol_lsp.rs`](../tests/tier2/p034_language_server_protocol_lsp.rs) · [`solutions/tier2/p034_language_server_protocol_lsp.rs`](../solutions/tier2/p034_language_server_protocol_lsp.rs)

### Exercises

1. Add lexical scoping (nested `{ ... }` blocks) so shadowing and block-local variables resolve to the innermost binding.
2. Implement hover type inference supporting integer literals, strings, booleans, and simple binary expressions.
3. Emit JSON-RPC `Content-Length` framed responses over stdin/stdout compatible with VS Code or Neovim.
4. Store document versions and apply incremental UTF-16 range edits without reparsing unchanged lines.

### Progressive Hints

<details><summary>Hint 1</summary>

Increment `line` and reset `col = 1` on `b'\n'`; track byte `start`/`end` offsets separately so LSP-style offset lookups remain exact.

</details>
<details><summary>Hint 2</summary>

When matching keyword `let`, immediately consume the following identifier as a `SymbolDef` (and record it in `refs` too) before resuming normal reference scanning.

</details>
<details><summary>Hint 3</summary>

Check `span.start <= offset && offset < span.end` in `goto_definition` so clicking anywhere inside an identifier resolves cleanly.

</details>

### References

- Language Server Protocol (LSP) 3.17 Specification
- matklad, Resilient LL Parsing Tutorial
- rust-analyzer Architecture Guide

**Try it:** `./catalogue/project_grader/pgrade init --project 34 && ./catalogue/project_grader/pgrade grade --project 34`

---

<a id="p035-incremental-computation-engine"></a>

## 35 — Incremental Computation Engine (Salsa-Style)

**ID:** `p035_incremental_computation_engine` | **Primary Stack:** `std only` | **Time Budget:** `1000 ms`

Build a demand-driven memoization framework that tracks fine-grained query dependencies and recomputes only invalidated subgraphs.

- **Core Concepts:** Revision counters, early-cutoff durability, cycle-recovery protocols, and ergonomic trait- based query databases.
- **Stretch:** power a mini build tool or compiler frontend on top of your engine.
- **Architecture:** Models a Salsa-style demand-driven memoization engine: every input change bumps a global `revision` counter, each memoized query stores its `verified_at`, `changed_at`, and recorded `deps`, and re-evaluation applies early cutoff—preserving `changed_at` when a recomputed value equals the cached result.
- **Starter / Tests / Reference:** [`templates/tier2/p035_incremental_computation_engine.rs`](../templates/tier2/p035_incremental_computation_engine.rs) · [`tests/tier2/p035_incremental_computation_engine.rs`](../tests/tier2/p035_incremental_computation_engine.rs) · [`solutions/tier2/p035_incremental_computation_engine.rs`](../solutions/tier2/p035_incremental_computation_engine.rs)

### Exercises

1. Add an active-query call stack to detect dependency cycles and return a structured error or fallback value.
2. Tag inputs with durability levels (`Low`, `Medium`, `High`) to skip walking unchanged standard-library dependencies.
3. Track memoized query values generically using `Box<dyn Any>` and a user-supplied equality comparator.
4. Build a small expression spreadsheet or DAG build tool powered by your incremental engine.

### Progressive Hints

<details><summary>Hint 1</summary>

Clone the `Rc<dyn Fn(...)>` closure out of `self.queries` before constructing `QueryCtx { engine: self, ... }` so Rust's borrow checker allows recursive queries cleanly.

</details>
<details><summary>Hint 2</summary>

Compare `dep.changed_at > memo.verified_at` (not `verified_at`) when deciding whether a downstream query is dirty—this is the key mechanism enabling early cutoff.

</details>
<details><summary>Hint 3</summary>

Return early in `set_input` without bumping `revision` if the incoming value equals the stored value.

</details>

### References

- Salsa Framework: Algorithm Overview & Early Cutoff
- Niko Matsakis, Responsive Compilers (Salsa talk)
- Mokhov et al., Build Systems à la Carte (ICFP 2018)

**Try it:** `./catalogue/project_grader/pgrade init --project 35 && ./catalogue/project_grader/pgrade grade --project 35`

---

<a id="p036-gpu-accelerated-terminal-emulator"></a>

## 36 — GPU-Accelerated Terminal Emulator

**ID:** `p036_gpu_accelerated_terminal_emulator` | **Primary Stack:** `wgpu, winit, cosmic-text` | **Time Budget:** `1000 ms`

Combine OS pseudoterminal (PTY) management, a VT100/ANSI escape-sequence parser, ring- buffer scrollback, and GPU glyph-atlas rendering.

- **Core Concepts:** Zero-allocation escape state machines, Unicode grapheme/ligature shaping, and instanced wgpu text quad batching.
- **Stretch:** sustain 120 FPS while streaming megabytes of colored output.
- **Architecture:** Implements a byte-at-a-time VT100/ANSI state machine (`Ground`, `Escape`, `CsiEntry`, `CsiParam`, `Osc`) matching Paul Williams' parser model: printable characters and C0 controls emit immediately, CSI numeric parameters accumulate with saturating math until a final byte (`0x40..=0x7E`), and OSC strings consume quietly until `BEL` or `ST`.
- **Starter / Tests / Reference:** [`templates/tier2/p036_gpu_accelerated_terminal_emulator.rs`](../templates/tier2/p036_gpu_accelerated_terminal_emulator.rs) · [`tests/tier2/p036_gpu_accelerated_terminal_emulator.rs`](../tests/tier2/p036_gpu_accelerated_terminal_emulator.rs) · [`solutions/tier2/p036_gpu_accelerated_terminal_emulator.rs`](../solutions/tier2/p036_gpu_accelerated_terminal_emulator.rs)

### Exercises

1. Pair the parser with a fixed-capacity ring-buffer terminal grid tracking cursor position, SGR colors, and scrollback.
2. Add UTF-8 multi-byte decoding inside `State::Ground` so Unicode characters emit complete `char`s.
3. Support DEC private mode CSI sequences (`ESC [ ? 1049 h/l`) for alternate screen switching.
4. Spawn a shell over a POSIX PTY (`openpty` / `portable-pty`) and render the grid at 60+ FPS.

### Progressive Hints

<details><summary>Hint 1</summary>

Use `saturating_mul(10).saturating_add(...)` when accumulating CSI parameters so malformed giant sequences cannot panic or wrap.

</details>
<details><summary>Hint 2</summary>

Differentiate between zero-param CSI sequences (like `ESC [ H`) and single explicit/default params (like `ESC [ 0 m` or `ESC [ ; 5 H`) using `has_param || !params.is_empty()`.

</details>
<details><summary>Hint 3</summary>

Handle both `BEL` (`0x07`) and `ST` (`ESC \`) terminators inside `State::Osc`.

</details>

### References

- Paul Williams, A Parser for DEC's ANSI-Compatible Video Terminals
- ECMA-48: Control Functions for Coded Character Sets
- Alacritty vte crate architecture

**Try it:** `./catalogue/project_grader/pgrade init --project 36 && ./catalogue/project_grader/pgrade grade --project 36`

---

<a id="p037-3d-rigid-body-physics-engine-xpbd"></a>

## 37 — 3D Rigid-Body Physics Engine (XPBD)

**ID:** `p037_3d_rigid_body_physics_engine_xpbd` | **Primary Stack:** `glam, rayon` | **Time Budget:** `1000 ms`

Simulate colliding rigid bodies, joints, and stacking stability using Extended Position Based Dynamics (XPBD) and spatial broad-phase culling.

- **Core Concepts:** Data-oriented SoA body arrays, GJK/EPA narrow-phase collision detection, quaternion integration, and SIMD math.
- **Stretch:** add continuous collision detection (CCD) and visualize contacts in wgpu.
- **Architecture:** Implements the core Extended Position Based Dynamics (XPBD) substepped integration loop: symplectic velocity/position prediction, compliance-weighted Lagrange multiplier updates (`alpha_tilde = compliance / h^2`), mass-weighted positional correction, and velocity recovery `(pos - prev_pos) / h`.
- **Starter / Tests / Reference:** [`templates/tier2/p037_3d_rigid_body_physics_engine_xpbd.rs`](../templates/tier2/p037_3d_rigid_body_physics_engine_xpbd.rs) · [`tests/tier2/p037_3d_rigid_body_physics_engine_xpbd.rs`](../tests/tier2/p037_3d_rigid_body_physics_engine_xpbd.rs) · [`solutions/tier2/p037_3d_rigid_body_physics_engine_xpbd.rs`](../solutions/tier2/p037_3d_rigid_body_physics_engine_xpbd.rs)

### Exercises

1. Run multiple Gauss-Seidel constraint iterations per substep so chains of particles stay rigid without dropping `h`.
2. Add a ground-plane contact constraint with Coulomb friction restitution.
3. Implement spatial hashing broad-phase culling to detect sphere-sphere collisions in O(n) average time.
4. Extend particles with unit-quaternion orientations and inertia tensors for full 3D rigid-body joints.

### Progressive Hints

<details><summary>Hint 1</summary>

Use `inv_mass == 0.0` to represent pinned/infinite-mass anchors so constraints apply 100% of the correction to the dynamic endpoint.

</details>
<details><summary>Hint 2</summary>

Reset `c.lambda = 0.0` at the start of each substep and compute `delta_lambda = (-C - alpha_tilde * lambda) / (wa + wb + alpha_tilde)`.

</details>
<details><summary>Hint 3</summary>

Guard against zero-length vectors (`dist < 1e-6`) before normalizing the constraint gradient to avoid `NaN` propagation.

</details>

### References

- Macklin, Müller, Chentanez, XPBD: Position-Based Simulation of Compliant Constrained Dynamics (2016)
- Matthias Müller, Ten Minute Physics: XPBD & Substepping
- Jakobsen, Advanced Character Physics (Verlet/PBD)

**Try it:** `./catalogue/project_grader/pgrade init --project 37 && ./catalogue/project_grader/pgrade grade --project 37`

---

<a id="p038-immediate-retained-gpu-gui"></a>

## 38 — Immediate / Retained GPU GUI Framework

**ID:** `p038_immediate_retained_gpu_gui` | **Primary Stack:** `wgpu, winit` | **Time Budget:** `1000 ms`

Build a cross-platform UI toolkit with Flexbox layout solving, hit-testing, focus/text editing, damage tracking, and batched GPU rendering.

- **Core Concepts:** Avoiding OOP widget pointer tangles via arena-indexed node trees, declarative diffing, and SDF rounded-rect shaders.
- **Stretch:** implement accessible keyboard navigation and virtualized 100k- row lists.
- **Architecture:** Implements a single-axis Flexbox layout pass supporting `Row`/`Column` directions, container padding and gaps, proportional `grow`/`shrink` space distribution, `min_main`/`max_main` clamping, and reverse-order topmost `hit_test` queries.
- **Starter / Tests / Reference:** [`templates/tier2/p038_immediate_retained_gpu_gui.rs`](../templates/tier2/p038_immediate_retained_gpu_gui.rs) · [`tests/tier2/p038_immediate_retained_gpu_gui.rs`](../tests/tier2/p038_immediate_retained_gpu_gui.rs) · [`solutions/tier2/p038_immediate_retained_gpu_gui.rs`](../solutions/tier2/p038_immediate_retained_gpu_gui.rs)

### Exercises

1. Add an iterative freeze loop when clamped items leave leftover free space so remaining unclamped siblings absorb the excess.
2. Extend `FlexContainer` with a recursive arena-indexed tree of nodes supporting nested row-in-column layouts.
3. Implement cross-axis alignment (`Start`, `Center`, `End`, `Stretch`) and flex wrapping.
4. Emit instanced rounded-rectangle SDF draw quads from resolved `Rect` outputs for GPU rendering.

### Progressive Hints

<details><summary>Hint 1</summary>

Subtract `2.0 * padding + gap * (n - 1)` from the container's main axis size before computing `free = inner_main - used`.

</details>
<details><summary>Hint 2</summary>

Weight shrinking by `item.shrink * base_main` (matching CSS Flexbox) rather than `item.shrink` alone so larger items shrink proportionally more.

</details>
<details><summary>Hint 3</summary>

Iterate `rects.iter().rev()` in `hit_test` so overlapping elements drawn later receive pointer hits first.

</details>

### References

- W3C CSS Flexible Box Layout Module Level 1 (Section 9.7)
- Taffy Layout Engine Architecture
- Raph Levien, Towards a Unified Theory of Reactive UI

**Try it:** `./catalogue/project_grader/pgrade init --project 38 && ./catalogue/project_grader/pgrade grade --project 38`

---

<a id="p039-geometry-kernel-csg-3d-mesh-slicer"></a>

## 39 — Geometry Kernel, CSG & 3D Mesh Slicer

**ID:** `p039_geometry_kernel_csg_3d_mesh_slicer` | **Primary Stack:** `glam, rayon` | **Time Budget:** `1000 ms`

Implement a half-edge mesh kernel, Signed Distance Field (SDF) booleans via Marching Cubes, and planar slicing for 3D printing toolpaths.

- **Core Concepts:** Arena-backed half-edge topology, robust floating-point predicates, contour polygon offsetting, and STL/G-code I/O.
- **Stretch:** export valid G-code and preview layers in a wgpu viewer.
- **Architecture:** Combines exact 3D Signed Distance Field primitives (`Sphere`, `Box`) and CSG boolean combinators (`Union`, `Intersect`, `Subtract`) with central-difference normal estimation and 2D Marching Squares iso-contour case bitmasking and linearly interpolated edge segments.
- **Starter / Tests / Reference:** [`templates/tier2/p039_geometry_kernel_csg_3d_mesh_slicer.rs`](../templates/tier2/p039_geometry_kernel_csg_3d_mesh_slicer.rs) · [`tests/tier2/p039_geometry_kernel_csg_3d_mesh_slicer.rs`](../tests/tier2/p039_geometry_kernel_csg_3d_mesh_slicer.rs) · [`solutions/tier2/p039_geometry_kernel_csg_3d_mesh_slicer.rs`](../solutions/tier2/p039_geometry_kernel_csg_3d_mesh_slicer.rs)

### Exercises

1. Add polynomial smooth-union (`smin`) and rigid transform wrappers (`Translate`, `Rotate`) to `Sdf`.
2. Sample a 2D slice grid across `z = layer_z`, stitch Marching Squares segments into closed polygon loops, and compute winding orientation.
3. Implement 3D Marching Cubes (8-corner bitmask + edge lookup table) to export binary STL triangle meshes.
4. Use an arena-indexed half-edge mesh to validate manifoldness and compute mesh volume/surface area.

### Progressive Hints

<details><summary>Hint 1</summary>

For `Sdf::Subtract(a, b)`, evaluate `eval_sdf(a, p).max(-eval_sdf(b, p))`; negative values denote the interior.

</details>
<details><summary>Hint 2</summary>

Use central differences `(f(p+e) - f(p-e))` on each axis with `e = 1e-4` and normalize to get unit outward surface normals.

</details>
<details><summary>Hint 3</summary>

Encode the 4-bit Marching Squares mask consistently (bits 0=BL, 1=BR, 2=TR, 3=TL) and clamp linear edge interpolation to `[0.0, 1.0]`.

</details>

### References

- Inigo Quilez, 3D Distance Functions (iquilezles.org)
- Lorensen & Cline, Marching Cubes (SIGGRAPH 1987)
- Wikipedia / Bourke: Marching Squares Contour Extraction

**Try it:** `./catalogue/project_grader/pgrade init --project 39 && ./catalogue/project_grader/pgrade grade --project 39`

---

<a id="p040-package-manager-sat-dependency"></a>

## 40 — Package Manager & SAT Dependency Resolver

**ID:** `p040_package_manager_sat_dependency` | **Primary Stack:** `tokio, serde, semver` | **Time Budget:** `1000 ms`

Build a Cargo-style package manager that resolves SemVer version constraints using PubGrub/CDCL, writes deterministic lockfiles, and fetches archives.

- **Core Concepts:** Conflict-driven clause learning, human-readable incompatibility error chains, content hashing, and parallel async downloads.
- **Stretch:** support workspaces, feature unification, and offline local caches.
- **Architecture:** Implements SemVer `Version` parsing/ordering, conjunctive `Constraint` clauses (`*`, `=`, `>=`, `<`, `^`, `~`), and a recursive backtracking resolver that tries candidate versions in descending order so the newest globally compatible dependency graph is selected.
- **Starter / Tests / Reference:** [`templates/tier2/p040_package_manager_sat_dependency.rs`](../templates/tier2/p040_package_manager_sat_dependency.rs) · [`tests/tier2/p040_package_manager_sat_dependency.rs`](../tests/tier2/p040_package_manager_sat_dependency.rs) · [`solutions/tier2/p040_package_manager_sat_dependency.rs`](../solutions/tier2/p040_package_manager_sat_dependency.rs)

### Exercises

1. Replace chronological backtracking with PubGrub / CDCL conflict-driven clause learning and incompatibility tracking.
2. Format human-readable error chains explaining which two packages forced conflicting version constraints.
3. Emit deterministic lockfiles sorted by package name with SHA-256 content digests.
4. Add optional feature unification and dev-dependency separation to `Package`.

### Progressive Hints

<details><summary>Hint 1</summary>

Handle caret ranges carefully for pre-1.0 versions: `^1.2.3` caps at `<2.0.0`, `^0.2.3` caps at `<0.3.0`, and `^0.0.3` caps at `<0.0.4`.

</details>
<details><summary>Hint 2</summary>

Sort each package's published versions descending in `Registry::publish` so the first valid backtracking branch finds the newest solution.

</details>
<details><summary>Hint 3</summary>

When backtracking fails on a candidate, remove its key from `chosen` before trying the next older version.

</details>

### References

- Semantic Versioning 2.0.0 Specification
- Cargo Reference: Specifying Dependencies (Caret & Tilde Requirements)
- Natalie Weizenbaum, PubGrub: Next-Generation Version Solving

**Try it:** `./catalogue/project_grader/pgrade init --project 40 && ./catalogue/project_grader/pgrade grade --project 40`

---
