# Tier 1 — Educational Foundations

Each foundational project isolates one core pillar of Rust—zero-copy slices, enums, lifetimes, fearless concurrency, or shared mutable state—without hiding compiler diagnostics behind heavy macros.

> **Grader quick commands:** `./catalogue/project_grader/pgrade list --tier tier1` · `./catalogue/project_grader/pgrade init --tier tier1` · `./catalogue/project_grader/pgrade grade --tier tier1`

Back to [Master Catalogue Hub](../README.md) · [Hints](../HINTS.md) · [Exercises](../EXERCISES.md) · [References](../REFERENCES.md) · [Progress Tracker](../PROGRESS_TRACKER.md)

## Index

| Code | Project | Core Concepts | Stack | Files |
|---|---|---|---|---|
| `01` | [Binary Format Inspector (PNG Chunks or ELF Headers)](#p001-binary-format-inspector-png-chunks) | Zero-copy &[u8] slicing, endianness (u32::from_be_bytes), custom error enums, and ? propagation. | std only | [template](../templates/tier1/p001_binary_format_inspector_png_chunks.rs) · [tests](../tests/tier1/p001_binary_format_inspector_png_chunks.rs) · [solution](../solutions/tier1/p001_binary_format_inspector_png_chunks.rs) |
| `02` | [CHIP-8 Emulator](#p002-chip-8-emulator) | Exhaustive match over bit-masked nibbles, fixed arrays ([u8; 4096]), and wrapping arithmetic. | std core | [template](../templates/tier1/p002_chip_8_emulator.rs) · [tests](../tests/tier1/p002_chip_8_emulator.rs) · [solution](../solutions/tier1/p002_chip_8_emulator.rs) |
| `03` | [Zero-Copy Tokenizer & Expression Parser](#p003-zero-copy-tokenizer-expression) | Explicit lifetimes (Token<'a>), recursive enums with Box, custom iterators, and Vec - backed index arenas. | std only | [template](../templates/tier1/p003_zero_copy_tokenizer_expression.rs) · [tests](../tests/tier1/p003_zero_copy_tokenizer_expression.rs) · [solution](../solutions/tier1/p003_zero_copy_tokenizer_expression.rs) |
| `04` | [Multi-Threaded CPU Ray Tracer](#p004-multi-threaded-cpu-ray-tracer) | Benchmarking dyn Hittable vs. closed enum Shape dispatch, Copy math structs, and Send + Sync. | glam, rayon, image | [template](../templates/tier1/p004_multi_threaded_cpu_ray_tracer.rs) · [tests](../tests/tier1/p004_multi_threaded_cpu_ray_tracer.rs) · [solution](../solutions/tier1/p004_multi_threaded_cpu_ray_tracer.rs) |
| `05` | [Mini-Redis (Blocking TCP Key-Value Store)](#p005-mini-redis-blocking-tcp-key-value) | TcpListener, BufReader / BufWriter framing, Arc<RwLock<HashMap>>, and mpsc channels. | std::net only for v1 | [template](../templates/tier1/p005_mini_redis_blocking_tcp_key_value.rs) · [tests](../tests/tier1/p005_mini_redis_blocking_tcp_key_value.rs) · [solution](../solutions/tier1/p005_mini_redis_blocking_tcp_key_value.rs) |
| `06` | [High-Speed Text Search CLI & Interactive TUI](#p006-high-speed-text-search-cli) | clap CLI parsing, thiserror vs. anyhow, UTF-8 byte boundary safety, and immediate-mode TUI rendering. | clap, rayon, memmap2, ratatui | [template](../templates/tier1/p006_high_speed_text_search_cli.rs) · [tests](../tests/tier1/p006_high_speed_text_search_cli.rs) · [solution](../solutions/tier1/p006_high_speed_text_search_cli.rs) |
| `07` | [Typestate Protocol & Zero-Cost Builder Library](#p007-typestate-protocol-zero-cost) | Zero-sized marker types, PhantomData<T>, sealed traits, const generics, and GATs. | std only | [template](../templates/tier1/p007_typestate_protocol_zero_cost.rs) · [tests](../tests/tier1/p007_typestate_protocol_zero_cost.rs) · [solution](../solutions/tier1/p007_typestate_protocol_zero_cost.rs) |
| `08` | [Static Site Generator & Markdown Compiler](#p008-static-site-generator-markdown) | Recursive PathBuf / fs traversal, streaming event parsers, trait-based template rendering, and incremental hashing. | std, pulldown-cmark | [template](../templates/tier1/p008_static_site_generator_markdown.rs) · [tests](../tests/tier1/p008_static_site_generator_markdown.rs) · [solution](../solutions/tier1/p008_static_site_generator_markdown.rs) |
| `09` | [Huffman & LZ77 Compression Utility](#p009-huffman-lz77-compression-utility) | Bit-level reader/writer wrappers over Read / Write, BinaryHeap priority queues, and ring-buffer sliding windows. | std only | [template](../templates/tier1/p009_huffman_lz77_compression_utility.rs) · [tests](../tests/tier1/p009_huffman_lz77_compression_utility.rs) · [solution](../solutions/tier1/p009_huffman_lz77_compression_utility.rs) |
| `10` | [Git Internals Clone (Plumbing Commands)](#p010-git-internals-clone-plumbing) | Content-addressed SHA-1 storage, zlib stream framing, binary index parsing, and immutable DAG traversal. | std, flate2, sha1 | [template](../templates/tier1/p010_git_internals_clone_plumbing.rs) · [tests](../tests/tier1/p010_git_internals_clone_plumbing.rs) · [solution](../solutions/tier1/p010_git_internals_clone_plumbing.rs) |
| `11` | [Cron Job Scheduler & Process Supervisor](#p011-cron-job-scheduler-process) | std::process::Command, OS signal handling, monotonic Instant priority queues, and clean graceful shutdown. | std, ctrlc | [template](../templates/tier1/p011_cron_job_scheduler_process.rs) · [tests](../tests/tier1/p011_cron_job_scheduler_process.rs) · [solution](../solutions/tier1/p011_cron_job_scheduler_process.rs) |
| `12` | [Regular Expression Engine (Thompson NFA)](#p012-regular-expression-engine-thompson) | Arena-allocated state graphs, bitset active-state tracking, and safe UTF-8 char boundary iteration. | std only | [template](../templates/tier1/p012_regular_expression_engine_thompson.rs) · [tests](../tests/tier1/p012_regular_expression_engine_thompson.rs) · [solution](../solutions/tier1/p012_regular_expression_engine_thompson.rs) |
| `13` | [Streaming CSV & JSON Data Transformer](#p013-streaming-csv-json-data) | Reusable line buffers, zero-copy field iterators, state-machine quote escaping, and composable iterator adapters. | std only | [template](../templates/tier1/p013_streaming_csv_json_data.rs) · [tests](../tests/tier1/p013_streaming_csv_json_data.rs) · [solution](../solutions/tier1/p013_streaming_csv_json_data.rs) |
| `14` | [Terminal Spreadsheet & Formula Engine](#p014-terminal-spreadsheet-formula) | Directed Acyclic Graph (DAG) topological sorting, expression parsing, dirty-cell invalidation, and TUI state loops. | std, ratatui | [template](../templates/tier1/p014_terminal_spreadsheet_formula.rs) · [tests](../tests/tier1/p014_terminal_spreadsheet_formula.rs) · [solution](../solutions/tier1/p014_terminal_spreadsheet_formula.rs) |
| `15` | [Bit-Packed Bloom Filter & HyperLogLog Crate](#p015-bit-packed-bloom-filter) | Bitwise word packing, generic Hasher / BuildHasher traits, const generics, and statistical unit testing. | std only | [template](../templates/tier1/p015_bit_packed_bloom_filter.rs) · [tests](../tests/tier1/p015_bit_packed_bloom_filter.rs) · [solution](../solutions/tier1/p015_bit_packed_bloom_filter.rs) |
| `16` | [Local Password Manager & Encrypted Vault CLI](#p016-local-password-manager-encrypted) | Argon2id KDF, AEAD nonce management, scrubbing plaintext buffers on Drop via zeroize, and atomic file writes. | argon2, chacha20poly1305, zeroize | [template](../templates/tier1/p016_local_password_manager_encrypted.rs) · [tests](../tests/tier1/p016_local_password_manager_encrypted.rs) · [solution](../solutions/tier1/p016_local_password_manager_encrypted.rs) |
| `17` | [Procedural Image & Noise Processing Pipeline](#p017-procedural-image-noise-processing) | Flat 1D-indexed 2D image buffers, safe slice chunking (par_chunks_mut), and generic pixel traits. | rayon, image | [template](../templates/tier1/p017_procedural_image_noise_processing.rs) · [tests](../tests/tier1/p017_procedural_image_noise_processing.rs) · [solution](../solutions/tier1/p017_procedural_image_noise_processing.rs) |
| `18` | [HTTP/1.1 Web Server & Radix Router from Scratch](#p018-http-1-1-web-server-radix-router) | Byte-level header parsing, chunked transfer encoding, radix-trie ownership, and trait-based middleware chains. | std::net | [template](../templates/tier1/p018_http_1_1_web_server_radix_router.rs) · [tests](../tests/tier1/p018_http_1_1_web_server_radix_router.rs) · [solution](../solutions/tier1/p018_http_1_1_web_server_radix_router.rs) |
| `19` | [Unix Shell & Interactive Job-Control REPL](#p019-unix-shell-interactive-job-control) | Process spawning, pipe file-descriptor wiring, terminal raw mode, and signal forwarding (SIGINT / SIGTSTP). | std::process, rustix | [template](../templates/tier1/p019_unix_shell_interactive_job_control.rs) · [tests](../tests/tier1/p019_unix_shell_interactive_job_control.rs) · [solution](../solutions/tier1/p019_unix_shell_interactive_job_control.rs) |
| `20` | [Knuth-Plass Line Breaker & Minimal PDF Writer](#p020-knuth-plass-line-breaker-minimal) | Dynamic programming over box/glue/penalty streams, byte-offset cross-reference tables, and clean binary formatting. | std only | [template](../templates/tier1/p020_knuth_plass_line_breaker_minimal.rs) · [tests](../tests/tier1/p020_knuth_plass_line_breaker_minimal.rs) · [solution](../solutions/tier1/p020_knuth_plass_line_breaker_minimal.rs) |

<a id="p001-binary-format-inspector-png-chunks"></a>

## 01 — Binary Format Inspector (PNG Chunks or ELF Headers)

**ID:** `p001_binary_format_inspector_png_chunks` | **Primary Stack:** `std only` | **Time Budget:** `1000 ms`

Decode binary file headers and chunk structures without copying payload bytes into intermediate heap buffers.

- **Core Concepts:** Zero-copy &[u8] slicing, endianness (u32::from_be_bytes), custom error enums, and ? propagation.
- **Stretch:** validate PNG CRC32 checksums and stream from any impl Read.
- **Architecture:** Place zero-copy decoding types (`Chunk<'a>`, `PngError`) and the pure parser (`parse_png_chunks`, `crc32`) in `src/lib.rs` so they can be reused and unit-tested without filesystem I/O. Keep `src/main.rs` as a thin CLI wrapper that reads a file (or memory-maps it), calls `parse_png_chunks`, and pretty-prints chunk headers and sizes. Optional streaming support over `impl Read` belongs in a separate `src/stream.rs` module.
- **Starter / Tests / Reference:** [`templates/tier1/p001_binary_format_inspector_png_chunks.rs`](../templates/tier1/p001_binary_format_inspector_png_chunks.rs) · [`tests/tier1/p001_binary_format_inspector_png_chunks.rs`](../tests/tier1/p001_binary_format_inspector_png_chunks.rs) · [`solutions/tier1/p001_binary_format_inspector_png_chunks.rs`](../solutions/tier1/p001_binary_format_inspector_png_chunks.rs)

### Exercises

1. Add a `is_critical(&self) -> bool` helper checking bit 5 of `chunk_type[0]` (uppercase ASCII indicates critical PNG chunks).
2. Replace the bit-by-bit CRC32 loop with a lazily computed or `const` 256-entry lookup table and compare throughput.
3. Decode the `IHDR` payload into a strongly typed `Ihdr { width, height, bit_depth, color_type, .. }` struct.
4. Add a `ChunkIter<'a>` implementing `Iterator<Item = Result<Chunk<'a>, PngError>>` so callers can stop at `IEND` without allocating a `Vec`.

### Progressive Hints

<details><summary>Hint 1</summary>

Start by checking that the input starts with the exact 8-byte PNG signature before trying to decode any chunk fields.

</details>
<details><summary>Hint 2</summary>

Each PNG chunk is laid out in big-endian order as `length (4 B) | type (4 B) | data (length B) | crc (4 B)`; slice directly from `&'a [u8]` to avoid allocating payload copies.

</details>
<details><summary>Hint 3</summary>

Use `u32::from_be_bytes` and `checked_add(4)` before slicing so malformed lengths like `u32::MAX` return `Err(PngError::InvalidLength)` instead of panicking on overflow.

</details>

### References

- W3C PNG Specification (Third Edition) — Chunk Layout and CRC: https://www.w3.org/TR/png-3/#5Chunk-layout
- Rust std docs — `u32::from_be_bytes`: https://doc.rust-lang.org/std/primitive.u32.html#method.from_be_bytes
- RFC 2083 — PNG Portable Network Graphics Specification

**Try it:** `./catalogue/project_grader/pgrade init --project 01 && ./catalogue/project_grader/pgrade grade --project 01`

---

<a id="p002-chip-8-emulator"></a>

## 02 — CHIP-8 Emulator

**ID:** `p002_chip_8_emulator` | **Primary Stack:** `std core` | **Time Budget:** `1000 ms`

Implement the 4 KB memory map, 16 registers, timers, and ~35 opcodes of the classic CHIP-8 virtual machine.

- **Core Concepts:** Exhaustive match over bit-masked nibbles, fixed arrays ([u8; 4096]), and wrapping arithmetic.
- **Stretch:** upload the 64 × 32 framebuffer as a GPU texture in a wgpu window.
- **Architecture:** Keep the deterministic VM core (`Chip8`, memory map, registers, timers, and `step()`) in `src/lib.rs` with zero windowing or audio dependencies. Add a `src/font.rs` module for the built-in 4x5 hexadecimal sprite font loaded at `0x050`. Keep `src/main.rs` responsible for the host event loop, 60 Hz timer ticking, keypad input mapping, and rendering the `64x32` framebuffer.
- **Starter / Tests / Reference:** [`templates/tier1/p002_chip_8_emulator.rs`](../templates/tier1/p002_chip_8_emulator.rs) · [`tests/tier1/p002_chip_8_emulator.rs`](../tests/tier1/p002_chip_8_emulator.rs) · [`solutions/tier1/p002_chip_8_emulator.rs`](../solutions/tier1/p002_chip_8_emulator.rs)

### Exercises

1. Implement the remaining arithmetic opcodes `8XY1` (OR), `8XY3` (XOR), `8XY5` (SUB with borrow flag), `8XY6` (SHR), and `8XYE` (SHL).
2. Add the 16-key hexadecimal keypad state and implement `EX9E`, `EXA1`, and blocking `FX0A`.
3. Embed the classic 80-byte font sprites at `0x050` and implement `FX29` (LD F, Vx) and `FX33` (BCD).
4. Write a disassembly helper `disassemble(opcode: u16) -> String` for step-by-step trace debugging.

### Progressive Hints

<details><summary>Hint 1</summary>

Decode each 16-bit big-endian instruction by masking out its nibbles (`nnn`, `kk`, `x`, `y`, `n`) right after incrementing `pc` by 2.

</details>
<details><summary>Hint 2</summary>

Store the framebuffer as a flat `[bool; 64 * 32]` array and use XOR drawing for `DXYN`, setting `VF = 1` whenever any lit pixel flips off.

</details>
<details><summary>Hint 3</summary>

Use `wrapping_add` for `7XKK` and `overflowing_add` for `8XY4` so debug builds never panic on 8-bit register wraparound.

</details>

### References

- Cowgod's CHIP-8 Technical Reference v1.0: http://devernay.free.fr/hacks/chip8/C8TECH10.HTM
- Tobias V. Langhoff — Guide to making a CHIP-8 emulator
- Rust std docs — `u8::overflowing_add` and `u8::wrapping_add`

**Try it:** `./catalogue/project_grader/pgrade init --project 02 && ./catalogue/project_grader/pgrade grade --project 02`

---

<a id="p003-zero-copy-tokenizer-expression"></a>

## 03 — Zero-Copy Tokenizer & Expression Parser

**ID:** `p003_zero_copy_tokenizer_expression` | **Primary Stack:** `std only` | **Time Budget:** `1000 ms`

Build a lexer and recursive-descent parser for JSON, INI, or a mini-Lisp where tokens borrow slices directly from source text.

- **Core Concepts:** Explicit lifetimes (Token<'a>), recursive enums with Box, custom iterators, and Vec - backed index arenas.
- **Stretch:** attach byte-offset spans to AST nodes for formatted error diagnostics.
- **Architecture:** Put the lexer (`Token<'a>`, `tokenize`) in `src/lexer.rs`, the AST (`Expr`) and recursive-descent parser (`parse_expr`) in `src/parser.rs`, and `eval_expr` in `src/eval.rs`, re-exporting all public items from `src/lib.rs`. Keep `src/main.rs` as a REPL that reads lines, formats errors with source byte offsets, and prints evaluated results.
- **Starter / Tests / Reference:** [`templates/tier1/p003_zero_copy_tokenizer_expression.rs`](../templates/tier1/p003_zero_copy_tokenizer_expression.rs) · [`tests/tier1/p003_zero_copy_tokenizer_expression.rs`](../tests/tier1/p003_zero_copy_tokenizer_expression.rs) · [`solutions/tier1/p003_zero_copy_tokenizer_expression.rs`](../solutions/tier1/p003_zero_copy_tokenizer_expression.rs)

### Exercises

1. Extend the grammar with right-associative exponentiation (`^`) between unary minus and multiplication.
2. Add a `Vec`-backed arena AST (`struct Arena { nodes: Vec<Node> }`, `type NodeId = usize`) to eliminate per-node `Box` allocations.
3. Attach `Span { start: usize, end: usize }` to every `Expr` node and render a caret (`^`) underline under errors.
4. Implement a custom `Iterator<Item = Result<Token<'a>, ExprError>>` lexer to avoid collecting tokens into a `Vec`.

### Progressive Hints

<details><summary>Hint 1</summary>

Give `Token<'a>` a `lexeme: &'a str` slice pointing straight into the original input string plus a byte `offset` for diagnostics.

</details>
<details><summary>Hint 2</summary>

Encode operator precedence directly in the grammar: `parse_add` calls `parse_mul`, which calls `parse_unary`, which calls `parse_primary`.

</details>
<details><summary>Hint 3</summary>

Always check that no trailing unconsumed tokens remain after `parse_add` returns, so inputs like `1 + 2)` fail instead of silently truncating.

</details>

### References

- Bob Nystrom — Crafting Interpreters (Ch. 6: Parsing Expressions)
- The Rust Reference — Lifetimes and `Box<T>` recursive types
- matklad — Simple but Powerful Pratt Parsing

**Try it:** `./catalogue/project_grader/pgrade init --project 03 && ./catalogue/project_grader/pgrade grade --project 03`

---

<a id="p004-multi-threaded-cpu-ray-tracer"></a>

## 04 — Multi-Threaded CPU Ray Tracer

**ID:** `p004_multi_threaded_cpu_ray_tracer` | **Primary Stack:** `glam, rayon, image` | **Time Budget:** `1000 ms`

Render spheres, planes, reflections, and diffuse materials to an image file, then parallelize pixel evaluation across all CPU cores.

- **Core Concepts:** Benchmarking dyn Hittable vs. closed enum Shape dispatch, Copy math structs, and Send + Sync.
- **Stretch:** add a flat-array Bounding Volume Hierarchy (BVH).
- **Architecture:** Organize pure `Copy` math types (`Vec3`, `Ray`) in `src/math.rs`, scene primitives (`Shape`, `HitRecord`, `closest_hit`) in `src/scene.rs`, and shading/integrator logic (`trace_ray`) in `src/render.rs`, re-exported via `src/lib.rs`. Keep `src/main.rs` responsible for camera ray generation, dispatching pixel rows across worker threads (`rayon` or `std::thread::scope`), and writing PPM or PNG output.
- **Starter / Tests / Reference:** [`templates/tier1/p004_multi_threaded_cpu_ray_tracer.rs`](../templates/tier1/p004_multi_threaded_cpu_ray_tracer.rs) · [`tests/tier1/p004_multi_threaded_cpu_ray_tracer.rs`](../tests/tier1/p004_multi_threaded_cpu_ray_tracer.rs) · [`solutions/tier1/p004_multi_threaded_cpu_ray_tracer.rs`](../solutions/tier1/p004_multi_threaded_cpu_ray_tracer.rs)

### Exercises

1. Add a `Plane` variant to `Shape` and render a checkerboard floor beneath your spheres.
2. Implement shadow rays toward `light_dir` so spheres cast hard shadows onto each other and the floor.
3. Add recursive mirror reflections with a `max_depth` limit to avoid infinite bounce loops.
4. Parallelize scanline rendering using `std::thread::scope` and benchmark against single-threaded execution.

### Progressive Hints

<details><summary>Hint 1</summary>

Represent rays as `origin + t * dir` and solve the quadratic sphere equation using the `half_b` formulation to cut floating-point work in half.

</details>
<details><summary>Hint 2</summary>

Keep `Shape` as a closed `enum` rather than `Box<dyn Hittable>` so the inner intersection loop avoids vtable indirection and is trivially `Send + Sync`.

</details>
<details><summary>Hint 3</summary>

Reject hits closer than `t_min = 1e-4` (shadow acne guard) and return the outward unit normal `(point - center) / radius`.

</details>

### References

- Peter Shirley — Ray Tracing in One Weekend: https://raytracing.github.io/books/RayTracingInOneWeekend.html
- Rust std docs — `std::thread::scope`: https://doc.rust-lang.org/std/thread/fn.scope.html
- Rust crates: `glam`, `rayon`, `image`

**Try it:** `./catalogue/project_grader/pgrade init --project 04 && ./catalogue/project_grader/pgrade grade --project 04`

---

<a id="p005-mini-redis-blocking-tcp-key-value"></a>

## 05 — Mini-Redis (Blocking TCP Key-Value Store)

**ID:** `p005_mini_redis_blocking_tcp_key_value` | **Primary Stack:** `std::net only for v1` | **Time Budget:** `1000 ms`

Build a networked key-value server supporting GET, SET, DEL, and TTL expiration using a fixed- size thread pool.

- **Core Concepts:** TcpListener, BufReader / BufWriter framing, Arc<RwLock<HashMap>>, and mpsc channels.
- **Stretch:** implement RESP2 so redis-cli talks to your server natively.
- **Architecture:** Isolate the protocol parser and TTL-aware `KvStore` in `src/lib.rs` (with an injectable timestamp for deterministic tests). Add a `src/pool.rs` fixed-size thread pool backed by `mpsc::channel` and `src/server.rs` handling `TcpListener`, `BufReader`/`BufWriter` framing, and `Arc<RwLock<KvStore>>`. Keep `src/main.rs` strictly for CLI flags (bind address, worker count) and startup.
- **Starter / Tests / Reference:** [`templates/tier1/p005_mini_redis_blocking_tcp_key_value.rs`](../templates/tier1/p005_mini_redis_blocking_tcp_key_value.rs) · [`tests/tier1/p005_mini_redis_blocking_tcp_key_value.rs`](../tests/tier1/p005_mini_redis_blocking_tcp_key_value.rs) · [`solutions/tier1/p005_mini_redis_blocking_tcp_key_value.rs`](../solutions/tier1/p005_mini_redis_blocking_tcp_key_value.rs)

### Exercises

1. Add an `EXPIRE key secs` and `TTL key` command returning remaining whole seconds or `-1` / `-2` like Redis.
2. Implement a RESP2 encoder/decoder (`+OK\r\n`, `$len\r\n...\r\n`, `*count\r\n...`) so `redis-cli` can connect.
3. Wrap `KvStore` in `Arc<RwLock<KvStore>>` and spawn a small fixed-size worker pool over `TcpListener`.
4. Add an optional append-only command log (AOF) that replays `SET`/`DEL` commands on startup.

### Progressive Hints

<details><summary>Hint 1</summary>

Store `expires_at_ms: Option<u64>` alongside each value so you can check expiration lazily on `GET`/`DEL` without requiring a background reaper thread.

</details>
<details><summary>Hint 2</summary>

Pass `now_ms: u64` into store methods so unit tests can fast-forward time deterministically without `thread::sleep`.

</details>
<details><summary>Hint 3</summary>

When removing expired entries during `GET`, be careful with `RwLock` upgrades: check or remove under a write lock, or keep lazy expiration behind `write()`.

</details>

### References

- Redis Serialization Protocol (RESP2) Specification: https://redis.io/docs/reference/protocol-spec/
- The Rust Programming Language — Ch. 20: Building a Multithreaded Web Server
- Rust std docs — `std::sync::RwLock` and `std::net::TcpListener`

**Try it:** `./catalogue/project_grader/pgrade init --project 05 && ./catalogue/project_grader/pgrade grade --project 05`

---

<a id="p006-high-speed-text-search-cli"></a>

## 06 — High-Speed Text Search CLI & Interactive TUI

**ID:** `p006_high_speed_text_search_cli` | **Primary Stack:** `clap, rayon, memmap2, ratatui` | **Time Budget:** `1000 ms`

Build a mini- ripgrep file searcher with colored matches and an interactive terminal dashboard for live logs or processes.

- **Core Concepts:** clap CLI parsing, thiserror vs. anyhow, UTF-8 byte boundary safety, and immediate-mode TUI rendering.
- **Stretch:** implement Two-Way substring search yourself.
- **Architecture:** Keep the linear-time substring matcher (`find_bytes`, `search_lines`, `Match<'a>`) in `src/lib.rs` with zero terminal or filesystem coupling. Add `src/walk.rs` for recursive directory traversal and ignore filtering, and `src/tui.rs` for optional interactive log browsing. Keep `src/main.rs` focused on CLI argument parsing and ANSI-highlighted output formatting.
- **Starter / Tests / Reference:** [`templates/tier1/p006_high_speed_text_search_cli.rs`](../templates/tier1/p006_high_speed_text_search_cli.rs) · [`tests/tier1/p006_high_speed_text_search_cli.rs`](../tests/tier1/p006_high_speed_text_search_cli.rs) · [`solutions/tier1/p006_high_speed_text_search_cli.rs`](../solutions/tier1/p006_high_speed_text_search_cli.rs)

### Exercises

1. Implement a `find_all_bytes(haystack: &[u8], needle: &[u8]) -> Vec<usize>` returning every match offset on a line.
2. Benchmark KMP against naive scanning and Boyer-Moore-Horspool on a large text corpus.
3. Add Unicode case-folding support and verify byte offsets still align with char boundaries.
4. Add optional context lines (`-C N` before/after) around each matching line.

### Progressive Hints

<details><summary>Hint 1</summary>

Operating directly on raw UTF-8 byte slices (`&[u8]`) works cleanly for exact substring search because UTF-8 is self-synchronizing—a valid match can never start mid-character.

</details>
<details><summary>Hint 2</summary>

Build the KMP longest-prefix-suffix (`lps`) table once per pattern so worst-case search stays `O(n + m)` even on pathological inputs like `aaa...ab`.

</details>
<details><summary>Hint 3</summary>

Handle empty patterns explicitly before calling `find_bytes`, and return borrowed `&'a str` line slices to avoid allocating matching lines.

</details>

### References

- Knuth-Morris-Pratt (KMP) String Matching Algorithm — CLRS Ch. 32.4
- BurntSushi — ripgrep design and fast byte searching: https://blog.burntsushi.net/ripgrep/
- Rust crates: `memchr`, `clap`, `ratatui`, `rayon`

**Try it:** `./catalogue/project_grader/pgrade init --project 06 && ./catalogue/project_grader/pgrade grade --project 06`

---

<a id="p007-typestate-protocol-zero-cost"></a>

## 07 — Typestate Protocol & Zero-Cost Builder Library

**ID:** `p007_typestate_protocol_zero_cost` | **Primary Stack:** `std only` | **Time Budget:** `1000 ms`

Design a reusable crate—such as a compile-time checked HTTP builder or fixed-dimension matrix library—where invalid usage fails to compile.

- **Core Concepts:** Zero-sized marker types, PhantomData<T>, sealed traits, const generics, and GATs.
- **Stretch:** write rustdoc compile_fail tests proving illegal transitions are rejected.
- **Architecture:** Expose the entire typestate builder (`RequestBuilder<M, U>`, marker structs `NoMethod`/`HasMethod`/`NoUrl`/`HasUrl`, and `HttpRequest`) as a pure library crate in `src/lib.rs`. Optionally seal state traits in a private `mod sealed` so downstream crates cannot fabricate invalid states. Pair the library with `doctests` including `compile_fail` examples proving illegal transitions are rejected at compile time.
- **Starter / Tests / Reference:** [`templates/tier1/p007_typestate_protocol_zero_cost.rs`](../templates/tier1/p007_typestate_protocol_zero_cost.rs) · [`tests/tier1/p007_typestate_protocol_zero_cost.rs`](../tests/tier1/p007_typestate_protocol_zero_cost.rs) · [`solutions/tier1/p007_typestate_protocol_zero_cost.rs`](../solutions/tier1/p007_typestate_protocol_zero_cost.rs)

### Exercises

1. Add a `HasBody` marker or a `BodyRequired` state that enforces `Content-Type` whenever a body is attached.
2. Introduce a private `sealed::MethodState` trait bound on `M` so external users cannot pass arbitrary types as markers.
3. Write a `/// ```compile_fail` rustdoc test verifying `RequestBuilder::new().method("GET").build()` fails to compile.
4. Implement a second typestate example: a compile-time checked `Matrix<const R: usize, const C: usize>` supporting type-safe multiplication.

### Progressive Hints

<details><summary>Hint 1</summary>

Use zero-sized marker structs (`struct NoMethod;`) stored inside `PhantomData<(M, U)>` so the compiler tracks state transitions with zero runtime memory overhead.

</details>
<details><summary>Hint 2</summary>

Implement state-agnostic methods (`header`, `body`, `method`, `url`) on `impl<M, U> RequestBuilder<M, U>`, and restrict `build(self)` strictly to `impl RequestBuilder<HasMethod, HasUrl>`.

</details>
<details><summary>Hint 3</summary>

Because `method` and `url` take `self` by value and return a new parameterized `RequestBuilder`, Rust moves the fields in place without cloning.

</details>

### References

- The Embedded Rust Book — Static Guarantees & Typestate Pattern: https://docs.rust-embedded.org/book/static-guarantees/typestate-programming.html
- Rust API Guidelines — Sealed Traits (C-SEALED): https://rust-lang.github.io/api-guidelines/future-proofing.html
- Rust std docs — `std::marker::PhantomData`

**Try it:** `./catalogue/project_grader/pgrade init --project 07 && ./catalogue/project_grader/pgrade grade --project 07`

---

<a id="p008-static-site-generator-markdown"></a>

## 08 — Static Site Generator & Markdown Compiler

**ID:** `p008_static_site_generator_markdown` | **Primary Stack:** `std, pulldown-cmark` | **Time Budget:** `1000 ms`

Convert a directory of Markdown posts with TOML/YAML frontmatter into a styled static website with RSS feeds and tag pages.

- **Core Concepts:** Recursive PathBuf / fs traversal, streaming event parsers, trait-based template rendering, and incremental hashing.
- **Stretch:** add a file-watcher dev server with live browser reload.
- **Architecture:** Keep frontmatter parsing (`parse_frontmatter`, `Document<'a>`) and block/inline Markdown compilation (`render_markdown`) in `src/lib.rs`. Add `src/site.rs` for recursive directory scanning, tag index aggregation, and RSS XML generation, and `src/template.rs` for layout wrapping. Keep `src/main.rs` as a thin build driver taking input/output directory paths.
- **Starter / Tests / Reference:** [`templates/tier1/p008_static_site_generator_markdown.rs`](../templates/tier1/p008_static_site_generator_markdown.rs) · [`tests/tier1/p008_static_site_generator_markdown.rs`](../tests/tier1/p008_static_site_generator_markdown.rs) · [`solutions/tier1/p008_static_site_generator_markdown.rs`](../solutions/tier1/p008_static_site_generator_markdown.rs)

### Exercises

1. Support Markdown links `[text](url)` while rejecting `javascript:` URLs for safety.
2. Add fenced code block parsing (```` ```lang ... ``` ````) emitting `<pre><code class="language-lang">`.
3. Generate an RSS 2.0 XML feed from a slice of parsed `Document` values sorted by `date`.
4. Track content hashes per source file and skip re-rendering unchanged pages during incremental builds.

### Progressive Hints

<details><summary>Hint 1</summary>

Use `strip_prefix("---\n")` and `strip_prefix("---\r\n")` to detect frontmatter cleanly, passing the full input through as `body` when absent.

</details>
<details><summary>Hint 2</summary>

Borrow keys, values, and body slices directly from `&'a str` in `Document<'a>` so frontmatter parsing performs no per-field string allocations.

</details>
<details><summary>Hint 3</summary>

Always HTML-escape `&`, `<`, and `>` inside both regular text and inline `<code>`/`<strong>` spans to prevent broken markup or script injection.

</details>

### References

- CommonMark Specification: https://spec.commonmark.org/
- RSS 2.0 Specification: https://www.rssboard.org/rss-specification
- Rust crates: `pulldown-cmark`, `toml`, `walkdir`

**Try it:** `./catalogue/project_grader/pgrade init --project 08 && ./catalogue/project_grader/pgrade grade --project 08`

---

<a id="p009-huffman-lz77-compression-utility"></a>

## 09 — Huffman & LZ77 Compression Utility

**ID:** `p009_huffman_lz77_compression_utility` | **Primary Stack:** `std only` | **Time Budget:** `1000 ms`

Implement lossless file compression and decompression from scratch, packing variable-length Huffman codes and LZ77 back-references.

- **Core Concepts:** Bit-level reader/writer wrappers over Read / Write, BinaryHeap priority queues, and ring-buffer sliding windows.
- **Stretch:** verify round-trip identity on random byte streams using proptest.
- **Architecture:** Keep the pure compression codecs (`LzToken`, `lz77_compress`, `lz77_decompress`) in `src/lz77.rs` and an optional Huffman coder in `src/huffman.rs` with bit-level I/O wrappers in `src/bitstream.rs`, all re-exported from `src/lib.rs`. Keep `src/main.rs` as a CLI supporting `compress`/`decompress` subcommands over files or stdin/stdout.
- **Starter / Tests / Reference:** [`templates/tier1/p009_huffman_lz77_compression_utility.rs`](../templates/tier1/p009_huffman_lz77_compression_utility.rs) · [`tests/tier1/p009_huffman_lz77_compression_utility.rs`](../tests/tier1/p009_huffman_lz77_compression_utility.rs) · [`solutions/tier1/p009_huffman_lz77_compression_utility.rs`](../solutions/tier1/p009_huffman_lz77_compression_utility.rs)

### Exercises

1. Implement a binary serializer/deserializer packing `LzToken` streams into bytes using a 1-bit flag per token.
2. Replace the naive linear window search with a 3-byte hash table chain for much faster compression on large files.
3. Add a Huffman encoder using `std::collections::BinaryHeap<Reverse<Node>>` and chain it after LZ77 (DEFLATE-style).
4. Write a round-trip fuzz/property test across empty, repetitive, all-unique, and pseudo-random byte vectors.

### Progressive Hints

<details><summary>Hint 1</summary>

Scan backwards up to `window_size` bytes from `pos` looking for the longest byte run of at least 3 bytes; otherwise emit `LzToken::Literal(input[pos])`.

</details>
<details><summary>Hint 2</summary>

When decompressing `LzToken::Match { dist, len }`, copy one byte at a time (`out.push(out[out.len() - dist])`) so overlapping run-length matches (`len > dist`) work automatically.

</details>
<details><summary>Hint 3</summary>

Always validate `dist > 0 && dist <= out.len()` before indexing so corrupted streams return `Err` instead of panicking or underflowing `usize`.

</details>

### References

- RFC 1951 — DEFLATE Compressed Data Format Specification (LZ77 + Huffman)
- Ziv & Lempel (1977) — A Universal Algorithm for Sequential Data Compression
- Rust std docs — `std::collections::BinaryHeap`

**Try it:** `./catalogue/project_grader/pgrade init --project 09 && ./catalogue/project_grader/pgrade grade --project 09`

---

<a id="p010-git-internals-clone-plumbing"></a>

## 10 — Git Internals Clone (Plumbing Commands)

**ID:** `p010_git_internals_clone_plumbing` | **Primary Stack:** `std, flate2, sha1` | **Time Budget:** `1000 ms`

Recreate Git's core object store— init, hash-object, cat-file, write-tree, and commit-tree —compatible with real git.

- **Core Concepts:** Content-addressed SHA-1 storage, zlib stream framing, binary index parsing, and immutable DAG traversal.
- **Stretch:** implement packfile delta decompression and git clone over HTTP.
- **Architecture:** Place pure-`std` object framing (`ObjectKind`, `format_object`, `parse_object`), FIPS 180-4 `sha1`, and `hex_encode` in `src/object.rs` and re-export them from `src/lib.rs`. Add `src/store.rs` for zlib-compressed `.git/objects/xx/yyyy...` reads/writes and `src/tree.rs` for recursive tree serialization. Keep `src/main.rs` focused on dispatching plumbing subcommands (`init`, `hash-object`, `cat-file`, `write-tree`, `commit-tree`).
- **Starter / Tests / Reference:** [`templates/tier1/p010_git_internals_clone_plumbing.rs`](../templates/tier1/p010_git_internals_clone_plumbing.rs) · [`tests/tier1/p010_git_internals_clone_plumbing.rs`](../tests/tier1/p010_git_internals_clone_plumbing.rs) · [`solutions/tier1/p010_git_internals_clone_plumbing.rs`](../solutions/tier1/p010_git_internals_clone_plumbing.rs)

### Exercises

1. Verify `parse_object` returns a zero-copy slice borrowing directly from the input buffer without allocating.
2. Implement Git tree entry formatting (`<mode> <name>\0<20-byte raw sha1>`) sorted by Git's directory sorting rules.
3. Write a commit object builder referencing a tree SHA, optional parent SHA, author/committer lines, and message.
4. Add zlib compression/decompression (`flate2`) to read and write real objects inside a temporary `.git/objects/` directory.

### Progressive Hints

<details><summary>Hint 1</summary>

Git hashes the exact byte sequence `<kind> <byte_len>\0<payload>`, where `<byte_len>` is the decimal ASCII length of the uncompressed payload.

</details>
<details><summary>Hint 2</summary>

SHA-1 appends a single `0x80` bit byte, zero-pads until `len % 64 == 56`, then appends the original message length in bits as a big-endian `u64`.

</details>
<details><summary>Hint 3</summary>

Cross-check your output against real Git with `printf 'hello\n' | git hash-object --stdin` (`ce013625030ba8dba906f756967f9e9ca394464a`).

</details>

### References

- Pro Git Book — Ch. 10.2: Git Objects: https://git-scm.com/book/en/v2/Git-Internals-Git-Objects
- FIPS PUB 180-4 — Secure Hash Standard (SHA-1)
- Rust crates: `flate2`, `sha1`

**Try it:** `./catalogue/project_grader/pgrade init --project 10 && ./catalogue/project_grader/pgrade grade --project 10`

---

<a id="p011-cron-job-scheduler-process"></a>

## 11 — Cron Job Scheduler & Process Supervisor

**ID:** `p011_cron_job_scheduler_process` | **Primary Stack:** `std, ctrlc` | **Time Budget:** `1000 ms`

Write a daemon that parses cron expressions, spawns child processes with timeouts, captures stdout/stderr, and restarts crashed workers with backoff.

- **Core Concepts:** std::process::Command, OS signal handling, monotonic Instant priority queues, and clean graceful shutdown.
- **Stretch:** add Unix domain socket IPC so a CLI client can inspect and reload jobs live.
- **Architecture:** Isolate the schedule parser and matcher (`CronTime`, `CronExpr`) in `src/cron.rs` and re-export them from `src/lib.rs`. Place child process spawning, timeout enforcement, stdout/stderr capture, and exponential backoff logic in `src/supervisor.rs`. Keep `src/main.rs` running the monotonic `Instant` sleep loop with graceful signal shutdown.
- **Starter / Tests / Reference:** [`templates/tier1/p011_cron_job_scheduler_process.rs`](../templates/tier1/p011_cron_job_scheduler_process.rs) · [`tests/tier1/p011_cron_job_scheduler_process.rs`](../tests/tier1/p011_cron_job_scheduler_process.rs) · [`solutions/tier1/p011_cron_job_scheduler_process.rs`](../solutions/tier1/p011_cron_job_scheduler_process.rs)

### Exercises

1. Implement `next_match(&self, after: CronTime) -> CronTime` to compute the next firing minute across day/month/year boundaries.
2. Support named weekday and month aliases (`MON`-`SUN`, `JAN`-`DEC`) case-insensitively.
3. Write a process runner using `std::process::Command` that captures output and kills children exceeding a timeout.
4. Implement exponential backoff delay calculation (`min(base * 2^attempt, cap)`) for repeatedly crashing jobs.

### Progressive Hints

<details><summary>Hint 1</summary>

Compile each of the 5 cron fields (`minute`, `hour`, `dom`, `month`, `dow`) into a dense `Vec<bool>` lookup table so `matches()` runs in constant O(1) time.

</details>
<details><summary>Hint 2</summary>

Split each comma-separated item on `/` first to extract an optional step, then handle `*`, `start-end`, or a single value within field bounds.

</details>
<details><summary>Hint 3</summary>

Guard against `step == 0` (which would cause an infinite loop) and check `min <= start <= end <= max` during parsing.

</details>

### References

- POSIX `crontab(5)` Specification: https://pubs.opengroup.org/onlinepubs/9699919799/utilities/crontab.html
- Rust std docs — `std::process::Command` and `std::time::Instant`
- Rust crates: `ctrlc`, `cron`

**Try it:** `./catalogue/project_grader/pgrade init --project 11 && ./catalogue/project_grader/pgrade grade --project 11`

---

<a id="p012-regular-expression-engine-thompson"></a>

## 12 — Regular Expression Engine (Thompson NFA)

**ID:** `p012_regular_expression_engine_thompson` | **Primary Stack:** `std only` | **Time Budget:** `1000 ms`

Compile regex patterns (concatenation, alternation, Kleene star, character classes) into a non- deterministic finite automaton with linear-time matching.

- **Core Concepts:** Arena-allocated state graphs, bitset active-state tracking, and safe UTF-8 char boundary iteration.
- **Stretch:** add lazy DFA caching so hot patterns execute at near- regex crate speeds.
- **Architecture:** Implement the regex parser/NFA compiler and simulator (`Regex`, `RegexError`) inside `src/lib.rs` using an arena `Vec<State>` indexed by `usize`. Separate the parser/compiler from the executor (`src/compiler.rs`, `src/nfa.rs`) as features grow (character classes, lazy DFA cache). Keep `src/main.rs` as a small grep-like CLI reading patterns and stdin lines.
- **Starter / Tests / Reference:** [`templates/tier1/p012_regular_expression_engine_thompson.rs`](../templates/tier1/p012_regular_expression_engine_thompson.rs) · [`tests/tier1/p012_regular_expression_engine_thompson.rs`](../tests/tier1/p012_regular_expression_engine_thompson.rs) · [`solutions/tier1/p012_regular_expression_engine_thompson.rs`](../solutions/tier1/p012_regular_expression_engine_thompson.rs)

### Exercises

1. Add character classes (`[a-z]`, `[^0-9]`) and backslash escapes (`\d`, `\w`, `\.`, `\|`).
2. Support unanchored substring matching (`find(&self, text: &str) -> Option<(usize, usize)>`) by injecting `Start` at every input position.
3. Add a lazy DFA transition cache keyed by the sorted active NFA state set and benchmark against NFA simulation.
4. Verify `is_match` handles multi-byte UTF-8 characters properly across literals and `.` wildcards.

### Progressive Hints

<details><summary>Hint 1</summary>

Store NFA states in a `Vec<State>` indexed by `usize` instead of `Rc<RefCell<_>>` graphs; dangling transitions are patched once the target state index is known.

</details>
<details><summary>Hint 2</summary>

Use recursive descent for `alt ('|') -> concat -> repeat ('*'|'+'|'?') -> atom` so precedence works cleanly without a separate shunting-yard pass.

</details>
<details><summary>Hint 3</summary>

During simulation, track a generation counter (`seen: Vec<u32>`) to deduplicate epsilon-closure expansions in O(1) without clearing a `HashSet` per character.

</details>

### References

- Russ Cox — Regular Expression Matching Can Be Simple And Fast: https://swtch.com/~rsc/regexp/regexp1.html
- Ken Thompson (1968) — Regular Expression Search Algorithm
- Rust `regex-automata` crate architecture documentation

**Try it:** `./catalogue/project_grader/pgrade init --project 12 && ./catalogue/project_grader/pgrade grade --project 12`

---

<a id="p013-streaming-csv-json-data"></a>

## 13 — Streaming CSV & JSON Data Transformer

**ID:** `p013_streaming_csv_json_data` | **Primary Stack:** `std only` | **Time Budget:** `1000 ms`

Build a multi-gigabyte streaming filter, projection, and aggregation CLI (mini-jq/xsv) that processes records with constant memory.

- **Core Concepts:** Reusable line buffers, zero-copy field iterators, state-machine quote escaping, and composable iterator adapters.
- **Stretch:** support parallel chunked processing with ordered output merging.
- **Architecture:** Keep the RFC 4180 state-machine parser (`parse_csv`, `parse_csv_line`, `CsvError`) in `src/lib.rs` so it can be called on slices or streaming readers. Add `src/transform.rs` for column projection, predicate filtering, and streaming aggregation (count/sum/group-by). Keep `src/main.rs` wired to `BufRead` line/record reuse for constant-memory multi-GB processing.
- **Starter / Tests / Reference:** [`templates/tier1/p013_streaming_csv_json_data.rs`](../templates/tier1/p013_streaming_csv_json_data.rs) · [`tests/tier1/p013_streaming_csv_json_data.rs`](../tests/tier1/p013_streaming_csv_json_data.rs) · [`solutions/tier1/p013_streaming_csv_json_data.rs`](../solutions/tier1/p013_streaming_csv_json_data.rs)

### Exercises

1. Build a streaming `CsvReader<R: BufRead>` that reuses a single `String` buffer and yields records without reading the whole file into memory.
2. Implement column projection by header name (`--select id,email`) and numeric aggregation (`sum`, `avg`, `min`, `max`).
3. Write a strict RFC 4180 serializer `format_csv_row(fields: &[&str]) -> String` that quotes only fields needing escaping.
4. Add a minimal streaming JSON Lines (NDJSON) emitter converting each CSV row into a JSON object.

### Progressive Hints

<details><summary>Hint 1</summary>

Model quoting explicitly with a small state machine (`in_quotes`, `after_quote`, `field_started`) so commas and newlines inside quotes behave strictly per RFC 4180.

</details>
<details><summary>Hint 2</summary>

Use `chars.peek()` when inside quotes to distinguish an escaped `""` (append literal `"`) from a closing quote.

</details>
<details><summary>Hint 3</summary>

Handle both `\r\n` and `\n` line endings and preserve trailing empty fields like `a,b,` by tracking `field_started`.

</details>

### References

- RFC 4180 — Common Format and MIME Type for Comma-Separated Values (CSV) Files
- Rust `csv` crate tutorial & `csv-core` state-machine design
- Rust std docs — `std::io::BufRead::read_line` and `std::mem::take`

**Try it:** `./catalogue/project_grader/pgrade init --project 13 && ./catalogue/project_grader/pgrade grade --project 13`

---

<a id="p014-terminal-spreadsheet-formula"></a>

## 14 — Terminal Spreadsheet & Formula Engine

**ID:** `p014_terminal_spreadsheet_formula` | **Primary Stack:** `std, ratatui` | **Time Budget:** `1000 ms`

Create an interactive terminal spreadsheet supporting cell references, ranges, topological recalculation, and circular-dependency detection.

- **Core Concepts:** Directed Acyclic Graph (DAG) topological sorting, expression parsing, dirty-cell invalidation, and TUI state loops.
- **Stretch:** add undo/redo command history and CSV import/export.
- **Architecture:** Keep the pure formula parser, coordinate utilities, and DAG evaluator (`Sheet`, `SheetError`) in `src/lib.rs` with zero terminal UI dependencies. Add `src/tui.rs` for grid rendering, cursor movement, and cell editing state. Keep `src/main.rs` responsible for terminal raw mode lifecycle and the event loop.
- **Starter / Tests / Reference:** [`templates/tier1/p014_terminal_spreadsheet_formula.rs`](../templates/tier1/p014_terminal_spreadsheet_formula.rs) · [`tests/tier1/p014_terminal_spreadsheet_formula.rs`](../tests/tier1/p014_terminal_spreadsheet_formula.rs) · [`solutions/tier1/p014_terminal_spreadsheet_formula.rs`](../solutions/tier1/p014_terminal_spreadsheet_formula.rs)

### Exercises

1. Add `AVG(A1:A5)`, `MIN(A1:A5)`, and `MAX(A1:A5)` range functions alongside `SUM`.
2. Track reverse dependency edges (`dependents: HashMap<String, Vec<String>>`) so editing one cell only invalidates downstream dirty cells.
3. Add undo/redo history using a command enum (`SetCell { coord, old, new }`).
4. Implement CSV import and export preserving both formulas and evaluated display values.

### Progressive Hints

<details><summary>Hint 1</summary>

Normalize cell coordinates to uppercase and parse multi-letter columns (`A` = 1, `Z` = 26, `AA` = 27) via base-26 accumulation.

</details>
<details><summary>Hint 2</summary>

Use 3-state DFS evaluation: `memo` holds finished values, `visiting` holds the active recursion stack—encountering a key in `visiting` immediately reports `SheetError::Cycle`.

</details>
<details><summary>Hint 3</summary>

Always remove a cell from `visiting` only after its sub-expression succeeds (or clear/unwind via `?` since evaluation aborts on the first error).

</details>

### References

- CLRS — Topological Sort & Cycle Detection via 3-Color DFS (Ch. 22.3–22.4)
- Rust std docs — `std::collections::BTreeMap`
- Rust crates: `ratatui`, `crossterm`

**Try it:** `./catalogue/project_grader/pgrade init --project 14 && ./catalogue/project_grader/pgrade grade --project 14`

---

<a id="p015-bit-packed-bloom-filter"></a>

## 15 — Bit-Packed Bloom Filter & HyperLogLog Crate

**ID:** `p015_bit_packed_bloom_filter` | **Primary Stack:** `std only` | **Time Budget:** `1000 ms`

Implement space-efficient probabilistic data structures—Bloom filter, Cuckoo filter, and HyperLogLog —as a documented library crate.

- **Core Concepts:** Bitwise word packing, generic Hasher / BuildHasher traits, const generics, and statistical unit testing.
- **Stretch:** benchmark false-positive rates and throughput with criterion.
- **Architecture:** Expose `BloomFilter` (and sibling probabilistic sets such as `HyperLogLog` and `CuckooFilter`) directly from `src/lib.rs` as a documented, `#![no_std]`-friendly library crate. Group hashing helpers cleanly in `src/hash.rs` and statistical property tests in `tests/`. Add optional `criterion` benchmarks under `benches/` to measure throughput and empirical false-positive rates.
- **Starter / Tests / Reference:** [`templates/tier1/p015_bit_packed_bloom_filter.rs`](../templates/tier1/p015_bit_packed_bloom_filter.rs) · [`tests/tier1/p015_bit_packed_bloom_filter.rs`](../tests/tier1/p015_bit_packed_bloom_filter.rs) · [`solutions/tier1/p015_bit_packed_bloom_filter.rs`](../solutions/tier1/p015_bit_packed_bloom_filter.rs)

### Exercises

1. Add `BloomFilter::from_fp_rate(expected_items: usize, fp_rate: f64) -> Self` computing optimal `m` and `k`.
2. Implement `estimated_fp_rate(&self, inserted: usize) -> f64` and `union(&self, other: &Self)` via bitwise OR.
3. Implement a companion `HyperLogLog<const P: usize>` cardinality estimator using leading-zero counts.
4. Make the filter generic over `H: BuildHasher` so callers can swap in `xxhash`, `ahash`, or `SipHash`.

### Progressive Hints

<details><summary>Hint 1</summary>

Pack 64 bits per `u64` word: bit `i` lives at `words[i / 64]` with mask `1u64 << (i % 64)`.

</details>
<details><summary>Hint 2</summary>

Use Kirsch-Mitzenmacher double hashing (`(h1 + k * h2) % m`) with an odd `h2` (`h2 | 1`) so you only compute two hashes regardless of `num_hashes`.

</details>
<details><summary>Hint 3</summary>

Never store raw hashes using `DefaultHasher` if serialized across runs—use a deterministic hash like FNV-1a + `splitmix64` (or let callers inject a `BuildHasher`).

</details>

### References

- Kirsch & Mitzenmacher (2006) — Less Hashing, Same Performance: Building a Better Bloom Filter
- Flajolet et al. (2007) — HyperLogLog: the analysis of a near-optimal cardinality estimation algorithm
- Rust std docs — `u64::count_ones` and `std::hash::BuildHasher`

**Try it:** `./catalogue/project_grader/pgrade init --project 15 && ./catalogue/project_grader/pgrade grade --project 15`

---

<a id="p016-local-password-manager-encrypted"></a>

## 16 — Local Password Manager & Encrypted Vault CLI

**ID:** `p016_local_password_manager_encrypted` | **Primary Stack:** `argon2, chacha20poly1305, zeroize` | **Time Budget:** `1000 ms`

Store secrets in a single encrypted file unlocked by a master passphrase using memory-hard key derivation and authenticated encryption.

- **Core Concepts:** Argon2id KDF, AEAD nonce management, scrubbing plaintext buffers on Drop via zeroize, and atomic file writes.
- **Stretch:** add auto-clearing clipboard support and TOTP generation.
- **Architecture:** Separate secret handling and authenticated encryption (`SecretBytes`, `VaultEnvelope`, `seal`, `open`) in `src/crypto.rs`, vault record serialization in `src/vault.rs`, and atomic write-rename persistence in `src/storage.rs`, re-exported via `src/lib.rs`. Keep `src/main.rs` focused on passphrase prompting and CLI subcommands. Always swap the educational pure-`std` primitive for audited crates (`argon2`, `chacha20poly1305`, `zeroize`) before any real-world use.
- **Starter / Tests / Reference:** [`templates/tier1/p016_local_password_manager_encrypted.rs`](../templates/tier1/p016_local_password_manager_encrypted.rs) · [`tests/tier1/p016_local_password_manager_encrypted.rs`](../tests/tier1/p016_local_password_manager_encrypted.rs) · [`solutions/tier1/p016_local_password_manager_encrypted.rs`](../solutions/tier1/p016_local_password_manager_encrypted.rs)

### Exercises

1. Replace the educational ARX construction with `argon2` (Argon2id) + `chacha20poly1305` (XChaCha20-Poly1305) + `zeroize` in a Cargo workspace.
2. Implement atomic vault saving: write to a temp file in the same directory, call `sync_all()`, then `fs::rename()`.
3. Add structured entry serialization (`service`, `username`, `password`, `notes`) inside the sealed plaintext payload.
4. Add an RFC 6238 TOTP 6-digit code generator using HMAC-SHA1 over a 30-second time step.

### Progressive Hints

<details><summary>Hint 1</summary>

Derive separate encryption and MAC subkeys from `(passphrase, nonce)` using distinct domain-separation tags so keystream and tag computations remain independent.

</details>
<details><summary>Hint 2</summary>

Verify the authentication tag in constant time (accumulating XOR differences across all 16 bytes) and *before* decrypting or returning plaintext bytes.

</details>
<details><summary>Hint 3</summary>

Scrub secret buffers inside `Drop` using `ptr::write_volatile` plus a compiler fence so the optimizer cannot elide the zeroing store.

</details>

### References

- RFC 8439 — ChaCha20 and Poly1305 for IETF Protocols
- RFC 9106 — Argon2 Memory-Hard Function for Password Hashing
- RustCrypto crates: `argon2`, `chacha20poly1305`, `zeroize`

**Try it:** `./catalogue/project_grader/pgrade init --project 16 && ./catalogue/project_grader/pgrade grade --project 16`

---

<a id="p017-procedural-image-noise-processing"></a>

## 17 — Procedural Image & Noise Processing Pipeline

**ID:** `p017_procedural_image_noise_processing` | **Primary Stack:** `rayon, image` | **Time Budget:** `1000 ms`

Generate Perlin/Simplex terrain maps and apply Gaussian blur, Sobel edge detection, and seam carving across raw pixel buffers.

- **Core Concepts:** Flat 1D-indexed 2D image buffers, safe slice chunking (par_chunks_mut), and generic pixel traits.
- **Stretch:** implement Floyd-Steinberg dithering and animated GIF export.
- **Architecture:** Keep the flat pixel buffer (`Image`) and stateless image filters (`convolve_3x3`, `box_blur`, `sobel_edges`) in `src/lib.rs`. Put procedural noise generators (`src/noise.rs`) and energy/seam-carving algorithms (`src/seam.rs`) in sibling modules. Keep `src/main.rs` as a pipeline CLI connecting noise synthesis, filter chaining, and image file output.
- **Starter / Tests / Reference:** [`templates/tier1/p017_procedural_image_noise_processing.rs`](../templates/tier1/p017_procedural_image_noise_processing.rs) · [`tests/tier1/p017_procedural_image_noise_processing.rs`](../tests/tier1/p017_procedural_image_noise_processing.rs) · [`solutions/tier1/p017_procedural_image_noise_processing.rs`](../solutions/tier1/p017_procedural_image_noise_processing.rs)

### Exercises

1. Add a `gaussian_blur_3x3` method using kernel `[[1, 2, 1], [2, 4, 2], [1, 2, 1]]` with divisor `16.0`.
2. Implement a `sharpen` filter (`[[0, -1, 0], [-1, 5, -1], [0, -1, 0]]`) and verify clamping prevents `u8` overflow/underflow.
3. Add 2D Perlin or value noise generation with fractal Brownian motion (fBm) octaves to produce terrain heightmaps.
4. Implement horizontal seam carving using the Sobel magnitude image as the energy map and dynamic programming.

### Progressive Hints

<details><summary>Hint 1</summary>

Index row-major pixel `(x, y)` in a flat `Vec<u8>` as `data[y * width + x]` to maximize cache locality during convolution.

</details>
<details><summary>Hint 2</summary>

Clamp out-of-bounds neighbor coordinates to `0..=width-1` and `0..=height-1` inside `get_clamped` so border pixels never panic or darken artificially.

</details>
<details><summary>Hint 3</summary>

Compute Sobel magnitude with `f32` accumulators (`sqrt(gx^2 + gy^2)`) before rounding and clamping back to `0..=255`.

</details>

### References

- Sobel Operator — Image Processing Gradient Magnitude: https://en.wikipedia.org/wiki/Sobel_operator
- Avidan & Shamir (2007) — Seam Carving for Content-Aware Image Resizing
- Rust crates: `image`, `rayon`, `noise`

**Try it:** `./catalogue/project_grader/pgrade init --project 17 && ./catalogue/project_grader/pgrade grade --project 17`

---

<a id="p018-http-1-1-web-server-radix-router"></a>

## 18 — HTTP/1.1 Web Server & Radix Router from Scratch

**ID:** `p018_http_1_1_web_server_radix_router` | **Primary Stack:** `std::net` | **Time Budget:** `1000 ms`

Parse raw HTTP/1.1 requests over TCP, route parameterized paths with a radix tree, and serve static files with keep-alive connections.

- **Core Concepts:** Byte-level header parsing, chunked transfer encoding, radix-trie ownership, and trait-based middleware chains.
- **Stretch:** support gzip response compression and range requests for video streaming.
- **Architecture:** Put zero-copy request parsing (`HttpRequest<'a>`, `parse_http_request`) in `src/http.rs` and the parameterized trie router (`Router<T>`) in `src/router.rs`, re-exported from `src/lib.rs`. Put TCP keep-alive framing, chunked transfer encoding, and middleware trait chains in `src/server.rs`. Keep `src/main.rs` purely for route registration and server startup.
- **Starter / Tests / Reference:** [`templates/tier1/p018_http_1_1_web_server_radix_router.rs`](../templates/tier1/p018_http_1_1_web_server_radix_router.rs) · [`tests/tier1/p018_http_1_1_web_server_radix_router.rs`](../tests/tier1/p018_http_1_1_web_server_radix_router.rs) · [`solutions/tier1/p018_http_1_1_web_server_radix_router.rs`](../solutions/tier1/p018_http_1_1_web_server_radix_router.rs)

### Exercises

1. Compress consecutive single-child static segments into a true compressed radix tree (edge labels as multi-char strings).
2. Add HTTP response formatting (`HttpResponse`) with proper `Content-Length` and `Connection: keep-alive` handling.
3. Decode `Transfer-Encoding: chunked` request bodies incrementally into a `Vec<u8>`.
4. Add a `Middleware` trait wrapping handler execution for request logging and timing.

### Progressive Hints

<details><summary>Hint 1</summary>

Split raw HTTP input on `\r\n\r\n` (falling back to `\n\n`) to separate head from body, and borrow every header key/value directly from `&'a str`.

</details>
<details><summary>Hint 2</summary>

Strip query strings (`path.split('?').next()`) and leading/trailing slashes before splitting into route segments.

</details>
<details><summary>Hint 3</summary>

When matching a route recursively, always try `static_children` first, then `param_child` (rolling back `params.remove(name)` on backtrack), then `wildcard`.

</details>

### References

- RFC 9112 — HTTP/1.1 Message Syntax and Routing: https://www.rfc-editor.org/rfc/rfc9112
- httprouter radix-tree design (Julienschmidt) & Rust `matchit` crate
- Rust std docs — `std::net::TcpListener` and `std::io::BufRead`

**Try it:** `./catalogue/project_grader/pgrade init --project 18 && ./catalogue/project_grader/pgrade grade --project 18`

---

<a id="p019-unix-shell-interactive-job-control"></a>

## 19 — Unix Shell & Interactive Job-Control REPL

**ID:** `p019_unix_shell_interactive_job_control` | **Primary Stack:** `std::process, rustix` | **Time Budget:** `1000 ms`

Build a POSIX-style shell supporting command pipelines (|), file redirection, environment variables, globs, and background jobs.

- **Core Concepts:** Process spawning, pipe file-descriptor wiring, terminal raw mode, and signal forwarding (SIGINT / SIGTSTP).
- **Stretch:** add tab completion, command history search, and shell scripting variables.
- **Architecture:** Keep the shell lexer (`ShellToken`, `tokenize_shell`) and AST/pipeline parser (`Redirect`, `Command`, `Pipeline`, `parse_pipeline`) in `src/parser.rs` (re-exported from `src/lib.rs`) so parsing is thoroughly unit-testable without spawning processes. Place `pipe()`/`dup2()` wiring, builtin dispatch (`cd`, `exit`, `jobs`), and signal forwarding in `src/exec.rs`. Keep `src/main.rs` as the interactive REPL loop.
- **Starter / Tests / Reference:** [`templates/tier1/p019_unix_shell_interactive_job_control.rs`](../templates/tier1/p019_unix_shell_interactive_job_control.rs) · [`tests/tier1/p019_unix_shell_interactive_job_control.rs`](../tests/tier1/p019_unix_shell_interactive_job_control.rs) · [`solutions/tier1/p019_unix_shell_interactive_job_control.rs`](../solutions/tier1/p019_unix_shell_interactive_job_control.rs)

### Exercises

1. Add environment variable expansion (`$HOME`, `${USER}`) outside single quotes.
2. Execute parsed `Pipeline` values using `std::process::Command` and `Stdio::piped()` / `File::create()`.
3. Support `2>` stderr redirection and `2>&1` descriptor duplication in the AST and parser.
4. Add a job table (`Vec<Job>`) tracking background PIDs and builtins `jobs`, `fg`, and `bg`.

### Progressive Hints

<details><summary>Hint 1</summary>

Track a `has_word: bool` flag separately from `!word.is_empty()` so empty quoted arguments like `""` or `''` still produce a `Word("")` token.

</details>
<details><summary>Hint 2</summary>

Inside single quotes everything is literal; inside double quotes only `\"`, `\\`, and `\$` are escaped while operators like `|` and `>` remain literal.

</details>
<details><summary>Hint 3</summary>

Validate grammar invariants cleanly: reject leading/trailing pipes, missing filenames after `<`/`>`/`>>`, and `&` anywhere except the very end.

</details>

### References

- POSIX.1-2017 Shell Command Language (Section 2.2 Quoting & 2.9 Pipelines)
- Rust std docs — `std::process::Command` and `std::process::Stdio`
- Rust crates: `rustix`, `nix`, `rustyline`

**Try it:** `./catalogue/project_grader/pgrade init --project 19 && ./catalogue/project_grader/pgrade grade --project 19`

---

<a id="p020-knuth-plass-line-breaker-minimal"></a>

## 20 — Knuth-Plass Line Breaker & Minimal PDF Writer

**ID:** `p020_knuth_plass_line_breaker_minimal` | **Primary Stack:** `std only` | **Time Budget:** `1000 ms`

Typeset plain text into balanced paragraphs using the Knuth-Plass dynamic programming algorithm and emit valid PDF 1.4 binary files.

- **Core Concepts:** Dynamic programming over box/glue/penalty streams, byte-offset cross-reference tables, and clean binary formatting.
- **Stretch:** embed TrueType font metrics and multi-page hyphenation.
- **Architecture:** Keep the Knuth-Plass DP line breaker (`knuth_plass_wrap`) in `src/breaker.rs` and the binary PDF 1.4 emitter (`build_minimal_pdf`) in `src/pdf.rs`, re-exporting both from `src/lib.rs`. Keep `src/main.rs` as a CLI that reads plain text paragraphs, wraps them to a target column width, and writes the generated `.pdf` file.
- **Starter / Tests / Reference:** [`templates/tier1/p020_knuth_plass_line_breaker_minimal.rs`](../templates/tier1/p020_knuth_plass_line_breaker_minimal.rs) · [`tests/tier1/p020_knuth_plass_line_breaker_minimal.rs`](../tests/tier1/p020_knuth_plass_line_breaker_minimal.rs) · [`solutions/tier1/p020_knuth_plass_line_breaker_minimal.rs`](../solutions/tier1/p020_knuth_plass_line_breaker_minimal.rs)

### Exercises

1. Add multi-page pagination to `build_minimal_pdf` when the wrapped line count exceeds a page's vertical height.
2. Escape non-ASCII characters or embed basic Helvetica character-width metrics to justify by visual width instead of char count.
3. Generalize `knuth_plass_wrap` to accept a stream of `Item::Box`, `Item::Glue { width, stretch, shrink }`, and `Item::Penalty`.
4. Add a simple hyphenation pass that splits long words with soft-hyphen penalties.

### Progressive Hints

<details><summary>Hint 1</summary>

Fill the DP table backwards from `n` down to `0` so `dp[i]` stores the minimum total badness for wrapping `words[i..n]`, assigning zero badness to the final line (`j == n - 1`).

</details>
<details><summary>Hint 2</summary>

Use `u128` for cubed slack (`(max_width - line_len)^3`) to avoid overflow on wide columns, and allow a single oversized word to occupy its own line.

</details>
<details><summary>Hint 3</summary>

Track the exact `out.len()` byte offset right before emitting each `N 0 obj` block so every 10-digit `xref` entry and `startxref` match the PDF byte stream exactly.

</details>

### References

- Knuth & Plass (1981) — Breaking Paragraphs into Lines (Software: Practice and Experience 11:1119–1184)
- ISO 32000-1 / PDF 1.4 Reference — Cross-Reference Table & Content Streams
- Rust crates: `lopdf`, `printpdf`

**Try it:** `./catalogue/project_grader/pgrade init --project 20 && ./catalogue/project_grader/pgrade grade --project 20`

---
