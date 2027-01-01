# 300-Project Master Catalogue — Exercises Workbook

Every project in the catalogue includes **4 structured exercises**: a core graded milestone, two guided sub-exercises, and a stretch challenge. Use the project grader to validate core logic:

```bash
./catalogue/project_grader/pgrade init --project 0.12
./catalogue/project_grader/pgrade grade --project 0.12
```

Back to [Master Catalogue Hub](README.md) · [Hints](HINTS.md) · [References](REFERENCES.md) · [Progress Tracker](PROGRESS_TRACKER.md).

## Cross-Tier Verification Drills

Apply these habits progressively as you climb from Tier 0 to Tier God:

1. **Tier 0–1 (Zero-Warning Discipline):** Run `cargo clippy --all-targets -- -D warnings` and `cargo test --doc` on every crate you build.
2. **Tier 1–2 (Property & Compile-Fail Testing):** Add `proptest` round-trip checks to parsers/codecs (`09`, `12`, `13`, `21`, `32`) and `trybuild` compile-fail tests to typestate/macro crates (`07`, `26`).
3. **Tier 3 (Benchmark & Fuzzing):** Write `criterion` benchmarks before optimizing (`43`, `50`, `55`, `56`, `ALG-02`, `ALG-40`) and `cargo-fuzz` targets for untrusted wire parsers (`01`, `18`, `45`, `49`, `53`).
4. **Tier 4–5 (Soundness & Simulation):** Run `cargo +nightly miri test` on every `unsafe` crate (`61`, `62`, `70`, `71`), `loom` on atomic primitives, and seeded deterministic simulation tests on consensus engines (`63`, `85`, `92`, `ALG-23`).
5. **Tier God (Formal Specs):** Express isolation, panic-freedom, or constant-time invariants with Kani or Verus (`101`, `103`, `107`, `120`).

## Tier 0 — Absolute Beginner & Rust Fluency Ramp

Full guide: [tiers/tier_0_fluency_ramp.md](tiers/tier_0_fluency_ramp.md)

### 0.01 — Interactive CLI Unit & Base Converter

- [ ] **1.** Core build: implement `convert_temp`, `convert_distance`, `convert_base`, and `eval_command` with exhaustive `match` handling.
- [ ] **2.** Guided sub-exercise 1: add an interactive REPL in `src/main.rs` that trims stdin lines, prints errors cleanly, and exits on `quit` or EOF.
- [ ] **3.** Guided sub-exercise 2: support unit aliases (`celsius`/`c`, `hex`/`x`) and reject mixed-category conversions like `10 c m`.
- [ ] **4.** Stretch challenge: accept one-shot CLI arguments (`convert 100 c f`) and support negative temperatures and `0x`/`0b` prefixes.

### 0.02 — Number Guessing & Bulls-and-Cows Game

- [ ] **1.** Core build: implement `compare_guess`, `score_bulls_and_cows`, `generate_secret`, and `play_guesses` in pure `std`.
- [ ] **2.** Guided sub-exercise 1: verify repeated-digit edge cases like secret `1123` vs. guess `0111` so digits are never double-counted.
- [ ] **3.** Guided sub-exercise 2: wire a terminal game loop that prints `bulls`/`cows` after each guess and breaks with a win/loss summary.
- [ ] **4.** Stretch challenge: persist win/loss history to a local text file and add selectable code lengths and turn limits.

### 0.03 — Word Frequency & Text Stats CLI (mini-wc)

- [ ] **1.** Core build: implement `compute_stats`, `top_words`, and `merge_stats` handling multibyte UTF-8 text accurately.
- [ ] **2.** Guided sub-exercise 1: add punctuation trimming via `trim_matches(|c: char| !c.is_alphanumeric())` and skip empty tokens.
- [ ] **3.** Guided sub-exercise 2: accept multiple file paths in `src/main.rs` and print a merged grand total line.
- [ ] **4.** Stretch challenge: read from `std::io::stdin().lock()` when no file paths are passed so the tool works in Unix pipes.

### 0.04 — Command-Line Todo Manager (Flat File)

- [ ] **1.** Core build: implement `TodoList::{new, add, complete, remove, list, serialize, deserialize}` with full error handling.
- [ ] **2.** Guided sub-exercise 1: verify `serialize` -> `deserialize` round-trips preserve IDs, statuses, and `next_id`.
- [ ] **3.** Guided sub-exercise 2: connect `src/main.rs` subcommands (`todo add`, `todo list`, `todo done <id>`, `todo rm <id>`) to a file path.
- [ ] **4.** Stretch challenge: add priority tags, due dates, and filtered views like `todo list --pending`.

### 0.05 — Caesar, Vigenère & ROT13 Cipher Tool

- [ ] **1.** Core build: implement `caesar`, `rot13`, and `vigenere` preserving case, punctuation, and non-ASCII UTF-8 characters.
- [ ] **2.** Guided sub-exercise 1: validate Vigenère keys up front, returning `EmptyKey` or `InvalidKeyChar` before processing text.
- [ ] **3.** Guided sub-exercise 2: wire `src/main.rs` to transform either a file path or stdin and write to stdout.
- [ ] **4.** Stretch challenge: build an automatic Caesar breaker using English letter frequency chi-squared scoring.

### 0.06 — Markdown Link Extractor & Plaintext Stripper

- [ ] **1.** Core build: implement `extract_links` (skipping `![image](...)`), `extract_headings`, and `strip_to_plaintext`.
- [ ] **2.** Guided sub-exercise 1: handle malformed markdown (`[unclosed`, `[ok](`, empty URLs) without panicking on slice bounds.
- [ ] **3.** Guided sub-exercise 2: skip image syntax while keeping normal inline links immediately following punctuation.
- [ ] **4.** Stretch challenge: detect duplicate URLs and check whether local relative file links exist on disk.

### 0.07 — Simple Calculator & RPN Evaluator

- [ ] **1.** Core build: implement `FromStr for Token` and `eval_rpn` returning `Result<f64, CalcError>`.
- [ ] **2.** Guided sub-exercise 1: verify empty expressions, stack underflow (`3 +`), leftover operands (`3 4 5 +`), and divide-by-zero.
- [ ] **3.** Guided sub-exercise 2: implement `fmt::Display` for `CalcError` so `src/main.rs` prints user-friendly messages.
- [ ] **4.** Stretch challenge: add a Shunting-Yard converter to support infix expressions with precedence and parentheses.

### 0.08 — Terminal Wordle / Hangman Clone

- [ ] **1.** Core build: implement `evaluate_guess`, `WordleGame::{new, submit, status, attempts_used, eliminated_letters}`, and `Display`.
- [ ] **2.** Guided sub-exercise 1: write tests specifically targeting duplicate letters in both secret and guess.
- [ ] **3.** Guided sub-exercise 2: enforce `GameStatus` transitions so extra guesses after winning or losing return `Err(GameOver)`.
- [ ] **4.** Stretch challenge: add ANSI color codes for terminal rendering and a hard-mode validator requiring revealed hints to be reused.

### 0.09 — Personal Expense Tracker & CSV Summarizer

- [ ] **1.** Core build: implement `parse_csv` (with optional header and empty note) and exact decimal-to-cents parsing.
- [ ] **2.** Guided sub-exercise 1: implement `monthly_totals`, `category_totals`, and `top_spending_days` using iterator/map pipelines.
- [ ] **3.** Guided sub-exercise 2: reject malformed rows and amounts with more than two fractional digits cleanly.
- [ ] **4.** Stretch challenge: add per-category budget threshold alerts and export a formatted Markdown or text summary report.

### 0.10 — Recursive Directory Tree & Disk Usage CLI (mini-tree)

- [ ] **1.** Core build: implement `format_bytes` and recursive `scan_tree` with accurate file/dir counts and byte totals.
- [ ] **2.** Guided sub-exercise 1: build the tree indentation prefix with `│   ` for intermediate siblings and `    ` after the last entry.
- [ ] **3.** Guided sub-exercise 2: enforce `max_depth` relative to `root` without dropping entries at the boundary.
- [ ] **4.** Stretch challenge: add CLI flags to ignore hidden dotfiles and display cumulative directory sizes.

### 0.11 — Pomodoro Timer & Stopwatch CLI

- [ ] **1.** Core build: implement `format_duration`, `Pomodoro`, and `Stopwatch` using `std::time::Duration`.
- [ ] **2.** Guided sub-exercise 1: test multi-phase jumps and transitions from `Work` -> `ShortBreak` -> `Work` -> `LongBreak`.
- [ ] **3.** Guided sub-exercise 2: write a terminal countdown loop in `src/main.rs` driven by monotonic `Instant::now()` rather than naive sleep counting.
- [ ] **4.** Stretch challenge: append completed focus sessions to a CSV log and compute daily focus streaks.

### 0.12 — Conway's Game of Life (Terminal Grid)

- [ ] **1.** Core build: implement `Grid` with toroidal indexing, `live_neighbors`, `step`, `place_glider`, and `render`.
- [ ] **2.** Guided sub-exercise 1: verify classic patterns—a block still life, a period-2 blinker, and a glider wrapping around the grid.
- [ ] **3.** Guided sub-exercise 2: add preset constructors for a toad, beacon, or pulsar pattern.
- [ ] **4.** Stretch challenge: parse initial boards from `.rle` or plain-text pattern files passed on the command line.

### 0.13 — Spaced-Repetition Flashcard Quizzer

- [ ] **1.** Core build: implement `Flashcard::{new, review, is_due}`, `due_cards`, `encode_deck`, and `decode_deck`.
- [ ] **2.** Guided sub-exercise 1: test interval growth across `Good` and `Easy` streaks and full reset on `Again`.
- [ ] **3.** Guided sub-exercise 2: build an interactive quiz loop in `src/main.rs` reading today's day from `SystemTime::now()`.
- [ ] **4.** Stretch challenge: support multiple named decks and add a `serde_json` import/export adapter in a Cargo project.

### 0.14 — Duplicate File Finder

- [ ] **1.** Core build: implement `files_equal` and `find_duplicates` returning sorted duplicate groups.
- [ ] **2.** Guided sub-exercise 1: verify empty files, same-size differing files, and nested directories are grouped correctly.
- [ ] **3.** Guided sub-exercise 2: print reclaimable disk space per group from `src/main.rs`.
- [ ] **4.** Stretch challenge: insert a fast streaming hash stage (e.g. FNV-1a) before full byte comparison and add a `--dry-run` delete mode.

### 0.15 — Generic Stack, Queue & Ring Buffer Library

- [ ] **1.** Core build: implement `Stack<T>`, two-stack `Queue<T>`, and fixed-capacity `RingBuffer<T>` with `IntoIterator`.
- [ ] **2.** Guided sub-exercise 1: implement `Default` manually on `Stack<T>` and `Queue<T>` so `T` does not need a `Default` bound.
- [ ] **3.** Guided sub-exercise 2: verify `RingBuffer<T>` wraparound, full-buffer rejection (`Err(value)`), and zero-capacity behavior.
- [ ] **4.** Stretch challenge: add `Iter<'_, T>` borrowing iteration and rustdoc examples runnable with `cargo test --doc`.

### 0.16 — Mini Contact Book with Custom Search Traits

- [ ] **1.** Core build: implement `Matcher`, `TagMatcher`, `DomainMatcher`, and `ContactBook` search/sort methods.
- [ ] **2.** Guided sub-exercise 1: build a `Vec<Box<dyn Matcher>>` combinator that requires all matchers to match a contact.
- [ ] **3.** Guided sub-exercise 2: compare `filter` with a capturing closure against a named `Matcher` struct for ergonomics.
- [ ] **4.** Stretch challenge: add fuzzy substring matching and JSON import/export for contact backups.

### 0.17 — Append-Only Key-Value Log File

- [ ] **1.** Core build: implement `KvLog::{open, get, set, remove, len, is_empty, compact}` with `io::Result` propagation.
- [ ] **2.** Guided sub-exercise 1: verify overwritten and deleted keys replay identically across close and reopen.
- [ ] **3.** Guided sub-exercise 2: confirm `compact()` shrinks the on-disk file size while keeping live keys intact.
- [ ] **4.** Stretch challenge: replace line-delimited records with length-prefixed binary frames and add a CRC checksum per entry.

### 0.18 — ASCII Plotter & Histogram Generator

- [ ] **1.** Core build: implement `write_bar_chart`, `histogram_counts`, and `sparkline` with clean edge-case handling.
- [ ] **2.** Guided sub-exercise 1: guard against empty slices, `bins == 0`, and constant datasets where `max == min`.
- [ ] **3.** Guided sub-exercise 2: align bar chart labels using dynamic format width `{label:<label_width$}`.
- [ ] **4.** Stretch challenge: support side-by-side multi-series bar charts and labeled numeric axes.

### 0.19 — Multi-Threaded File Line Counter

- [ ] **1.** Core build: implement `count_file` (reusing a single `String` line buffer) and `count_files_parallel` with `mpsc` aggregation.
- [ ] **2.** Guided sub-exercise 1: verify parallel results with 4 threads match single-threaded results exactly.
- [ ] **3.** Guided sub-exercise 2: propagate worker `io::Error`s cleanly back to the caller while joining all threads.
- [ ] **4.** Stretch challenge: benchmark 1 thread vs. N threads with `std::time::Instant` on a large directory tree.

### 0.20 — Mini HTTP Status Checker & Link Validator

- [ ] **1.** Core build: implement URL parsing, request building, status-line parsing, dead-link classification, and `check_http_status`.
- [ ] **2.** Guided sub-exercise 1: handle default port 80, missing trailing slash (`/`), and invalid URL schemes or ports.
- [ ] **3.** Guided sub-exercise 2: verify a real loopback TCP round-trip against `TcpListener` without requiring external internet access.
- [ ] **4.** Stretch challenge: check a batch of URLs concurrently using a bounded worker thread pool and follow `3xx` `Location` redirects.

## Tier 1 — Educational Foundations

Full guide: [tiers/tier_1_foundations.md](tiers/tier_1_foundations.md)

### 01 — Binary Format Inspector (PNG Chunks or ELF Headers)

- [ ] **1.** Add a `is_critical(&self) -> bool` helper checking bit 5 of `chunk_type[0]` (uppercase ASCII indicates critical PNG chunks).
- [ ] **2.** Replace the bit-by-bit CRC32 loop with a lazily computed or `const` 256-entry lookup table and compare throughput.
- [ ] **3.** Decode the `IHDR` payload into a strongly typed `Ihdr { width, height, bit_depth, color_type, .. }` struct.
- [ ] **4.** Add a `ChunkIter<'a>` implementing `Iterator<Item = Result<Chunk<'a>, PngError>>` so callers can stop at `IEND` without allocating a `Vec`.

### 02 — CHIP-8 Emulator

- [ ] **1.** Implement the remaining arithmetic opcodes `8XY1` (OR), `8XY3` (XOR), `8XY5` (SUB with borrow flag), `8XY6` (SHR), and `8XYE` (SHL).
- [ ] **2.** Add the 16-key hexadecimal keypad state and implement `EX9E`, `EXA1`, and blocking `FX0A`.
- [ ] **3.** Embed the classic 80-byte font sprites at `0x050` and implement `FX29` (LD F, Vx) and `FX33` (BCD).
- [ ] **4.** Write a disassembly helper `disassemble(opcode: u16) -> String` for step-by-step trace debugging.

### 03 — Zero-Copy Tokenizer & Expression Parser

- [ ] **1.** Extend the grammar with right-associative exponentiation (`^`) between unary minus and multiplication.
- [ ] **2.** Add a `Vec`-backed arena AST (`struct Arena { nodes: Vec<Node> }`, `type NodeId = usize`) to eliminate per-node `Box` allocations.
- [ ] **3.** Attach `Span { start: usize, end: usize }` to every `Expr` node and render a caret (`^`) underline under errors.
- [ ] **4.** Implement a custom `Iterator<Item = Result<Token<'a>, ExprError>>` lexer to avoid collecting tokens into a `Vec`.

### 04 — Multi-Threaded CPU Ray Tracer

- [ ] **1.** Add a `Plane` variant to `Shape` and render a checkerboard floor beneath your spheres.
- [ ] **2.** Implement shadow rays toward `light_dir` so spheres cast hard shadows onto each other and the floor.
- [ ] **3.** Add recursive mirror reflections with a `max_depth` limit to avoid infinite bounce loops.
- [ ] **4.** Parallelize scanline rendering using `std::thread::scope` and benchmark against single-threaded execution.

### 05 — Mini-Redis (Blocking TCP Key-Value Store)

- [ ] **1.** Add an `EXPIRE key secs` and `TTL key` command returning remaining whole seconds or `-1` / `-2` like Redis.
- [ ] **2.** Implement a RESP2 encoder/decoder (`+OK\r\n`, `$len\r\n...\r\n`, `*count\r\n...`) so `redis-cli` can connect.
- [ ] **3.** Wrap `KvStore` in `Arc<RwLock<KvStore>>` and spawn a small fixed-size worker pool over `TcpListener`.
- [ ] **4.** Add an optional append-only command log (AOF) that replays `SET`/`DEL` commands on startup.

### 06 — High-Speed Text Search CLI & Interactive TUI

- [ ] **1.** Implement a `find_all_bytes(haystack: &[u8], needle: &[u8]) -> Vec<usize>` returning every match offset on a line.
- [ ] **2.** Benchmark KMP against naive scanning and Boyer-Moore-Horspool on a large text corpus.
- [ ] **3.** Add Unicode case-folding support and verify byte offsets still align with char boundaries.
- [ ] **4.** Add optional context lines (`-C N` before/after) around each matching line.

### 07 — Typestate Protocol & Zero-Cost Builder Library

- [ ] **1.** Add a `HasBody` marker or a `BodyRequired` state that enforces `Content-Type` whenever a body is attached.
- [ ] **2.** Introduce a private `sealed::MethodState` trait bound on `M` so external users cannot pass arbitrary types as markers.
- [ ] **3.** Write a `/// ```compile_fail` rustdoc test verifying `RequestBuilder::new().method("GET").build()` fails to compile.
- [ ] **4.** Implement a second typestate example: a compile-time checked `Matrix<const R: usize, const C: usize>` supporting type-safe multiplication.

### 08 — Static Site Generator & Markdown Compiler

- [ ] **1.** Support Markdown links `[text](url)` while rejecting `javascript:` URLs for safety.
- [ ] **2.** Add fenced code block parsing (```` ```lang ... ``` ````) emitting `<pre><code class="language-lang">`.
- [ ] **3.** Generate an RSS 2.0 XML feed from a slice of parsed `Document` values sorted by `date`.
- [ ] **4.** Track content hashes per source file and skip re-rendering unchanged pages during incremental builds.

### 09 — Huffman & LZ77 Compression Utility

- [ ] **1.** Implement a binary serializer/deserializer packing `LzToken` streams into bytes using a 1-bit flag per token.
- [ ] **2.** Replace the naive linear window search with a 3-byte hash table chain for much faster compression on large files.
- [ ] **3.** Add a Huffman encoder using `std::collections::BinaryHeap<Reverse<Node>>` and chain it after LZ77 (DEFLATE-style).
- [ ] **4.** Write a round-trip fuzz/property test across empty, repetitive, all-unique, and pseudo-random byte vectors.

### 10 — Git Internals Clone (Plumbing Commands)

- [ ] **1.** Verify `parse_object` returns a zero-copy slice borrowing directly from the input buffer without allocating.
- [ ] **2.** Implement Git tree entry formatting (`<mode> <name>\0<20-byte raw sha1>`) sorted by Git's directory sorting rules.
- [ ] **3.** Write a commit object builder referencing a tree SHA, optional parent SHA, author/committer lines, and message.
- [ ] **4.** Add zlib compression/decompression (`flate2`) to read and write real objects inside a temporary `.git/objects/` directory.

### 11 — Cron Job Scheduler & Process Supervisor

- [ ] **1.** Implement `next_match(&self, after: CronTime) -> CronTime` to compute the next firing minute across day/month/year boundaries.
- [ ] **2.** Support named weekday and month aliases (`MON`-`SUN`, `JAN`-`DEC`) case-insensitively.
- [ ] **3.** Write a process runner using `std::process::Command` that captures output and kills children exceeding a timeout.
- [ ] **4.** Implement exponential backoff delay calculation (`min(base * 2^attempt, cap)`) for repeatedly crashing jobs.

### 12 — Regular Expression Engine (Thompson NFA)

- [ ] **1.** Add character classes (`[a-z]`, `[^0-9]`) and backslash escapes (`\d`, `\w`, `\.`, `\|`).
- [ ] **2.** Support unanchored substring matching (`find(&self, text: &str) -> Option<(usize, usize)>`) by injecting `Start` at every input position.
- [ ] **3.** Add a lazy DFA transition cache keyed by the sorted active NFA state set and benchmark against NFA simulation.
- [ ] **4.** Verify `is_match` handles multi-byte UTF-8 characters properly across literals and `.` wildcards.

### 13 — Streaming CSV & JSON Data Transformer

- [ ] **1.** Build a streaming `CsvReader<R: BufRead>` that reuses a single `String` buffer and yields records without reading the whole file into memory.
- [ ] **2.** Implement column projection by header name (`--select id,email`) and numeric aggregation (`sum`, `avg`, `min`, `max`).
- [ ] **3.** Write a strict RFC 4180 serializer `format_csv_row(fields: &[&str]) -> String` that quotes only fields needing escaping.
- [ ] **4.** Add a minimal streaming JSON Lines (NDJSON) emitter converting each CSV row into a JSON object.

### 14 — Terminal Spreadsheet & Formula Engine

- [ ] **1.** Add `AVG(A1:A5)`, `MIN(A1:A5)`, and `MAX(A1:A5)` range functions alongside `SUM`.
- [ ] **2.** Track reverse dependency edges (`dependents: HashMap<String, Vec<String>>`) so editing one cell only invalidates downstream dirty cells.
- [ ] **3.** Add undo/redo history using a command enum (`SetCell { coord, old, new }`).
- [ ] **4.** Implement CSV import and export preserving both formulas and evaluated display values.

### 15 — Bit-Packed Bloom Filter & HyperLogLog Crate

- [ ] **1.** Add `BloomFilter::from_fp_rate(expected_items: usize, fp_rate: f64) -> Self` computing optimal `m` and `k`.
- [ ] **2.** Implement `estimated_fp_rate(&self, inserted: usize) -> f64` and `union(&self, other: &Self)` via bitwise OR.
- [ ] **3.** Implement a companion `HyperLogLog<const P: usize>` cardinality estimator using leading-zero counts.
- [ ] **4.** Make the filter generic over `H: BuildHasher` so callers can swap in `xxhash`, `ahash`, or `SipHash`.

### 16 — Local Password Manager & Encrypted Vault CLI

- [ ] **1.** Replace the educational ARX construction with `argon2` (Argon2id) + `chacha20poly1305` (XChaCha20-Poly1305) + `zeroize` in a Cargo workspace.
- [ ] **2.** Implement atomic vault saving: write to a temp file in the same directory, call `sync_all()`, then `fs::rename()`.
- [ ] **3.** Add structured entry serialization (`service`, `username`, `password`, `notes`) inside the sealed plaintext payload.
- [ ] **4.** Add an RFC 6238 TOTP 6-digit code generator using HMAC-SHA1 over a 30-second time step.

### 17 — Procedural Image & Noise Processing Pipeline

- [ ] **1.** Add a `gaussian_blur_3x3` method using kernel `[[1, 2, 1], [2, 4, 2], [1, 2, 1]]` with divisor `16.0`.
- [ ] **2.** Implement a `sharpen` filter (`[[0, -1, 0], [-1, 5, -1], [0, -1, 0]]`) and verify clamping prevents `u8` overflow/underflow.
- [ ] **3.** Add 2D Perlin or value noise generation with fractal Brownian motion (fBm) octaves to produce terrain heightmaps.
- [ ] **4.** Implement horizontal seam carving using the Sobel magnitude image as the energy map and dynamic programming.

### 18 — HTTP/1.1 Web Server & Radix Router from Scratch

- [ ] **1.** Compress consecutive single-child static segments into a true compressed radix tree (edge labels as multi-char strings).
- [ ] **2.** Add HTTP response formatting (`HttpResponse`) with proper `Content-Length` and `Connection: keep-alive` handling.
- [ ] **3.** Decode `Transfer-Encoding: chunked` request bodies incrementally into a `Vec<u8>`.
- [ ] **4.** Add a `Middleware` trait wrapping handler execution for request logging and timing.

### 19 — Unix Shell & Interactive Job-Control REPL

- [ ] **1.** Add environment variable expansion (`$HOME`, `${USER}`) outside single quotes.
- [ ] **2.** Execute parsed `Pipeline` values using `std::process::Command` and `Stdio::piped()` / `File::create()`.
- [ ] **3.** Support `2>` stderr redirection and `2>&1` descriptor duplication in the AST and parser.
- [ ] **4.** Add a job table (`Vec<Job>`) tracking background PIDs and builtins `jobs`, `fg`, and `bg`.

### 20 — Knuth-Plass Line Breaker & Minimal PDF Writer

- [ ] **1.** Add multi-page pagination to `build_minimal_pdf` when the wrapped line count exceeds a page's vertical height.
- [ ] **2.** Escape non-ASCII characters or embed basic Helvetica character-width metrics to justify by visual width instead of char count.
- [ ] **3.** Generalize `knuth_plass_wrap` to accept a stream of `Item::Box`, `Item::Glue { width, stretch, shrink }`, and `Item::Penalty`.
- [ ] **4.** Add a simple hyphenation pass that splits long words with soft-hyphen penalties.

## Tier 2 — Production Architecture, Async & Metaprogramming

Full guide: [tiers/tier_2_production.md](tiers/tier_2_production.md)

### 21 — LSM-Tree Storage Engine (Mini-RocksDB)

- [ ] **1.** Extend `merge_sstables` to stream via a `BinaryHeap` k-way merge iterator instead of materializing all runs into a single `BTreeMap`.
- [ ] **2.** Add a fixed-size Bloom filter helper per SSTable run using double hashing to short-circuit negative point lookups.
- [ ] **3.** Persist flushed SSTable runs to disk with a trailing sparse key index block and binary search lookups.
- [ ] **4.** Benchmark WAL replay throughput with buffered I/O vs per-record `fsync` group commit.

### 22 — Async Reverse Proxy or BitTorrent Client

- [ ] **1.** Wire `ProxyRouter` into a `tokio::net::TcpListener` accepting HTTP/1.1 requests and forwarding via `tokio::io::copy_bidirectional`.
- [ ] **2.** Add per-client `TokenBucket` eviction using an LRU map keyed by peer IP address.
- [ ] **3.** Implement active health-check probes with exponential backoff and a half-open circuit breaker state.
- [ ] **4.** Add graceful shutdown using a `tokio::sync::watch` channel to drain in-flight connections before exit.

### 23 — Bytecode Virtual Machine & Garbage Collector

- [ ] **1.** Upgrade `Handle(usize)` to generational indices `(slot, generation)` to detect dangling handles after reuse.
- [ ] **2.** Add call frames (`Call` / `Return` opcodes) with separate operand stack bases and trace all active frames as GC roots.
- [ ] **3.** Pack `Value` into a single 64-bit NaN-boxed integer representing IEEE 754 floats, small ints, booleans, and arena handles.
- [ ] **4.** Trigger `gc_collect` automatically when heap occupancy crosses a dynamic growth factor threshold.

### 24 — GPU-Driven wgpu Renderer

- [ ] **1.** Extract the six frustum planes directly from a 4×4 view-projection matrix using the Gribb-Hartmann method.
- [ ] **2.** Port `cull_and_build_draws` to a WGSL compute shader writing into a `wgpu::Buffer` with `atomicAdd` on the draw count.
- [ ] **3.** Add hierarchical Z-buffer (Hi-Z) occlusion culling by projecting each AABB onto screen space and sampling a depth mip chain.
- [ ] **4.** Verify `bytemuck::Pod` / `Zeroable` alignment guarantees for `DrawIndexedIndirectArgs` and GPU uniform structs.

### 25 — Production Web API & gRPC Microservice Gateway

- [ ] **1.** Replace the linear route scan with a compressed radix tree (trie) for O(path length) dispatch.
- [ ] **2.** Introduce a composable `Middleware` trait wrapping handler execution for logging, timeouts, and CORS headers.
- [ ] **3.** Add content-negotiated JSON error bodies with typed request extractors matching Axum's `FromRequestParts` pattern.
- [ ] **4.** Track per-route status code counters and latency histograms for Prometheus exposition.

### 26 — Custom Procedural Macro & Compile-Time DSL Crate

- [ ] **1.** Move this logic into a real `proc-macro = true` crate using `syn::DeriveInput`, `quote!`, and `proc_macro2::Span` error reporting.
- [ ] **2.** Emit a matching `WireDecode::decode_from` implementation and round-trip-test nested structs.
- [ ] **3.** Add support for `enum` definitions with explicit discriminant tags and generic type parameters with trait bounds.
- [ ] **4.** Write compile-fail UI tests using `trybuild` verifying clear errors on duplicate tags or unsupported attributes.

### 27 — B-Tree Relational Database Engine (Mini-SQLite)

- [ ] **1.** Add a `compact()` method to `SlottedPage` that reclaims space from deleted records while preserving live slot IDs.
- [ ] **2.** Extend `BPlusLeaf` with internal separator nodes and sibling `next_leaf` pointers to form a full multi-level B+Tree supporting range scans.
- [ ] **3.** Wrap fixed-size pages in a clock-replacement buffer pool manager with pin counts and dirty-page flushing.
- [ ] **4.** Layer a Volcano-style `Iterator` executor (`SeqScan`, `Filter`, `Project`) over pages stored in a single database file.

### 28 — GameBoy (DMG) Cycle-Accurate Emulator

- [ ] **1.** Implement the 16-bit register pair instructions (`AF`, `BC`, `DE`, `HL`), stack `PUSH`/`POP`, and `CALL`/`RET`.
- [ ] **2.** Add a memory-mapped bus trait dispatching reads/writes to ROM, VRAM, WRAM, HRAM, and MBC1 bank registers.
- [ ] **3.** Implement timer registers (`DIV`, `TIMA`, `TMA`, `TAC`) and interrupt servicing (`IE`, `IF`, `IME`).
- [ ] **4.** Run Blargg's `cpu_instrs` ROMs and verify serial port output against expected pass signatures.

### 29 — Real-Time Audio Synthesizer & DSP Pipeline

- [ ] **1.** Add a resonant RBJ biquad low-pass filter processing samples in place with zero allocations.
- [ ] **2.** Replace linear envelope ramps with exponential curves matching human loudness perception.
- [ ] **3.** Build a fixed-size polyphonic voice allocator (e.g., 16 voices) with oldest-note stealing and MIDI note-to-Hz conversion.
- [ ] **4.** Connect the DSP engine to `cpal` and pass UI parameter updates across a lock-free SPSC ring buffer (`rtrb`).

### 30 — Archetype Entity Component System (ECS)

- [ ] **1.** Add dynamic `insert_component` / `remove_component` methods that migrate an entity's row between archetypes.
- [ ] **2.** Replace `Vec<Box<dyn Any>>` with contiguous `Vec<u8>` blob columns aligned per `std::alloc::Layout` for cache locality.
- [ ] **3.** Write a declarative macro generating `query_mut` for 2-, 3-, and 4-component tuples.
- [ ] **4.** Build a parallel scheduler that inspects component read/write `TypeId` sets to execute disjoint systems concurrently.

### 31 — Full-Text Inverted Index & BM25 Search Engine

- [ ] **1.** Store posting lists as delta-encoded `vbyte` byte buffers and decode lazily during query evaluation.
- [ ] **2.** Record token positions inside each `Posting` to support exact phrase queries and proximity scoring.
- [ ] **3.** Replace the full sort at the end of `search` with a bounded min-heap (`BinaryHeap<Reverse<...>>`) of size `top_k`.
- [ ] **4.** Add Porter stemming and a stop-word filter to the tokenization pipeline.

### 32 — Collaborative Text Editor (CRDT & Rope)

- [ ] **1.** Replace the linear rebuild in `ordered_nodes` with a Rope B-Tree indexed by character count and UTF-8 byte offset.
- [ ] **2.** Write a randomized property test (`proptest` or seeded PRNG) shuffling arbitrary concurrent ops and asserting convergence.
- [ ] **3.** Add compact delta-state sync using per-site version vectors so peers transmit only unseen operations.
- [ ] **4.** Implement tombstones garbage collection safe under a known causal stability frontier.

### 33 — HTTP/2 & WebSocket Server from Scratch

- [ ] **1.** Add payload framing and validation for `SETTINGS`, `PING`, `WINDOW_UPDATE`, and `GOAWAY` frame bodies.
- [ ] **2.** Implement HPACK integer prefix coding and dynamic table lookups for `HEADERS` frames.
- [ ] **3.** Build a per-stream state machine (`Idle`, `Open`, `HalfClosedRemote`, `Closed`) enforcing RFC 9113 transition errors.
- [ ] **4.** Layer RFC 6455 WebSocket frame encoding/decoding and `Sec-WebSocket-Accept` handshake validation on top.

### 34 — Language Server Protocol (LSP) Implementation

- [ ] **1.** Add lexical scoping (nested `{ ... }` blocks) so shadowing and block-local variables resolve to the innermost binding.
- [ ] **2.** Implement hover type inference supporting integer literals, strings, booleans, and simple binary expressions.
- [ ] **3.** Emit JSON-RPC `Content-Length` framed responses over stdin/stdout compatible with VS Code or Neovim.
- [ ] **4.** Store document versions and apply incremental UTF-16 range edits without reparsing unchanged lines.

### 35 — Incremental Computation Engine (Salsa-Style)

- [ ] **1.** Add an active-query call stack to detect dependency cycles and return a structured error or fallback value.
- [ ] **2.** Tag inputs with durability levels (`Low`, `Medium`, `High`) to skip walking unchanged standard-library dependencies.
- [ ] **3.** Track memoized query values generically using `Box<dyn Any>` and a user-supplied equality comparator.
- [ ] **4.** Build a small expression spreadsheet or DAG build tool powered by your incremental engine.

### 36 — GPU-Accelerated Terminal Emulator

- [ ] **1.** Pair the parser with a fixed-capacity ring-buffer terminal grid tracking cursor position, SGR colors, and scrollback.
- [ ] **2.** Add UTF-8 multi-byte decoding inside `State::Ground` so Unicode characters emit complete `char`s.
- [ ] **3.** Support DEC private mode CSI sequences (`ESC [ ? 1049 h/l`) for alternate screen switching.
- [ ] **4.** Spawn a shell over a POSIX PTY (`openpty` / `portable-pty`) and render the grid at 60+ FPS.

### 37 — 3D Rigid-Body Physics Engine (XPBD)

- [ ] **1.** Run multiple Gauss-Seidel constraint iterations per substep so chains of particles stay rigid without dropping `h`.
- [ ] **2.** Add a ground-plane contact constraint with Coulomb friction restitution.
- [ ] **3.** Implement spatial hashing broad-phase culling to detect sphere-sphere collisions in O(n) average time.
- [ ] **4.** Extend particles with unit-quaternion orientations and inertia tensors for full 3D rigid-body joints.

### 38 — Immediate / Retained GPU GUI Framework

- [ ] **1.** Add an iterative freeze loop when clamped items leave leftover free space so remaining unclamped siblings absorb the excess.
- [ ] **2.** Extend `FlexContainer` with a recursive arena-indexed tree of nodes supporting nested row-in-column layouts.
- [ ] **3.** Implement cross-axis alignment (`Start`, `Center`, `End`, `Stretch`) and flex wrapping.
- [ ] **4.** Emit instanced rounded-rectangle SDF draw quads from resolved `Rect` outputs for GPU rendering.

### 39 — Geometry Kernel, CSG & 3D Mesh Slicer

- [ ] **1.** Add polynomial smooth-union (`smin`) and rigid transform wrappers (`Translate`, `Rotate`) to `Sdf`.
- [ ] **2.** Sample a 2D slice grid across `z = layer_z`, stitch Marching Squares segments into closed polygon loops, and compute winding orientation.
- [ ] **3.** Implement 3D Marching Cubes (8-corner bitmask + edge lookup table) to export binary STL triangle meshes.
- [ ] **4.** Use an arena-indexed half-edge mesh to validate manifoldness and compute mesh volume/surface area.

### 40 — Package Manager & SAT Dependency Resolver

- [ ] **1.** Replace chronological backtracking with PubGrub / CDCL conflict-driven clause learning and incompatibility tracking.
- [ ] **2.** Format human-readable error chains explaining which two packages forced conflicting version constraints.
- [ ] **3.** Emit deterministic lockfiles sorted by package name with SHA-256 content digests.
- [ ] **4.** Add optional feature unification and dev-dependency separation to `Package`.

## Tier 3 — Interop, WebAssembly, Data, Embedded & Security

Full guide: [tiers/tier_3_interop_domains.md](tiers/tier_3_interop_domains.md)

### 41 — C FFI Safe Wrapper & Polyglot Native Extension

- [ ] **1.** Add an opaque heap-allocated handle (`Box::into_raw` / `Box::from_raw`) with `create` and `free` C functions and a safe `Drop` wrapper.
- [ ] **2.** Export a C header with `cbindgen` and call `c_point_distance` and `c_greeting_len` from a small C program.
- [ ] **3.** Add a `c_polyline_length(pts: *const CPoint, len: usize, out: *mut f64) -> CStatus` function that handles zero-length slices safely.
- [ ] **4.** Expose the distance engine to Python with PyO3 and release the GIL for batch calculations.

### 42 — WebAssembly Compute App & WASI Plugin Host

- [ ] **1.** Decode the Export section (id 7) to list exported function names and indices from a compiled `.wasm` binary.
- [ ] **2.** Enforce a maximum linear memory page cap by parsing the Memory section (id 5) limits.
- [ ] **3.** Add a signed LEB128 (`i32`) decoder for WASM constant expressions and branch offsets.
- [ ] **4.** Compile a compute kernel to `wasm32-unknown-unknown` and run it inside `wasmtime` with fuel metering enabled.

### 43 — Columnar Query Engine & SIMD Vectorized Analytics

- [ ] **1.** Add a dictionary-encoded string column (`dict: Vec<String>`, `codes: Vec<u32>`) and filter directly on integer codes.
- [ ] **2.** Benchmark branchy vs. branchless `masked_sum` across low, medium, and high selectivity ratios.
- [ ] **3.** Implement late materialization: filter multiple predicate columns using packed `u64` bitmasks before touching payload columns.
- [ ] **4.** Parallelize morsel-sized chunks (e.g., 64K rows) with `rayon` and merge per-thread group accumulators.

### 44 — Async Embedded Firmware (#![no_std] Hardware)

- [ ] **1.** Convert `RingBuffer` to a lock-free SPSC ring buffer using `AtomicUsize` indices and `Ordering::Acquire`/`Release`.
- [ ] **2.** Remove the `Copy + Default` bound by storing `[MaybeUninit<T>; N]` and implementing `Drop` safely.
- [ ] **3.** Add an embedded-hal-style typestate UART/I2C mock driver with compile-time pin-mode transitions.
- [ ] **4.** Run the ring buffer inside a `#![no_std]` crate targeting `thumbv7em-none-eabihf` under QEMU.

### 45 — Constant-Time Cryptography & Minimal TLS 1.3

- [ ] **1.** Add a `SecretBytes` wrapper that overwrites its buffer with volatile zero writes in `Drop`.
- [ ] **2.** Implement ChaCha20 quarter-round stream encryption and verify against RFC 8439 test vectors.
- [ ] **3.** Add RFC 5869 Test Cases 2 and 3 (long inputs and empty salt/info) to the test suite.
- [ ] **4.** Wire HKDF-Expand-Label into the TLS 1.3 key schedule and verify against RFC 8448 vectors.

### 46 — Distributed Message Broker (Mini-Kafka)

- [ ] **1.** Replace the in-memory `Vec<u8>` segments with `std::fs::File` append/seek and add a crash-recovery tail scanner.
- [ ] **2.** Upgrade the checksum from FNV-1a to CRC32C and add a test that flips a payload bit to prove corruption rejection.
- [ ] **3.** Implement consumer-group offset commits stored in an internal compacted `__consumer_offsets` topic.
- [ ] **4.** Add key-based log compaction that retains only the latest record per message key.

### 47 — Time-Series Database (TSDB)

- [ ] **1.** Add Gorilla XOR floating-point value compression tracking leading and trailing zero counts.
- [ ] **2.** Measure compression ratio (bits per sample) on real 1s-interval telemetry with ±2s jitter.
- [ ] **3.** Partition chunks by 2-hour windows and add an inverted tag index mapping `(key, value)` to series IDs.
- [ ] **4.** Implement retention-policy eviction that drops expired blocks while keeping active chunks writable.

### 48 — Physically Based (PBR) Monte Carlo Path Tracer

- [ ] **1.** Combine `distribution_ggx`, `geometry_smith_ggx`, and `fresnel_schlick` into a full Cook-Torrance specular BRDF evaluator.
- [ ] **2.** Build a BVH tree using the Surface Area Heuristic (SAH) and accelerate scene ray queries.
- [ ] **3.** Add cosine-weighted hemisphere and GGX importance sampling with Multiple Importance Sampling (MIS).
- [ ] **4.** Write a progressive tile-based renderer that outputs an HDR image (PPM or OpenEXR).

### 49 — Zero-Copy Binary Serialization Framework (Mini-rkyv)

- [ ] **1.** Extend the format with a zero-copy `ArchivedSlice<'a, u32>` validating element alignment (`addr % 4 == 0`).
- [ ] **2.** Add an `ArchivedMap` or nested `ArchivedRecord` referencing another relative offset further in the buffer.
- [ ] **3.** Write a `cargo-fuzz` harness feeding arbitrary byte slices into `read_record_zero_copy` to verify panic-freedom.
- [ ] **4.** Create a companion proc-macro crate deriving zero-copy readers for plain `#[repr(C)]` structs.

### 50 — Vector Database & HNSW Nearest-Neighbor Index

- [ ] **1.** Add multi-layer HNSW construction with exponential level assignment and heuristic neighbor pruning.
- [ ] **2.** Replace `Vec::sort_by` candidate pops with `BinaryHeap` max/min heaps using a `TotalOrd` wrapper.
- [ ] **3.** Implement scalar int8 quantization for embeddings and compare recall@10 against `f32` search.
- [ ] **4.** Add metadata pre-filtering using a `Vec<u64>` bitset during graph traversal.

### 51 — Tensor Autograd Engine & Neural Network Runtime

- [ ] **1.** Verify `Tape::backward` automatically against centered finite differences `(f(x+h) - f(x-h)) / (2h)`.
- [ ] **2.** Add `exp`, `log`, and `div` ops and train a small XOR MLP using SGD on `Tape`.
- [ ] **3.** Lift `Tape` from scalar `f64` nodes to `Matrix` nodes with matmul and bias-broadcast backward rules.
- [ ] **4.** Add cache blocking (tiling) to `matmul` and benchmark on 512×512 matrices.

### 52 — SSH Client & Server Implementation

- [ ] **1.** Swap the FNV-1a tag for HMAC-SHA256 (reusing Project 45) to match real cryptographic MAC strength.
- [ ] **2.** Implement SSH `SSH_MSG_KEXINIT` and `SSH_MSG_NEWKEYS` message parsing on top of `decode_packet`.
- [ ] **3.** Add CSPRNG random padding bytes and verify that length checks are safe against untrusted oversized packets.
- [ ] **4.** Build a minimal async multiplexed channel table (`SSH_MSG_CHANNEL_DATA` / window adjust) over `tokio::net::TcpStream`.

### 53 — Recursive DNS Resolver & Authoritative Server

- [ ] **1.** Add full 12-byte DNS header and Question/Resource Record (`A`, `AAAA`, `NS`, `CNAME`) parsers.
- [ ] **2.** Build a UDP DNS server with automatic TCP fallback when the `TC` (truncated) flag is set.
- [ ] **3.** Add a TTL-aware in-memory response cache that decrements TTLs on cache hits.
- [ ] **4.** Implement iterative resolution starting from the root nameserver hints.

### 54 — Static Analysis Linter & Auto-Formatter

- [ ] **1.** Add a `Doc::FlatAlt(Doc, Doc)` node so trailing commas appear only when a group breaks across lines.
- [ ] **2.** Build a small expression parser producing a trivia-preserving CST and format it through `Doc`.
- [ ] **3.** Add a lint rule visitor that emits source-span diagnostics and auto-fix text edits.
- [ ] **4.** Memoize or short-circuit `Group` flatness checks to guarantee linear rendering time on deeply nested ASTs.

### 55 — Zero-Dependency LLM Inference Engine (GGUF)

- [ ] **1.** Quantize the activation vector `x` to `Q8_0` as well and compute the block inner product using pure integer `i32` accumulation.
- [ ] **2.** Implement Rotary Positional Embeddings (RoPE) for attention query/key vectors.
- [ ] **3.** Add a `Q4_0` 4-bit block packer storing two signed nibbles per byte with an `f16`-style scale.
- [ ] **4.** Parse a real GGUF header (magic, version, tensor metadata table) via `std::fs::File`.

### 56 — Low-Latency Limit Order Book & Matching Engine

- [ ] **1.** Add an `order_id -> (Side, price)` index so `cancel` avoids scanning unrelated price levels.
- [ ] **2.** Support Market, IOC (Immediate-or-Cancel), and FOK (Fill-or-Kill) order types.
- [ ] **3.** Replace `VecDeque` heap allocations with a pre-allocated slab arena and intrusive doubly-linked list nodes.
- [ ] **4.** Add a latency histogram (HDR-style buckets) measuring p50, p99, and p99.9 submit latency over 1M synthetic orders.

### 57 — Userspace VPN Tunnel (WireGuard-Style)

- [ ] **1.** Expand the replay window to 2048 bits using a `[u64; 32]` circular word array matching RFC 6479.
- [ ] **2.** Pair `ReplayWindow` with an AEAD packet encrypt/decrypt stub rejecting replayed nonces before touching decrypt state.
- [ ] **3.** Add a stateful key-rotation timer tracking `rekey_after_time` and `reject_after_messages` thresholds.
- [ ] **4.** Write a property test checking arbitrary shuffled permutations never accept the same sequence number twice.

### 58 — Graph Database & Datalog Query Engine

- [ ] **1.** Store the `seen` frontier as a packed `Vec<u64>` bitset and measure speedup on dense graphs.
- [ ] **2.** Implement bottom-up semi-naive evaluation for a general two-rule Datalog program (e.g., `same_generation(x, y)`).
- [ ] **3.** Add triangle counting using sorted CSR neighbor-slice intersection (`merge join`).
- [ ] **4.** Implement iterative PageRank over the CSR arrays and verify rank sum converges to `1.0`.

### 59 — Geospatial R-Tree Index & Vector Tile Server

- [ ] **1.** Upgrade node splitting from center-sort median split to Guttman's quadratic split or R*-Tree overlap-minimizing split.
- [ ] **2.** Implement k-nearest-neighbor (`k-NN`) search using a min-heap ordered by minimum distance from point to `BBox`.
- [ ] **3.** Add Haversine great-circle distance calculation for geographic `(lon, lat)` queries.
- [ ] **4.** Encode queried points and clipped polylines into Mapbox Vector Tile (MVT) protobuf wire format.

### 60 — Video Codec & MP4 Container Demuxer

- [ ] **1.** Compose `dct_1d_8` across rows then columns to implement a separable 8×8 2D DCT and IDCT.
- [ ] **2.** Add a quantization matrix + run-length zig-zag encoder and inspect reconstruction error vs. bitrate.
- [ ] **3.** Recursively descend into container MP4 boxes (`moov`, `trak`, `mdia`, `minf`, `stbl`) to locate sample tables.
- [ ] **4.** Add BT.601 YUV420-to-RGB conversion and output decoded frames as PPM images.

## Tier 4 — Advanced Systems, `unsafe` & Runtime Internals

Full guide: [tiers/tier_4_unsafe_internals.md](tiers/tier_4_unsafe_internals.md)

### 61 — Mini Async Runtime

- [ ] **1.** Add a `spawn_join` handle returning a `Future<Output = T>` backed by an `Rc<RefCell<Option<T>>>` result slot.
- [ ] **2.** Replace the `BTreeMap` timer queue with a hierarchical hashed timing wheel for O(1) timer insertion.
- [ ] **3.** Implement a `select_first(a, b)` combinator that polls two pinned futures and returns the first ready output.
- [ ] **4.** Add a multi-threaded work-stealing scheduler prototype using `Arc` wakers and per-worker deques.

### 62 — Lock-Free Ring Buffer & Custom Allocator

- [ ] **1.** Add `try_push_batch` and `try_pop_batch` to amortize atomic loads across multiple elements.
- [ ] **2.** Verify the ring buffer under `cargo miri test` to confirm zero aliasing or uninitialized-read UB.
- [ ] **3.** Implement a fixed-size `SlabAllocator<T>` reusing freed slots via an intrusive free-list index.
- [ ] **4.** Cache the peer cursor locally on `Producer` and `Consumer` to eliminate unnecessary cross-core atomic loads.

### 63 — Raft Replicated State Machine

- [ ] **1.** Add log conflict truncation optimization where followers report their conflicting term and first index to skip multiple indices per RTT.
- [ ] **2.** Build a deterministic seeded network simulator that drops, delays, duplicates, and reorders `Action::Send` messages.
- [ ] **3.** Implement `InstallSnapshot` RPC handling and log compaction once the log exceeds a threshold length.
- [ ] **4.** Write a linearizability checker asserting all nodes commit identical commands at every log index.

### 64 — Linux Container Runtime (Mini-Docker)

- [ ] **1.** Extend `parse_memory_max` to accept optional `K`, `M`, and `G` IEC suffixes when parsing human-readable container specs.
- [ ] **2.** Add a `SeccompPolicy` allowlist evaluator mapping syscall numbers to `Allow`/`Trap`/`Kill` actions.
- [ ] **3.** Add a Linux `OverlaySpec` validator checking `lowerdir`, `upperdir`, `workdir`, and `merged` paths.
- [ ] **4.** Wire the validated config into `unshare(2)` / `clone(2)` via `rustix` inside a Linux VM.

### 65 — Userspace TCP/IP Stack (RFC 793)

- [ ] **1.** Add an IPv4 header encoder/decoder and verify end-to-end checksums across IPv4 + TCP.
- [ ] **2.** Implement active-open transitions (`SynSent`, `FinWait1`, `FinWait2`, `TimeWait`) for client connections.
- [ ] **3.** Add an out-of-order receive buffer and sliding-window flow control tracking `rcv_wnd`.
- [ ] **4.** Implement a retransmission timer queue with exponential backoff and duplicate-ACK fast retransmit.

### 66 — eBPF XDP Packet Filter & Kernel Profiler

- [ ] **1.** Add 16-bit and 32-bit packet loads (`LoadPktU16`, `LoadPktU32`) requiring `offset + width <= proven_len`.
- [ ] **2.** Support register-to-register ALU instructions (`MovReg`, `AddReg`) and track exact non-zero divisor invariants.
- [ ] **3.** Add a simulated BPF hash map (`MapLookup`, `MapUpdate`) to count dropped packets per source IP.
- [ ] **4.** Verify full CFG paths with a worklist fixed-point solver instead of single-pass forward scanning.

### 67 — Optimizing Compiler & Native JIT Engine

- [ ] **1.** Add bitwise ops (`And`, `Or`, `Xor`, `Shl`) and corresponding algebraic identities (`x ^ x -> 0`, `x & 0 -> 0`).
- [ ] **2.** Implement global value numbering (GVN) to eliminate redundant duplicate expressions.
- [ ] **3.** Add basic blocks with `Phi` nodes and conditional branches, then run sparse conditional constant propagation (SCCP).
- [ ] **4.** Lower optimized SSA instructions to x86_64 or AArch64 machine bytes into a `Vec<u8>` buffer.

### 68 — FUSE Userspace Filesystem

- [ ] **1.** Implement `link(parent, name, existing_ino)` for hard links and verify inode deletion only occurs when `nlink == 0`.
- [ ] **2.** Add `rename(old_parent, old_name, new_parent, new_name)` handling same-dir and cross-dir atomic moves.
- [ ] **3.** Implement symbolic links (`NodeKind::Symlink`) with cycle detection in `resolve_path`.
- [ ] **4.** Add a block-level LRU cache layer tracking dirty blocks and flush statistics.

### 69 — QUIC Transport Protocol Implementation

- [ ] **1.** Store contiguous segments in a `BTreeMap<u64, Vec<u8>>` interval map instead of per-byte entries to handle megabyte streams efficiently.
- [ ] **2.** Add `MAX_STREAM_DATA` flow-control enforcement rejecting chunks past the peer's advertised credit limit.
- [ ] **3.** Implement QUIC packet number reconstruction (RFC 9000 Appendix A.3) from truncated 1–4 byte headers.
- [ ] **4.** Add `ACK` range encoding and loss-detection timer tracking for unacknowledged packets.

### 70 — Lock-Free Concurrent Hash Map

- [ ] **1.** Add a dynamic resize wrapper that allocates a double-sized table and cooperatively migrates entries.
- [ ] **2.** Implement `compare_exchange_entry(key, current, new)` for atomic lock-free read-modify-write updates.
- [ ] **3.** Compare throughput against `std::sync::RwLock<HashMap<u64, u64>>` across 1, 2, 4, and 8 threads.
- [ ] **4.** Build an epoch-based reclamation prototype to safely free retired table buffers without global locks.

### 71 — io_uring Asynchronous Storage & Network Server

- [ ] **1.** Add out-of-order completion (`complete_id(user_data, result)`) simulating varying NVMe latency.
- [ ] **2.** Support linked SQEs (`IOSQE_IO_LINK`) where failure of a parent op cancels its chained successor.
- [ ] **3.** Wrap `IoRing` in a safe `Future` returning the owned buffer upon completion and handling early drop.
- [ ] **4.** Track submission/completion ring wraparound counters (head/tail) modeling kernel-shared memory pages.

### 72 — Source-Level Interactive Debugger

- [ ] **1.** Parse a minimal DWARF v4 line-number program state machine (`DW_LNS_advance_pc`, `DW_LNS_advance_line`, `DW_LNS_copy`).
- [ ] **2.** Add conditional breakpoints by associating an expression predicate with each saved address.
- [ ] **3.** Implement a mock `single_step` helper that restores the original byte, advances PC, and re-arms INT3.
- [ ] **4.** Support decoding a stack backtrace by walking simulated frame-pointer (`rbp`) chains.

### 73 — Native ELF / Mach-O Linker

- [ ] **1.** Add section alignment padding (e.g., 16-byte aligned text sections filled with `0x90` NOP bytes).
- [ ] **2.** Implement weak global symbols where a strong definition overrides a weak one without duplicate errors.
- [ ] **3.** Add garbage-collection of unreachable sections starting from an entry symbol (`_start` / `main`).
- [ ] **4.** Emit a minimal valid 64-bit ELF header and `PT_LOAD` program header around the linked bytes.

### 74 — Coverage-Guided Fuzzer (Mini-AFL)

- [ ] **1.** Add arithmetic (+/- 1..35), interesting-value, insert/delete, and splice mutators to build a havoc stage.
- [ ] **2.** Implement a corpus scheduler favoring smaller, faster inputs that cover rare edges.
- [ ] **3.** Add greedy crash input minimization (delta debugging) preserving the triggering branch signature.
- [ ] **4.** Test the tracker by fuzzing a tiny intentionally buggy parser function inside a unit test.

### 75 — Dynamic Binary Translator & CPU Emulator

- [ ] **1.** Add `LUI`, `AUIPC`, `JALR`, `BLT`, and `BNE` instructions plus an RV32I assembler helper for tests.
- [ ] **2.** Group sequential decoded instructions into cached basic blocks (`BTreeMap<u32, Vec<Insn>>`) to simulate a translation cache.
- [ ] **3.** Add a basic register liveness / constant-folding pass over decoded basic blocks.
- [ ] **4.** Intercept `ECALL` numbers (`a7`) to emulate simple `write` and `exit` guest syscalls.

### 76 — Continuous eBPF Production Profiler

- [ ] **1.** Add a `diff(baseline, current)` method emitting signed deltas to spot latency regressions.
- [ ] **2.** Implement prefix/substring filtering so callers can zoom into a subtree (e.g., only stacks containing `tokio`).
- [ ] **3.** Generate an inline SVG flamegraph rectangle layout directly from folded stacks.
- [ ] **4.** Compress identical frame strings using a string interner table to cut heap memory on large profiles.

### 77 — Software-Defined Radio (SDR) DSP Receiver

- [ ] **1.** Replace the O(n^2) DFT with an in-place radix-2 Cooley-Tukey FFT and apply a Hann window.
- [ ] **2.** Implement a windowed-sinc low-pass FIR filter and 4x decimation stage for broadcast FM audio.
- [ ] **3.** Add an ADS-B Manchester preamble detector scanning magnitude envelopes for the `1010000101` pulse pattern.
- [ ] **4.** Measure throughput over 1M synthetic IQ samples using chunked iterators to encourage auto-vectorization.

### 78 — High-Frequency Multicast Feed Handler

- [ ] **1.** Add A/B multicast line arbitration tracking two redundant feeds sharing the same sequence space.
- [ ] **2.** Cap maximum tracked gap size to prevent unbounded memory growth if a sequence jump occurs.
- [ ] **3.** Implement a fixed-size resequencing ring buffer that holds out-of-order payloads until gaps fill.
- [ ] **4.** Emit snapshot-recovery request triggers whenever a gap remains open beyond a configurable message threshold.

### 79 — Static Taint & Symbolic Execution Engine

- [ ] **1.** Add boolean comparison nodes (`Eq`, `Lt`, `And`, `Not`) to represent branch path conditions.
- [ ] **2.** Implement a bounded brute-force / interval solver finding concrete inputs that satisfy a path constraint.
- [ ] **3.** Build a tiny stack-bytecode interpreter that forks symbolic states on conditional jumps.
- [ ] **4.** Export simplified `SymExpr` path predicates in SMT-LIB2 s-expression format for Z3.

### 80 — Distributed File System (Mini-GFS / Ceph)

- [ ] **1.** Add heartbeat timeout tracking that marks chunk servers unhealthy and computes re-replication plans for under-replicated chunks.
- [ ] **2.** Implement lease expiration and version numbers on chunk primaries to prevent split-brain concurrent appends.
- [ ] **3.** Support placement constraints (e.g., excluding a draining rack or requiring a minimum free-space headroom percentage).
- [ ] **4.** Replace FNV-1a with IEEE CRC32 (table-driven in pure `std`) and verify per-64KB block checksums.

## Tier 5 — Grandmaster Challenges

Full guide: [tiers/tier_5_grandmaster.md](tiers/tier_5_grandmaster.md)

### 81 — Preemptive #![no_std] Operating System Kernel

- [ ] **1.** Add 5-level paging (LA57) support with a fifth 9-bit PML5 index and 57-bit canonical check.
- [ ] **2.** Extend `Task` with a static priority level and implement multi-level feedback queue (MLFQ) scheduling.
- [ ] **3.** Model a `PageTable` map translating virtual page numbers to physical frames with `PRESENT`, `WRITABLE`, and `USER` flags.
- [ ] **4.** Add tick accounting (`ticks_run`, `context_switches`) to measure scheduler fairness across mixed workloads.

### 82 — Type-1 Hypervisor / Virtual Machine Monitor (VMM)

- [ ] **1.** Support splitting `read`/`write` transparently across two adjacent mapped regions.
- [ ] **2.** Add a `unmap_region(slot)` method and handle clean slot recycling.
- [ ] **3.** Implement a read-only `ROM` flag on `MemoryRegion` that returns a fault error on guest writes.
- [ ] **4.** Attach a minimal MMIO exit callback table so accesses in an unbacked MMIO window emulate a 16550 serial console.

### 83 — WebAssembly Runtime & Optimizing JIT Compiler

- [ ] **1.** Add structured control flow frames (`Block`, `Loop`, `If`, `Else`, `End`) with polymorphic unreachable stack handling.
- [ ] **2.** Add integer conversion instructions (`I32WrapI64`, `I64ExtendI32S`) and bitwise ops.
- [ ] **3.** Write a stack-to-register bytecode interpreter executing validated `FuncSpec` functions.
- [ ] **4.** Detect unused locals or dead stack values in an extra lint pass.

### 84 — Distributed Transactional SQL Database

- [ ] **1.** Implement Serializable Snapshot Isolation (SSI) tracking read-sets to detect write skew anomalies.
- [ ] **2.** Add garbage collection (`vacuum`) to prune historical versions older than the minimum active `snapshot_ts`.
- [ ] **3.** Support range scans (`scan(tx, start, end)`) merging snapshot history with buffered writes.
- [ ] **4.** Add a Two-Phase Commit (`prepare`/`commit_prepared`) coordinator across two `MvccStore` shards.

### 85 — Deterministic Simulation Testing Engine

- [ ] **1.** Add packet drop and duplication probabilities to `Simulator` seeded from the same PRNG.
- [ ] **2.** Model named nodes and network partitions that block or buffer messages between subsets of nodes.
- [ ] **3.** Add a crash-and-restart event that wipes volatile state while preserving simulated fsynced disk pages.
- [ ] **4.** Record a seed-reproducible invariant checker that shrinks failing schedules to minimal event counts.

### 86 — Hardware Ray-Tracing & Global Illumination Engine

- [ ] **1.** Upgrade `BvhNode::build` to use the Surface Area Heuristic (SAH) instead of median splitting.
- [ ] **2.** Flatten `BvhNode` into a cache-friendly contiguous `Vec<FlatBvhNode>` array for iterative traversal.
- [ ] **3.** Add Möller–Trumbore ray-triangle intersection and return the closest actual triangle hit.
- [ ] **4.** Implement simple lambertian path tracing with cosine-weighted hemisphere sampling over the BVH.

### 87 — Self-Hosting Systems Programming Language Compiler

- [ ] **1.** Add Hindley-Milner type inference using unification and type variables.
- [ ] **2.** Extend `Expr` with product types (`Tuple`, `Fst`, `Snd`) and sum types (`Match`).
- [ ] **3.** Write a tree-walking evaluator and verify progress/preservation on well-typed programs.
- [ ] **4.** Lower typed ASTs to a simple stack-machine bytecode or C backend.

### 88 — Distributed Object Store with Erasure Coding

- [ ] **1.** Precompute `exp` and `log` lookup tables to replace the 8-iteration `gf_mul` loop with O(1) table lookups.
- [ ] **2.** Generalize `(P, Q)` to arbitrary `(k, m)` Reed-Solomon encoding using a Vandermonde matrix and Gaussian elimination.
- [ ] **3.** Add per-shard CRC32 checksums to detect silent bit-rot before reconstruction.
- [ ] **4.** Benchmark encoding throughput on 1 MiB objects and compare row-wise vs. chunked memory access.

### 89 — Browser HTML/CSS Layout & GPU Paint Engine

- [ ] **1.** Support selector lists separated by `,` and functional pseudo-classes like `:not(...)` and `:is(...)`.
- [ ] **2.** Add `!important` and origin layers (user-agent, user, author) to `cascade_winner`.
- [ ] **3.** Build a minimal DOM tree matcher that determines whether a selector matches a given element node.
- [ ] **4.** Implement block-box margin/border/padding/content rectangle layout computation.

### 90 — Zero-Knowledge Proof (zk-SNARK / STARK) System

- [ ] **1.** Replace `u128` modulo reduction with Montgomery multiplication for faster inner butterfly loops.
- [ ] **2.** Add polynomial evaluation and Lagrange interpolation over multiplicative cosets.
- [ ] **3.** Implement a simple R1CS constraint checker (`(A·w) ∘ (B·w) = C·w`) over the same prime field.
- [ ] **4.** Add a Fiat-Shamir transcript helper hashing field elements to derive deterministic verifier challenges.

### 91 — Custom rustc Driver & MIR Static Analyzer

- [ ] **1.** Compute immediate dominators (`idom`) and build the dominator tree.
- [ ] **2.** Detect natural loops from back-edges `(u -> v)` where `v` dominates `u`.
- [ ] **3.** Add a reaching-definitions or uninitialized-variable forward dataflow analysis on the same `Cfg`.
- [ ] **4.** Compute post-dominators on the reversed CFG to identify control dependencies.

### 92 — Byzantine Fault-Tolerant (BFT) Consensus Engine

- [ ] **1.** Implement HotStuff's safe-node voting predicate combining the locked QC view and extension ancestry.
- [ ] **2.** Simulate the 3-chain commit rule (Prepare → Pre-Commit → Commit) over a vector of chained blocks.
- [ ] **3.** Add weighted validator stake voting with a `> 2/3 * total_stake` threshold.
- [ ] **4.** Generate compact slashing evidence structs containing both conflicting votes for equivocation.

### 93 — Distributed Stream Processing Engine (Mini-Flink)

- [ ] **1.** Add sliding (hopping) windows parameterized by both `window_size` and `slide`.
- [ ] **2.** Support session windows that merge adjacent events separated by less than an inactivity gap.
- [ ] **3.** Add key-partitioned windows (`key: String`) and checkpoint/restore snapshots via serializable state.
- [ ] **4.** Model Chandy-Lamport checkpoint barriers propagating across two chained operators.

### 94 — GPU Compute Fluid & Particle Physics Engine

- [ ] **1.** Replace the `HashMap` with a GPU-style flat `cell_start` / `cell_count` prefix-sum array.
- [ ] **2.** Filter candidate indices by exact Euclidean distance `<= search_radius`.
- [ ] **3.** Implement a simple SPH density and pressure accumulation loop using the Poly6 and Spiky kernels.
- [ ] **4.** Handle periodic boundary wrapping across a finite simulation domain box.

### 95 — Hardware-Accelerated Video Transcoder & Compositor

- [ ] **1.** Add A/V sync matching pairing reordered video frames against an audio clock with drop/repeat decisions.
- [ ] **2.** Track decoder-order vs. presentation-order latency statistics (min, max, average queue depth).
- [ ] **3.** Support discontinuous PTS resets (e.g., stream seek) via an explicit `reset()` method.
- [ ] **4.** Extend to hold frame metadata (I/P/B frame type) and handle keyframe-only fast-forward flushing.

### 96 — Formal Verification & SMT Solver Engine

- [ ] **1.** Add pure-literal elimination before branching.
- [ ] **2.** Upgrade unit propagation to use the two-watched-literals scheme.
- [ ] **3.** Add Conflict-Driven Clause Learning (CDCL) with 1-UIP backjumping.
- [ ] **4.** Write a DIMACS CNF parser to run standard benchmark files.

### 97 — Autonomous Robotics SLAM & Motion Planner

- [ ] **1.** Extend `Pose2D` with a `3×3` homogeneous matrix conversion and verify matrix multiplication agrees with `compose`.
- [ ] **2.** Implement a 2D Gauss-Newton pose-graph optimizer minimizing `∑ pose_error^T Ω pose_error`.
- [ ] **3.** Add a simple odometry noise simulator and loop-closure detector based on Euclidean distance.
- [ ] **4.** Generalize to 3D `SE(3)` poses using unit quaternions.

### 98 — Decentralized P2P Mesh & Kademlia DHT Network

- [ ] **1.** Add a ping-oldest eviction check so dead head peers can be replaced when a bucket is full.
- [ ] **2.** Implement iterative `FIND_NODE` lookup simulating `α`-parallel hops across a 50-node in-memory mesh.
- [ ] **3.** Add key-value `STORE` and `FIND_VALUE` RPCs with replication to the `k` closest peers.
- [ ] **4.** Add bucket refresh timestamps to prevent stale routing entries under node churn.

### 99 — Distributed Build & Remote Execution System

- [ ] **1.** Swap FNV-1a for a full pure-std SHA-256 digest (`[u8; 32]`).
- [ ] **2.** Implement a directory-tree digest mapping sorted relative paths and file permissions to Merkle nodes.
- [ ] **3.** Add an in-memory content-addressed storage (`CAS`) deduplicating identical file blobs across actions.
- [ ] **4.** Build an action cache keyed by `(command_argv, env_vars, input_tree_root)` to skip redundant builds.

### 100 — Full-Stack Capability-Based Microkernel OS

- [ ] **1.** Track parent-child derivation trees so revoking a root capability transitively revokes all descendants.
- [ ] **2.** Add a synchronous IPC endpoint object type transferring attenuated capabilities between processes.
- [ ] **3.** Build a minimal fault-restart supervisor that revokes a crashed driver's capabilities and respawns it cleanly.
- [ ] **4.** Add an audit log recording every `allocate`, `derive`, `validate` failure, and `revoke` event.

## Tier God — Frontier of Technology & Knowledge

Full guide: [tiers/tier_god_frontier.md](tiers/tier_god_frontier.md)

### 101 — Formally Verified Microkernel with Machine-Checked Proofs

- [ ] **1.** Add capability revocation that removes a parent capability and cascades to all transitively derived children.
- [ ] **2.** Track page-alignment invariants (4 KiB boundaries) and reject unaligned `Region` allocations.
- [ ] **3.** Model an IPC endpoint capability and prove a message can only be sent when both endpoints have valid non-overlapping buffers.
- [ ] **4.** Mirror `Region::overlaps` and `derive_cap` with Kani proof harnesses using `kani::any()` symbolic inputs.

### 102 — Fully Homomorphic Encryption (FHE) Compute Engine (TFHE / CKKS)

- [ ] **1.** Compute the exact failure threshold where `|e| >= delta / 2` and add a test demonstrating decryption wrap-around.
- [ ] **2.** Implement a public-key encryption routine that sums a random subset of zero-encryptions.
- [ ] **3.** Add gadget decomposition and key-switching to support relinearization after ciphertext multiplication.
- [ ] **4.** Implement a deterministic encrypted dot-product layer over quantized weights and compare against plaintext inference.

### 103 — Post-Quantum Cryptographic Suite & Hybrid Protocol Stack

- [ ] **1.** Replace `rem_euclid` in the butterfly hot loop with branchless Barrett or Montgomery reduction.
- [ ] **2.** Implement ML-KEM `ByteEncode_d` / `ByteDecode_d` bit-packing for `d = 12` polynomial coefficients.
- [ ] **3.** Add centered binomial distribution (CBD) sampling driven by a deterministic byte stream.
- [ ] **4.** Combine your NTT multiplication with a toy Module-LWE key encapsulation round-trip and check shared secrets match.

### 104 — Distributed Sparse-MoE & Speculative LLM Inference/Training Fabric

- [ ] **1.** Add a per-expert capacity factor that drops or overflows tokens once an expert exceeds `ceil(cap_factor * T * k / N)`.
- [ ] **2.** Implement simulated all-to-all dispatch latency modeling uneven vs balanced routing.
- [ ] **3.** Extend speculative verification to probabilistic rejection sampling using draft and target probability vectors.
- [ ] **4.** Add a router z-loss term penalizing excessively large logit magnitudes before softmax.

### 105 — Real-Time 4D Gaussian Splatting & Differentiable GPU Renderer

- [ ] **1.** Extend `Splat2D` to anisotropic 2x2 covariance matrices `(cxx, cxy, cyy)` via inverse Mahalanobis distance.
- [ ] **2.** Add analytical gradients with respect to splat position `(x, y)` and `opacity` using the reverse-mode transmittance recurrence.
- [ ] **3.** Add a simple gradient-descent fitting loop that optimizes splat colors to reconstruct a target 8x8 RGB tile.
- [ ] **4.** Bucket splats into 4x4 screen tiles by `3 * sigma` bounding box before rasterizing.

### 106 — Fault-Tolerant Quantum Circuit Simulator & Surface-Code QEC Decoder

- [ ] **1.** Add virtual boundary nodes along two opposite edges of the lattice to support odd-numbered syndrome configurations.
- [ ] **2.** Compare decoded error weight against exact BFS shortest-path matching for random pairs of defects.
- [ ] **3.** Introduce simulated erasure flags that pre-merge erased edges before cluster growth begins.
- [ ] **4.** Benchmark decode latency across distance-11 and distance-15 grids with 1% independent depolarizing noise.

### 107 — Dependently Typed Proof Assistant & Verified Code Extractor

- [ ] **1.** Upgrade substitution to full capture-avoiding substitution using fresh variable renaming (or switch to de Bruijn indices).
- [ ] **2.** Add product types (`Pair`, `Fst`, `Snd`) and unit type (`Unit`) with matching typing and reduction rules.
- [ ] **3.** Add dependent function types (`Pi`) and Normalization by Evaluation (NbE) for value-level type equality.
- [ ] **4.** Emit safe Rust source strings from well-typed closed expressions.

### 108 — RISC-V Zero-Knowledge Virtual Machine (zkVM)

- [ ] **1.** Add a small word-addressed memory array and a sorted memory-checking permutation argument over `(addr, clk, value)` tuples.
- [ ] **2.** Commit each trace column to a polynomial or hash-based Merkle tree and check Fiat-Shamir random-point evaluations.
- [ ] **3.** Add `Slt` (set less than) and `Jal` instructions and verify their range-check lookup constraints.
- [ ] **4.** Measure constraint verification time for a 10,000-step Fibonacci trace.

### 109 — Neuromorphic Spiking Neural Network (SNN) & Event-Camera Runtime

- [ ] **1.** Add a refractory counter to `LifNeuron` that suppresses integration for `t_ref` ms after each spike.
- [ ] **2.** Replace dense `Vec<Vec<f32>>` weights with a compressed sparse row (CSR) synaptic layout for zero-skipping fanout.
- [ ] **3.** Simulate a stream of timestamped `(x, y, polarity, t_us)` DVS camera events driving a 2D motion detector.
- [ ] **4.** Track eligibility traces per synapse so STDP updates run in O(1) per spike instead of pairing all past spikes.

### 110 — Whole-System Differentiable Multiphysics & Molecular Dynamics Engine

- [ ] **1.** Add viscous damping `-c * v` and compute joint gradients `(dL/dk, dL/dc)` simultaneously.
- [ ] **2.** Generalize to a coupled chain of N masses connected by Hooke springs with distinct stiffnesses.
- [ ] **3.** Implement checkpointing that stores only every `sqrt(T)`-th state and recomputes intermediate segments during the backward pass.
- [ ] **4.** Optimize an initial launch velocity `v0` so a damped projectile lands exactly on a target coordinate.

### 111 — Real-Time Brain-Computer Interface (BCI) Neural Decoder

- [ ] **1.** Upgrade the one-pole cascade to a second-order Butterworth biquad using Direct Form II Transposed.
- [ ] **2.** Replace global CAR with a median-based Common Median Reference (CMR) to stay robust against dead/noisy channels.
- [ ] **3.** Implement a simple template-matching spike sorter classifying detected waveforms by Euclidean distance to unit templates.
- [ ] **4.** Feed simulated spike counts into a 2D steady-state Kalman filter to decode cursor velocity.

### 112 — Autonomous Swarm Consensus & Spatial Mesh Operating System

- [ ] **1.** Refine the linearized trilateration estimate using 5 Gauss-Newton iterations on the exact nonlinear range residuals.
- [ ] **2.** Extend `trilaterate_2d` to 3D with a 3x3 normal-equation solver requiring at least 4 non-coplanar anchors.
- [ ] **3.** Implement a multi-round gossip simulation where agents converge toward the trimmed-mean consensus over a sparse graph.
- [ ] **4.** Add Gaussian ranging noise and verify estimation RMSE shrinks as more beacons are added.

### 113 — Rust-to-FPGA / ASIC High-Level Synthesis (HLS) Silicon Compiler

- [ ] **1.** Implement As-Late-As-Possible (ALAP) scheduling from `total_latency` and compute per-node scheduling slack (mobility).
- [ ] **2.** Identify and return the exact critical path of zero-slack nodes from input to output.
- [ ] **3.** Add initiation-interval (II) modulo scheduling to model pipelined loop iterations overlapping across cycles.
- [ ] **4.** Emit simple combinational/registered Verilog assignment statements from the computed `Schedule`.

### 114 — DNA Data Storage Codec & Error-Correcting Synthesis Pipeline

- [ ] **1.** Pack bytes into 5-trit / variable-length Huffman ternary symbols to raise storage density from 1.33 toward ~1.58 bits/nt.
- [ ] **2.** Add XOR fountain droplet encoding so the full file recovers even after 20% random strand dropouts.
- [ ] **3.** Implement Needleman-Wunsch or banded edit-distance alignment to handle insertion/deletion errors in `consensus_strand`.
- [ ] **4.** Reject DNA strands whose sliding 20-nt GC fraction drifts outside `[0.40, 0.60]`.

### 115 — Confidential Computing & Oblivious RAM (ORAM) Enclave Runtime

- [ ] **1.** Measure peak and average stash occupancy across 10,000 random accesses with `bucket_size = 2, 3, 4`.
- [ ] **2.** Simulate an untrusted host trace logger recording every accessed bucket index and verify accesses appear uniformly random.
- [ ] **3.** Add a fixed-size dummy-block pad so every tree write always emits exactly `bucket_size` encrypted blocks per level.
- [ ] **4.** Add recursive position maps so even the enclave position map fits in O(1) trusted memory.

### 116 — Neuro-Symbolic Program Synthesizer & E-Graph Equality Prover

- [ ] **1.** Add a rewrite-rule engine applying patterns such as `(* x 2) -> (<< x 1)` and `(+ x 0) -> x` until equality saturation.
- [ ] **2.** Add commutative/associative rules for `Add` and `Mul` and bound saturation by an iteration or node-count limit.
- [ ] **3.** Extend `ENode` with bitwise `And`/`Or`/`Xor` and synthesize branchless bit-twiddling identities.
- [ ] **4.** Emit a step-by-step rewrite proof trace connecting the input expression to the extracted minimum-cost form.

### 117 — Photonic & Analog In-Memory Compute Graph Compiler

- [ ] **1.** Add per-row weight quantization scales and quantify the SNR improvement over a single global matrix scale.
- [ ] **2.** Implement 2x2 Mach-Zehnder Interferometer (MZI) unitary decomposition (Clements mesh) for optical matrix multiplication.
- [ ] **3.** Search for the lowest `(weight_bits, adc_bits)` pair meeting a target SNR threshold (e.g., 30 dB).
- [ ] **4.** Add Monte Carlo thermal-noise trials and report mean/99th-percentile output classification accuracy.

### 118 — Interplanetary Delay-Tolerant Networking (DTN) Stack

- [ ] **1.** Add per-contact bandwidth capacity and bundle size so large bundles cannot exceed `rate * (end - depart)`.
- [ ] **2.** Extend route selection to prefer fewer hops when multiple routes share the same earliest arrival time.
- [ ] **3.** Add minimal CBOR encoding/decoding for RFC 9171 Bundle Protocol v7 primary blocks.
- [ ] **4.** Simulate a periodic Earth–Moon–Mars orbital schedule with occultation blackouts and verify bundle custody delivery.

### 119 — Real-Time Nanopore Basecaller & Pan-Genome Graph Aligner

- [ ] **1.** Replace the naive `O(n^2 log n)` suffix sort with prefix doubling (`O(n log^2 n)`) to index megabase sequences.
- [ ] **2.** Add `O(1)`-spaced suffix-array checkpoints and recover unstored positions via LF-mapping walks.
- [ ] **3.** Extend backward search to allow up to `k` substitutions (backtracking seed-and-extend alignment).
- [ ] **4.** Add a minimal GFA variation-graph parser and run k-mer seed lookup across branching paths.

### 120 — Self-Verifying Proof-Carrying Autonomous Operating System

- [ ] **1.** Add conditional forward jumps (`JmpIfZero`) and verify both branches agree on stack depth at every merge point.
- [ ] **2.** Attach a linear fuel/gas cost per opcode and enforce a worst-case execution-time certificate.
- [ ] **3.** Add a live hot-swap state-transfer function that validates schema compatibility between old and new stack snapshots.
- [ ] **4.** Compile verified stack bytecode down to an emitted C or x86-64/AArch64 straight-line instruction buffer.

## LeetCode Tier — Algorithmic & Competitive Mastery

Full guide: [tiers/tier_leetcode.md](tiers/tier_leetcode.md)

### LC-01 — Two-Pointer & Sliding-Window Pattern Toolkit

- [ ] **1.** Extend the toolkit with `three_sum(nums: &mut [i64], target: i64)` returning unique sorted triplets without duplicates.
- [ ] **2.** Add a zero-allocation ASCII fast path for `min_window_substring` using `[usize; 128]` frequency tables and benchmark against the `HashMap` version.
- [ ] **3.** Implement `trapping_rain_water(heights: &[u64]) -> u64` in O(n) time and O(1) extra space with converging pointers.
- [ ] **4.** Write a fuzz/property test comparing `min_window_substring` against an O(n^2) brute-force window checker on random UTF-8 strings.

### LC-02 — Stack & Monotonic Queue Pattern Library

- [ ] **1.** Implement a generic `MinStack<T: Ord + Copy>` supporting O(1) `push`, `pop`, `top`, and `min`.
- [ ] **2.** Add `daily_temperatures(temps: &[i32]) -> Vec<usize>` returning days until a warmer temperature.
- [ ] **3.** Extend `largest_rectangle_histogram` to solve `maximal_rectangle(matrix: &[Vec<u8>]) -> u64` row by row.
- [ ] **4.** Verify `sliding_window_max` against a naive O(n*k) scan across random arrays with duplicate values and negative numbers.

### LC-03 — Binary Tree Traversal & BST Operations Suite

- [ ] **1.** Add iterative preorder and postorder traversals using explicit stacks.
- [ ] **2.** Implement `bst_delete(root: &mut Option<Box<TreeNode>>, val: i64)` handling 0, 1, and 2 children cleanly with `.take()`.
- [ ] **3.** Add Morris O(1)-space inorder traversal and compare outputs against `inorder_iterative`.
- [ ] **4.** Serialize and deserialize a binary tree into a compact preorder `Vec<Option<i64>>` round-trip.

### LC-04 — HashMap Frequency & Prefix-Sum Query Engine

- [ ] **1.** Replace the sorted `Vec<char>` key in `group_anagrams` with `[u32; 26]` for lowercase ASCII inputs and measure the speedup.
- [ ] **2.** Implement a 2D difference-array engine supporting O(1) rectangular range updates followed by O(R*C) reconstruction.
- [ ] **3.** Add `count_subarrays_divisible_by_k(nums: &[i64], k: i64) -> usize` handling negative remainders via `rem_euclid`.
- [ ] **4.** Build `find_max_length_equal_01(bits: &[u8]) -> usize` by mapping `0 -> -1` and tracking earliest prefix-sum indices.

### LC-05 — Bit Manipulation & Number Theory Primitives

- [ ] **1.** Add `single_number_two_uniques(nums: &[i64]) -> (i64, i64)` isolating two unique elements via the lowest differing set bit.
- [ ] **2.** Implement deterministic 64-bit Miller-Rabin primality testing reusing your `u128`-safe `mod_pow`.
- [ ] **3.** Add `extended_gcd(a: i128, b: i128)` and `mod_inverse(a: u64, modulus: u64) -> Option<u64>`.
- [ ] **4.** Implement a segmented sieve to enumerate primes inside `[L, R]` when `R` is up to `10^12` and `R - L <= 10^6`.

### LC-06 — Graph Traversal, Topological Sort & Bipartite Checker

- [ ] **1.** Modify `kahn_toposort` to use a min-heap (`BinaryHeap<Reverse<usize>>`) to return the lexicographically smallest topological order.
- [ ] **2.** Implement iterative Tarjan's Strongly Connected Components (SCC) returning components in reverse topological order.
- [ ] **3.** Add bridge and articulation-point detection using DFS discovery and low-link timestamps.
- [ ] **4.** Add multi-source BFS returning shortest distances from any vertex in an initial `sources: &[usize]` slice.

### LC-07 — Dynamic Programming Pattern Solver (1D, 2D & Knapsack)

- [ ] **1.** Extend `lis_length` to reconstruct and return an actual longest strictly increasing subsequence using predecessor indices.
- [ ] **2.** Add `coin_change_ways(coins: &[usize], amount: usize) -> u64` counting distinct combinations (order-independent).
- [ ] **3.** Reconstruct the optimal edit script (Keep/Insert/Delete/Replace operations) for `edit_distance`.
- [ ] **4.** Compare `knapsack_01` against a top-down memoized solver across 500 randomized instances.

### LC-08 — Arena-Backed Trie & Prefix Autocomplete Engine

- [ ] **1.** Add `autocomplete(&self, prefix: &str, limit: usize) -> Vec<String>` returning up to `limit` lexicographically smallest matches.
- [ ] **2.** Implement `remove(&mut self, word: &str) -> bool` decrementing `prefix_count` and clearing unused links cleanly.
- [ ] **3.** Use the arena Trie to prune Word Search II backtracking over a 2D character grid.
- [ ] **4.** Refactor the trie into a compressed radix (Patricia) trie storing edge slice ranges and compare node counts.

### LC-09 — Disjoint Set Union (DSU) & Minimum Spanning Tree

- [ ] **1.** Implement a `RollbackDsu` (union-by-size without path compression) supporting `snapshot()` and `rollback(snap)` for offline dynamic connectivity.
- [ ] **2.** Add a weighted/potential DSU that tracks relative differences `potential[u] - potential[v]` to solve Evaluate Division style constraints.
- [ ] **3.** Implement Prim's MST algorithm with a binary heap and verify it agrees on total weight with `kruskal_mst`.
- [ ] **4.** Build a minimum-cost edge-addition checker that detects redundant edges forming cycles in streaming order.

### LC-10 — Priority Queue, Sweep-Line & Interval Scheduler

- [ ] **1.** Add `skyline_silhouette(buildings: &[(i64, i64, i64)]) -> Vec<(i64, i64)>` using event sorting and a lazy-deletion max-heap.
- [ ] **2.** Implement a max-heap simulation for `least_interval_cooldown` and verify it matches the O(n) closed-form result.
- [ ] **3.** Implement `interval_intersections(a: &[(i64, i64)], b: &[(i64, i64)]) -> Vec<(i64, i64)>` in O(n + m) time.
- [ ] **4.** Build an indexed binary heap supporting O(log n) `decrease_key` by external handle ID.

### LC-11 — Generic Segment Tree & Fenwick (BIT) Range-Query Crate

- [ ] **1.** Add binary lifting `lower_bound(&self, target: i64) -> usize` on `FenwickTree` for non-negative arrays to find the first prefix >= `target` in O(log n).
- [ ] **2.** Extend `LazySegTree` into a generic `LazyMonoidTree<M, A>` supporting both range-add and range-assign tags.
- [ ] **3.** Implement a 2D Fenwick tree supporting point updates and sub-rectangle sums in O(log R * log C).
- [ ] **4.** Add a `RangeMaxMonoid` and use `SegTree` to solve Range Maximum Query with dynamic point updates.

### LC-12 — Shortest Paths & Network Flow (Dijkstra, A*, Dinic)

- [ ] **1.** Add `min_cut_reachable(&self, s: usize) -> Vec<bool>` performing a BFS over positive residual capacity edges after `max_flow` finishes.
- [ ] **2.** Implement 0-1 BFS with a `VecDeque` and Bellman-Ford with negative-cycle detection.
- [ ] **3.** Add A* search accepting a heuristic closure `h: impl Fn(usize) -> u64` and verify optimality against Dijkstra.
- [ ] **4.** Extend `Dinic` with edge costs to implement Successive Shortest Path Min-Cost Max-Flow (MCMF).

### LC-13 — Advanced String Algorithms (KMP, Z, Manacher, SAM)

- [ ] **1.** Use `prefix_function` to find the shortest period of a string in O(n) time.
- [ ] **2.** Build a Suffix Automaton (SAM) on `&[u8]` to count all distinct substrings in O(n) time.
- [ ] **3.** Implement Aho-Corasick multi-pattern matching combining an arena Trie with BFS failure links.
- [ ] **4.** Cross-check `longest_palindrome_manacher` against `Eertree::longest_palindrome` (LC-19) on random byte slices.

### LC-14 — Bitmask DP, Digit DP & Tree Rerooting Optimizer

- [ ] **1.** Reconstruct the optimal TSP tour sequence by storing parent pointers or backtracking through `dp`.
- [ ] **2.** Add a Digit DP solver counting integers in `[L, R]` with no consecutive equal digits or a target digit sum.
- [ ] **3.** Extend `sum_of_distances_in_tree` to weighted edges `(u, v, w)`.
- [ ] **4.** Implement a Li Chao Tree (Convex Hull Trick) to optimize linear DP transitions from O(n^2) to O(n log n).

### LC-15 — Dual-Heap Sliding Median & Persistent Segment Tree

- [ ] **1.** Upgrade `PersistentArray` into a persistent frequency segment tree answering offline/online K-th smallest queries on any subarray `a[l..=r]`.
- [ ] **2.** Benchmark `sliding_window_median` with lazy deletion against a `BTreeMap` multiset implementation.
- [ ] **3.** Implement a randomized Treap supporting O(log n) split, merge, and lazy range reversal.
- [ ] **4.** Stress-test `sliding_window_median` on 10,000 random elements including heavy duplicates against sorting each window.

### LC-16 — Link-Cut Trees (Dynamic Forest Connectivity & Path Queries)

- [ ] **1.** Augment `LctNode` to support path minimum/maximum queries alongside path sums.
- [ ] **2.** Add lazy range addition (`add_path(u, v, delta)`) carefully maintaining subtree node counts `sz` in `pull`.
- [ ] **3.** Solve dynamic minimum spanning forest (online edge insertion replacing the heaviest cycle edge) using LCT over edge nodes.
- [ ] **4.** Increase the randomized oracle stress test to 100,000 operations and verify timing stays well under 1 second.

### LC-17 — Heavy-Light Decomposition (HLD) & Centroid Decomposition

- [ ] **1.** Extend `Hld` to support edge weights by storing each edge's weight on its deeper endpoint and excluding the LCA position in the final query.
- [ ] **2.** Combine `Hld` with `LazySegTree` (from LC-11) for range-add along arbitrary paths and whole-subtree updates (`[pos[u], pos[u] + size[u] - 1]`).
- [ ] **3.** Implement Centroid Decomposition on the same tree representation to answer dynamic nearest-marked-node distance queries in O(log n).
- [ ] **4.** Benchmark HLD path queries against binary-lifting LCA on a 100,000-node random tree.

### LC-18 — Fast Fourier Transform (FFT / NTT) & Polynomial Algebra

- [ ] **1.** Wrap field elements in a `ModInt<const P: u64>` struct implementing `Add`, `Sub`, `Mul`, and `Neg`.
- [ ] **2.** Implement polynomial inversion `poly_inv(a, k)` modulo `x^k` via Newton's doubling method.
- [ ] **3.** Add polynomial division with remainder using reversed polynomials and `poly_inv`.
- [ ] **4.** Implement an arbitrary-modulus convolution using three NTT primes and the Chinese Remainder Theorem (CRT).

### LC-19 — Linear-Time Suffix Tree (Ukkonen) & Palindromic Tree (Eertree)

- [ ] **1.** Implement a `[usize; 26]` fast-path node layout for lowercase ASCII inputs and benchmark against `HashMap<u8, usize>`.
- [ ] **2.** Add a `distinct_palindromes(&self) -> Vec<&[u8]>` method reconstructing zero-copy slices directly from `self.text`.
- [ ] **3.** Implement Ukkonen's O(n) online Suffix Tree using arena nodes and `(start, end)` edge intervals.
- [ ] **4.** Solve Longest Common Substring of two strings by combining your suffix structure with owner bitmasks.

### LC-20 — Computational Geometry Kernel (Convex Hull, Half-Planes & Voronoi)

- [ ] **1.** Implement `point_in_convex_polygon(hull: &[Point], p: Point) -> bool` in O(log n) using binary search over fan triangles.
- [ ] **2.** Add exact segment-segment intersection using orientation predicates and collinear bounding-box checks.
- [ ] **3.** Implement Minkowski sum of two CCW convex polygons in O(n + m) time.
- [ ] **4.** Add half-plane intersection (Sutherland-Hodgman or sorted-angle deque) to compute the feasible region of linear inequalities.

## Algorithms Hall of Fame — 40 Landmark Algorithms

Full guide: [tiers/tier_algorithms_hof.md](tiers/tier_algorithms_hof.md)

### ALG-01 — Dijkstra, Bidirectional Dijkstra & A* Search

- [ ] **1.** Verify A* explores strictly fewer settled nodes than Dijkstra on a large 2D grid with Manhattan heuristic.
- [ ] **2.** Add path reconstruction to `bidirectional_dijkstra` by tracking the meeting vertex and stitching forward and reverse parent chains.
- [ ] **3.** Compare `BinaryHeap` runtime against a 4-ary heap (d-ary heap) on dense synthetic graphs.
- [ ] **4.** Detect unreachable pairs and zero-weight cycles cleanly using `checked_add` and an explicit test suite.

### ALG-02 — Quicksort, Timsort & Pattern-Defeating Quicksort (pdqsort)

- [ ] **1.** Add Timsort's `minrun` insertion-sort extension so short runs are grown to at least 32–64 elements before merging.
- [ ] **2.** Implement Timsort's merge-collapse stack invariants (`len(A) > len(B) + len(C)` and `len(B) > len(C)`) and galloping mode.
- [ ] **3.** Add a deterministic heapsort fallback inside `quicksort_3way` (introsort) when recursion depth exceeds `2 * log2(n)`.
- [ ] **4.** Benchmark both algorithms against `slice::sort` and `slice::sort_unstable` on organ-pipe, nearly-sorted, and all-equal inputs.

### ALG-03 — Red-Black Tree & AVL Self-Balancing Maps

- [ ] **1.** Implement `remove(&mut self, key: &K) -> Option<V>` with in-order successor replacement, arena free-list reuse, and rebalancing up the path.
- [ ] **2.** Add `predecessor(&self, key: &K)` and `successor(&self, key: &K)` queries returning `Option<(&K, &V)>` in O(log n) time.
- [ ] **3.** Implement an ordered range iterator `range(&self, lo: &K, hi: &K)` that skips subtrees outside `[lo, hi]`.
- [ ] **4.** Compare worst-case tree height and rotation counts between AVL and a Red-Black tree over 100,000 sequential and random inserts.

### ALG-04 — PageRank & HITS Link-Analysis Engine

- [ ] **1.** Extend `pagerank` into Personalized PageRank (PPR) by accepting a non-uniform teleportation vector `personalization: &[f64]`.
- [ ] **2.** Switch from row-push to column-pull (CSC) layout so multi-threaded updates avoid atomic adds on target ranks.
- [ ] **3.** Test convergence rate as damping factor `d` moves from `0.5` to `0.99` and verify spectral-gap behavior.
- [ ] **4.** Implement top-k ranking extraction and compare PageRank vs. HITS scores on a small citation graph.

### ALG-05 — Cooley-Tukey Fast Fourier Transform (FFT)

- [ ] **1.** Precompute twiddle factor tables once per stage to eliminate repeated complex multiplies and reduce cumulative floating-point drift.
- [ ] **2.** Implement fast polynomial multiplication / linear convolution via zero-padded `fft -> pointwise mul -> ifft`.
- [ ] **3.** Add a radix-4 butterfly pass for power-of-four lengths and benchmark against radix-2.
- [ ] **4.** Implement Bluestein's chirp-z transform to support arbitrary non-power-of-two input lengths.

### ALG-06 — Zstandard (Zstd) & Finite State Entropy (tANS)

- [ ] **1.** Replace the single-stream rANS encoder with 2-way or 4-way interleaved rANS states to expose instruction-level parallelism.
- [ ] **2.** Add a compact binary header serializer for the normalized frequency table and measure end-to-end compression ratio including overhead.
- [ ] **3.** Build a table-based tANS (FSE) decoder state table mapping `(state, nb_bits)` directly to `(symbol, next_state)` without division.
- [ ] **4.** Combine this rANS entropy coder with an LZ77 frontend matching Zstd's sequence-plus-entropy architecture.

### ALG-07 — LZ4 & Snappy Ultra-Fast Compressors

- [ ] **1.** Implement 8-byte wide copies in the non-overlapping fast path (`offset >= 8`) and benchmark decompression throughput in GB/s.
- [ ] **2.** Add the standard LZ4 frame header, block checksum (xxHash32), and end-mark to interoperate with the `lz4` CLI.
- [ ] **3.** Experiment with a 2-way associative hash table or lazy matching (checking `pos + 1`) to measure ratio vs. speed trade-offs.
- [ ] **4.** Write a fuzz harness feeding mutated byte slices to `lz4_decompress` to verify zero panics and bounded memory usage.

### ALG-08 — Deflate (zlib/gzip) & Brotli Compressor

- [ ] **1.** Enforce Deflate's 15-bit maximum code length limit using length-limiting (package-merge or heuristic tree clamping).
- [ ] **2.** Implement a bit-packed MSB/LSB writer and Huffman decoder lookup table (`2^max_bits` entries) to round-trip arbitrary byte streams.
- [ ] **3.** Add RFC 1951 run-length encoding for code-length tables (symbols 16, 17, 18) used in dynamic Huffman blocks.
- [ ] **4.** Wrap an uncompressed stored block with zlib header (`0x78 0x01`) + Adler-32 trailer and verify decompression with Python's `zlib.decompress`.

### ALG-09 — Burrows-Wheeler Transform (bzip2 Pipeline)

- [ ] **1.** Replace the O(n^2 log n) rotation comparator with a prefix-doubling suffix array builder for O(n log n) BWT on large blocks.
- [ ] **2.** Add zero-run-length encoding (RUNA/RUNB bijective base-2 encoding) as used in bzip2 after MTF.
- [ ] **3.** Connect `bwt_encode -> mtf_encode -> rANS/Huffman` and compare compression ratios against LZ4 on English prose.
- [ ] **4.** Verify `bwt_decode` rejects out-of-range `primary_idx` values cleanly with a `Result`.

### ALG-10 — AES-GCM & ChaCha20-Poly1305 AEAD

- [ ] **1.** Implement the RFC 8439 Poly1305 one-time MAC modulo `2^130 - 5` using 5 radix-`2^26` limbs or `u128` arithmetic.
- [ ] **2.** Combine ChaCha20 and Poly1305 into the full AEAD construction and verify the RFC 8439 Section 2.8.2 test vector.
- [ ] **3.** Add XChaCha20 (HChaCha20 subkey derivation) to support random 192-bit nonces safely.
- [ ] **4.** Verify ciphertext integrity by checking tag comparison in constant time and rejecting any single-bit flip in AAD or ciphertext.

### ALG-11 — RSA Cryptosystem & Miller-Rabin Primality

- [ ] **1.** Verify `is_prime_u64` against a Sieve of Eratosthenes over `[0, 1_000_000]` to confirm zero false positives or negatives.
- [ ] **2.** Extend `mod_pow` with a small fixed-size `U256` or `U512` bigint type so you can test 256-bit RSA key generation.
- [ ] **3.** Implement Pollard's rho factorization using `mod_mul` and GCD to factor arbitrary 64-bit semiprimes.
- [ ] **4.** Add CRT-accelerated RSA decryption (`m_p`, `m_q`, Garner's recombination) and measure the speedup.

### ALG-12 — Elliptic Curve Diffie-Hellman (X25519 / Ed25519)

- [ ] **1.** Verify the 1,000-iteration and 1,000,000-iteration iterated X25519 test vectors from RFC 7748 Section 5.2.
- [ ] **2.** Replace the naive Fermat inversion loop with the optimized 254-squaring, 11-multiplication addition chain for Curve25519.
- [ ] **3.** Add low-order point rejection by checking whether the computed shared secret is all zeros in constant time.
- [ ] **4.** Explore converting limbs to radix-`2^51` (`[u64; 5]`) using `u128` intermediates and benchmark scalar multiplication latency.

### ALG-13 — SHA-256, Keccak (SHA-3) & BLAKE3

- [ ] **1.** Implement the 1-million-`'a'` NIST test vector and verify streaming with 1-byte and 63-byte chunk sizes.
- [ ] **2.** Build RFC 2104 HMAC-SHA-256 on top of your `Sha256` struct and validate against RFC 4231 test vectors.
- [ ] **3.** Implement SHA-512 (64-bit words, 128-byte blocks, 80 rounds) and compare throughput on 64-bit CPUs.
- [ ] **4.** Add a Keccak-f[1600] permutation sponge to implement SHA3-256 and compare its padding rules (`0x06..0x80`) against SHA-256.

### ALG-14 — Reed-Solomon & LDPC Error-Correcting Codes

- [ ] **1.** Precompute 256-entry `exp`/`log` lookup tables for `GF(2^8)` to turn `gf_mul` and `gf_inv` into O(1) table lookups.
- [ ] **2.** Implement Berlekamp-Massey to find the error-locator polynomial `Λ(x)` from non-zero syndromes.
- [ ] **3.** Add Chien search and Forney's algorithm to locate and repair up to `nsym / 2` corrupted bytes anywhere in the codeword.
- [ ] **4.** Test encoding and error recovery against a real QR code version 1-L block (19 data + 7 ECC bytes).

### ALG-15 — Viterbi & Baum-Welch (Hidden Markov Models)

- [ ] **1.** Implement the log-space Backward algorithm (`beta`) and verify `log_sum_exp(alpha[t] + beta[t])` equals `forward_log_prob` at every time step `t`.
- [ ] **2.** Add the Baum-Welch (EM) training loop to re-estimate `start_log`, `trans_log`, and `emit_log` from unlabeled sequences.
- [ ] **3.** Extend the model to reject invalid observation indices or unnormalized transition rows with a typed error.
- [ ] **4.** Apply your Viterbi decoder to recover hidden states from a noisy synthetic binary Gilbert-Elliott channel.

### ALG-16 — Kalman Filter, EKF & Particle Filter

- [ ] **1.** Generalize to a 2D constant-velocity Kalman filter tracking `[position, velocity]` with a `2x2` covariance matrix.
- [ ] **2.** Implement the Joseph stabilized covariance update `P = (I - KH) P (I - KH)^T + K R K^T` to preserve symmetry and positive definiteness.
- [ ] **3.** Add an Extended Kalman Filter (EKF) update step for a nonlinear range/bearing sensor using analytical Jacobians.
- [ ] **4.** Implement a 1D bootstrap Particle Filter with systematic resampling and compare it against `Kalman1D` on non-Gaussian noise.

### ALG-17 — Simplex & Interior-Point Linear Programming

- [ ] **1.** Implement Phase I Simplex with artificial variables so arbitrary `b[i] < 0` and equality (`=`) constraints are handled cleanly.
- [ ] **2.** Verify strong duality by reading the dual shadow prices from the slack columns of the optimal objective row and checking `b^T y == c^T x`.
- [ ] **3.** Test your solver on Klee-Minty cubes and Beale's classic cycling example to confirm Bland's rule always terminates.
- [ ] **4.** Build a minimal Branch-and-Bound wrapper to solve small 0-1 knapsack Mixed-Integer Linear Programs.

### ALG-18 — Backpropagation, SGD & AdamW Optimizer

- [ ] **1.** Add `exp`, `ln`, and `div` ops to `Tape` and validate every gradient against central finite differences.
- [ ] **2.** Add a cosine annealing learning-rate schedule with linear warmup and test convergence on a small XOR MLP.
- [ ] **3.** Compare L2-regularized Adam vs. decoupled AdamW on an ill-conditioned quadratic with high weight decay.
- [ ] **4.** Zero or reuse a tape between training steps and measure allocation overhead for 10,000 steps.

### ALG-19 — FlashAttention (IO-Aware Exact Attention)

- [ ] **1.** Implement FlashAttention-2's loop-order change (outer `Q`, inner `K`/`V` with deferred output scaling) and verify equivalence.
- [ ] **2.** Track peak auxiliary memory allocation across increasing `seq_len` (64 to 4096) to verify O(N) vs O(N^2) scaling.
- [ ] **3.** Extend the function to accept a batch/multi-head shape `[B, H, N, D]` and an optional additive attention bias mask.
- [ ] **4.** Implement the FlashAttention backward pass by storing only the log-sum-exp vector `L = m + ln(l)` and recomputing tiles on the fly.

### ALG-20 — K-Means++, DBSCAN & KD-Tree Clustering

- [ ] **1.** Implement a KD-Tree supporting radius queries `range_query(point, eps)` and use it to accelerate DBSCAN clustering.
- [ ] **2.** Re-seed any empty cluster during Lloyd iterations to the point currently farthest from its assigned centroid.
- [ ] **3.** Add Silhouette score evaluation to automatically choose the best `k` across a range of candidates.
- [ ] **4.** Use `kmeans` to quantize an RGB image (vec of `[r, g, b]` pixels) into a 16-color palette and inspect the reconstruction error.

### ALG-21 — Gradient Boosted Decision Trees (XGBoost / LightGBM)

- [ ] **1.** Replace equal-width binning in `build_histogram` with weighted quantile sketching using sample Hessians as weights.
- [ ] **2.** Build a recursive `TreeNode` builder up to `max_depth` and fit a small ensemble of regression trees with a shrinkage learning rate `eta`.
- [ ] **3.** Add missing-value default-direction learning by testing NaN gradients in both the left and right child during the split scan.
- [ ] **4.** Evaluate the ensemble on a binary classification dataset using logistic loss gradients (`p - y`) and Hessians (`p * (1 - p)`).

### ALG-22 — Monte Carlo Tree Search (MCTS & UCB1)

- [ ] **1.** Implement a `Connect4` state implementing `GameState` and benchmark win rate at 500 vs 2,000 iterations.
- [ ] **2.** Add RAVE / AMAF (All-Moves-As-First) statistics to accelerate convergence in games with high branching factors.
- [ ] **3.** Replace uniform random playouts with a heuristic rollout policy that immediately takes winning moves and blocks threats.
- [ ] **4.** Add virtual loss support so multiple worker threads can traverse the arena concurrently.

### ALG-23 — Paxos & Multi-Paxos Distributed Consensus

- [ ] **1.** Write a deterministic network simulator that drops, duplicates, and reorders messages across 5 acceptors and 3 dueling proposers, asserting agreement.
- [ ] **2.** Extend single-decree Paxos to Multi-Paxos by indexing acceptor/proposer state per log slot and skipping Phase 1 for a stable leader.
- [ ] **3.** Add explicit `Nack { highest_ballot }` messages so preempted proposers immediately retry with a higher round number.
- [ ] **4.** Implement log compaction and snapshot transfer for lagging replicas.

### ALG-24 — Consistent Hashing, Jump Hash & Maglev

- [ ] **1.** Implement Google's Maglev consistent hashing lookup table using two independent hashes to generate preference permutations.
- [ ] **2.** Add weighted virtual nodes so hosts with higher capacity receive proportionally more ring positions.
- [ ] **3.** Measure key-distribution standard deviation across 10,000 keys for 1, 16, 64, and 256 virtual nodes per server.
- [ ] **4.** Implement replica selection returning `k` distinct physical nodes walking clockwise around the ring.

### ALG-25 — MapReduce & Multi-Way External Merge Sort

- [ ] **1.** Replace the binary min-heap with a tournament loser tree and compare comparison counts for large `K`.
- [ ] **2.** Back each run with a `BufReader<File>` writing temporary run files to disk to sort datasets larger than RAM.
- [ ] **3.** Add a hash-based partitioner that routes mapped `(K, V)` pairs into `R` independent reducer buckets.
- [ ] **4.** Add a combiner pass inside each map run before spilling sorted segments.

### ALG-26 — Myers Diff & Patience Diff Engine

- [ ] **1.** Upgrade backtracking to Hirschberg's linear-space divide-and-conquer Myers variant so large files use O(N + M) memory.
- [ ] **2.** Format the emitted edit script as standard unified diff hunks (`@@ -l,s +l,s @@`) with configurable context lines.
- [ ] **3.** Implement Patience Diff anchoring on unique lines before running Myers on the gaps.
- [ ] **4.** Add a post-pass that compacts/shifts diff hunks onto blank-line boundaries like `git diff --indent-heuristic`.

### ALG-27 — Aho-Corasick & Boyer-Moore-Horspool

- [ ] **1.** Replace `outputs: Vec<usize>` copying with a linked dictionary-suffix (output link) pointer to keep automaton construction linear in total pattern length.
- [ ] **2.** Precompute a full DFA transition table (`goto[state][byte]`) to eliminate the `while next.is_none()` loop during scanning.
- [ ] **3.** Add a Boyer-Moore-Horspool single-pattern scanner using a 256-byte bad-character shift table and benchmark it against Aho-Corasick for 1 pattern.
- [ ] **4.** Support leftmost-longest and leftmost-first non-overlapping match semantics.

### ALG-28 — Smith-Waterman & FM-Index Sequence Aligner

- [ ] **1.** Upgrade linear gap scoring to affine gap penalties (Gotoh's three-matrix recurrence with separate gap-open and gap-extend penalties).
- [ ] **2.** Add a BLOSUM62 substitution matrix lookup for protein sequence alignment.
- [ ] **3.** Implement a BWT + FM-Index exact substring locator using `C` counts and checkpointed `Occ` rank tables.
- [ ] **4.** Return the top-K non-overlapping local alignments by masking previously aligned spans.

### ALG-29 — Baseline JPEG Encoder & Decoder (2D DCT)

- [ ] **1.** Exploit separability by factoring the 2D DCT into eight 1D row DCTs followed by eight 1D column DCTs (reducing operations from O(N^4) to O(N^3)).
- [ ] **2.** Implement JPEG luminance/chrominance quantization tables and measure PSNR vs zeroed AC coefficient ratio.
- [ ] **3.** Add run-length encoding for zero AC coefficients and differential coding for DC terms after zigzag scanning.
- [ ] **4.** Emit a minimal valid JFIF/JPEG byte stream with `SOI`, `DQT`, `SOF0`, `DHT`, `SOS`, and `EOI` markers.

### ALG-30 — Bresenham, Xiaolin Wu & Scanline Rasterizer

- [ ] **1.** Implement Xiaolin Wu's anti-aliased line algorithm returning `(x, y, coverage)` tuples for smooth edges.
- [ ] **2.** Add a scanline barycentric triangle rasterizer with perspective-correct attribute interpolation and a Z-buffer.
- [ ] **3.** Write a PPM (`P6`) image exporter to visually inspect rasterized lines, circles, and triangles.
- [ ] **4.** Implement Cohen-Sutherland or Liang-Barsky viewport clipping before rasterization.

### ALG-31 — Marching Cubes & Dual Contouring

- [ ] **1.** Chain the unordered `Segment2` outputs into closed polyline loops by matching shared edge endpoints.
- [ ] **2.** Upgrade saddle disambiguation from center-average to the exact asymptotic decider (hyperbolic bilinear test).
- [ ] **3.** Extend the 2D 16-case table to full 3D 256-case Marching Cubes extracting triangle meshes from 3D SDFs.
- [ ] **4.** Implement Dual Contouring using Hermite edge normals and a 3×3 QEF solver to preserve sharp corners.

### ALG-32 — Bowyer-Watson Delaunay Triangulation

- [ ] **1.** Implement the full incremental Bowyer-Watson Delaunay triangulation loop with super-triangle creation, cavity boundary extraction, and cleanup.
- [ ] **2.** Extract the dual Voronoi diagram by connecting circumcenters of adjacent Delaunay triangles.
- [ ] **3.** Add overflow checks or BigInt fallback so `incircle` remains exact for arbitrary full-range `i64` coordinates.
- [ ] **4.** Extend the triangulator to support fixed constraint segments (Constrained Delaunay Triangulation).

### ALG-33 — Strassen Matrix Multiply & Karatsuba BigInt

- [ ] **1.** Reuse a single scratch buffer across recursive Karatsuba calls to reduce heap allocation overhead.
- [ ] **2.** Implement Strassen's 7-product recursive matrix multiplication with padding and a cache-blocked base threshold.
- [ ] **3.** Add division with remainder (Knuth Algorithm D) on top of the base-`10^9` limb representation.
- [ ] **4.** Benchmark Karatsuba vs schoolbook multiplication to find the exact crossover limb count on your CPU.

### ALG-34 — LU, QR & Singular Value Decomposition (SVD)

- [ ] **1.** Implement matrix inversion by solving `A x_j = e_j` for each standard basis vector using a single `LuFactor`.
- [ ] **2.** Add Householder QR factorization for solving overdetermined linear least-squares problems.
- [ ] **3.** Estimate the matrix condition number using iterative 1-norm estimation.
- [ ] **4.** Add iterative refinement (`r = b - Ax`, solve `Ae = r`, `x += e`) to recover digits lost on ill-conditioned systems.

### ALG-35 — Adaptive Runge-Kutta (RK45 / Dormand-Prince)

- [ ] **1.** Replace step-doubling with the 7-stage Dormand-Prince RK45 Butcher tableau using FSAL (First Same As Last) to reduce function evaluations per step.
- [ ] **2.** Simulate the Lorenz attractor and double pendulum, logging adaptive step counts vs fixed-step RK4 at equal accuracy.
- [ ] **3.** Add dense output (cubic Hermite interpolation) to sample trajectories at uniform output times.
- [ ] **4.** Implement a symplectic Velocity Verlet integrator and compare long-term Hamiltonian energy drift on Kepler orbits.

### ALG-36 — Hungarian Algorithm & Edmonds' Blossom

- [ ] **1.** Support `rows > cols` transparently by transposing the cost matrix before solving and inverting the assignment map afterward.
- [ ] **2.** Convert maximization problems into minimization by negating the cost matrix and verify against brute force.
- [ ] **3.** Implement Edmonds' Blossom algorithm for maximum-cardinality matching in general non-bipartite graphs.
- [ ] **4.** Randomly fuzz `hungarian` against an exhaustive permutation solver on thousands of small matrices.

### ALG-37 — Knuth's Algorithm X & Dancing Links (DLX)

- [ ] **1.** Add secondary (at-most-once) columns so N-Queens diagonal constraints integrate directly into the DLX matrix.
- [ ] **2.** Build a full 9×9 Sudoku solver (324 constraints, 729 candidate rows) and benchmark on 17-clue puzzles.
- [ ] **3.** Extend `solve_one` to `solve_all(limit)` to count unique solutions or verify puzzle uniqueness.
- [ ] **4.** Add Knuth's color-item extension (Algorithm C) for generalized exact cover.

### ALG-38 — Earley & CYK General Context-Free Parsers

- [ ] **1.** Store backpointers `(split, left_nt, right_nt)` in each table cell to reconstruct one or all syntax parse trees.
- [ ] **2.** Implement an automatic CFG-to-CNF converter handling epsilon removal, unit-rule elimination, and binarization.
- [ ] **3.** Implement Earley's chart parser supporting arbitrary unnormalized, left-recursive, and nullable grammars.
- [ ] **4.** Measure parsing time across ambiguous grammars (`E -> E + E`) to observe cubic scaling.

### ALG-39 — Hindley-Milner Type Inference (Algorithm W)

- [ ] **1.** Add AST expressions (`Var`, `Lam`, `App`, `Let`, `Int`, `Bool`) and implement full Algorithm W type inference.
- [ ] **2.** Implement let-generalization (`Scheme { vars, ty }`) and fresh instantiation so `let id = \x. x in (id 1, id true)` type-checks cleanly.
- [ ] **3.** Add tuple and list constructors (`Tuple(Vec<Type>)`, `List(Box<Type>)`) to `Type` and `unify`.
- [ ] **4.** Improve `UnifyError` diagnostics by reporting original expected/actual contexts alongside the failing sub-unification.

### ALG-40 — Robin Hood Hashing & SwissTable (hashbrown)

- [ ] **1.** Add SwissTable-style 16-byte control-byte groups with `H1`/`H2` hash splitting (7-bit tag matching) alongside Robin Hood probing.
- [ ] **2.** Accept a generic `BuildHasher` parameter so callers can swap in FxHash or SipHash.
- [ ] **3.** Track and assert maximum and average probe sequence length across 100,000 random inserts and deletes at 85% load.
- [ ] **4.** Implement the `Entry` API (`or_insert`, `or_insert_with`, `and_modify`) avoiding double lookups.

### ALG-41 — HyperLogLog & Flajolet-Martin Cardinality Sketches

- [ ] **1.** Add the Flajolet-Martin PCSA estimator as a comparison baseline and plot relative error curves.
- [ ] **2.** Support sparse representation below a threshold and promote to dense registers on growth.
- [ ] **3.** Add configurable hashing (seedable) and empirical bias correction for medium ranges.
- [ ] **4.** Benchmark memory versus standard-error tradeoffs for p in 4..16 on 1M synthetic keys.


### ALG-42 — Count-Min Sketch & Misra-Gries Heavy Hitters

- [ ] **1.** Extend Count-Min to range queries with a dyadic interval decomposition.
- [ ] **2.** Implement a mergeable Misra-Gries by adding counters and subtracting the overlapping mass.
- [ ] **3.** Add weighted updates and test heavy hitters on Zipfian streams.
- [ ] **4.** Compare error bounds experimentally against exact HashMap counts.


### ALG-43 — Cuckoo Hashing & Hopscotch Hashing

- [ ] **1.** Compare average probe lengths of cuckoo and hopscotch maps at 50-90% load.
- [ ] **2.** Add deletion support with tombstones or backward-shift cleanup to hopscotch.
- [ ] **3.** Use a universal-family hash and test adversarial key patterns.
- [ ] **4.** Implement an iterator yielding all live key/value pairs deterministically.


### ALG-44 — Wavelet Tree & Range Quantile Index

- [ ] **1.** Add range frequency (rank of a value in [l,r)) and range predecessor/successor queries.
- [ ] **2.** Extend to a compressed wavelet tree over a coordinate-compressed alphabet.
- [ ] **3.** Measure memory and query latency against a segment tree of sorted arrays.
- [ ] **4.** Support updates via a dynamic wavelet matrix or Fenwick-of-wavelets.


### ALG-45 — MinHash & SimHash Near-Duplicate Detection

- [ ] **1.** Add MinHash LSH banding and measure recall/precision tradeoffs.
- [ ] **2.** Support weighted features in MinHash and streaming signature updates.
- [ ] **3.** Implement a denser SimHash index using multi-index hashing.
- [ ] **4.** Evaluate on a synthetic corpus with known near-duplicate pairs.


### ALG-46 — t-digest & Reservoir Sampling Quantile Sketches

- [ ] **1.** Add KLL or Greenwald-Khanna sketches and compare quantile error.
- [ ] **2.** Track min/max and implement a streaming CDF query.
- [ ] **3.** Benchmark t-digest quantiles on skewed and multimodal distributions.
- [ ] **4.** Extend reservoir sampling to weighted items and sliding windows.


### ALG-47 — Dinic & Push-Relabel Max Flow

- [ ] **1.** Add capacity scaling Dinic to improve performance on large capacities.
- [ ] **2.** Implement gap and global relabeling heuristics for push-relabel.
- [ ] **3.** Extend to lower bounds on edges and circulation feasibility.
- [ ] **4.** Compare both solvers on random sparse networks and verify min-cut capacity equals flow.


### ALG-48 — Min-Cost Max-Flow (Successive Shortest Paths)

- [ ] **1.** Replace SPFA with Johnson potentials and Dijkstra after an initial Bellman-Ford pass.
- [ ] **2.** Implement min-cost circulation with negative cycles detection.
- [ ] **3.** Add multi-source/multi-sink transportation problem helpers.
- [ ] **4.** Compare runtime on assignment and flow shop instances.


### ALG-49 — Link-Cut Tree & Heavy-Light Decomposition

- [ ] **1.** Add subtree updates and queries using Euler-tour ordering plus HLD.
- [ ] **2.** Support link-cut path maximum with lazy path assignment.
- [ ] **3.** Compare LCT and HLD on dynamic connectivity workloads.
- [ ] **4.** Implement edge-node expansion for edge-weight path queries.


### ALG-50 — Dominator Tree & Lengauer-Tarjan

- [ ] **1.** Implement full Lengauer-Tarjan with union-find eval/link and compare performance.
- [ ] **2.** Extend to post-dominators using the reversed graph.
- [ ] **3.** Integrate with a simple SSA construction pass on reducible graphs.
- [ ] **4.** Visualize dominator trees for irreducible CFG examples.


### ALG-51 — Gale-Shapley Stable Matching & Deferred Acceptance

- [ ] **1.** Implement hospital-residents matching with capacities.
- [ ] **2.** Add instability counting to guide tie-breaking or preference perturbation.
- [ ] **3.** Extend to stable roommates or incomplete preference lists.
- [ ] **4.** Test strategy-proofness properties on random preference profiles.


### ALG-52 — Simulated Annealing & Genetic Algorithm Metaheuristics

- [ ] **1.** Add adaptive restarting or reheating to simulated annealing.
- [ ] **2.** Implement permutation crossover (OX/PMX) and test on TSP instances.
- [ ] **3.** Add multi-objective Pareto ranking and NSGA-II style selection.
- [ ] **4.** Evaluate convergence on benchmark landscapes and tune hyperparameters.


### ALG-53 — Suffix Automaton & Eertree Palindromic Tree

- [ ] **1.** Add lexicographically k-th distinct substring extraction.
- [ ] **2.** Support online longest common substring between two streams.
- [ ] **3.** Count palindromic occurrences and find minimum palindromic factorization.
- [ ] **4.** Benchmark memory against suffix arrays for large texts.


### ALG-54 — Rope, Piece Table & Gap Buffer Text Editors

- [ ] **1.** Re-balance the rope by height or weight and implement rope indexing by char.
- [ ] **2.** Add piece-table undo/redo by recording piece-list snapshots or deltas.
- [ ] **3.** Make gap buffer operations Unicode-scalar aware and benchmark growth strategies.
- [ ] **4.** Implement a shared text editor fuzz harness comparing all three buffers to String.


### ALG-55 — Graph-Coloring Register Allocator

- [ ] **1.** Add move coalescing and biased coloring for register pairs.
- [ ] **2.** Implement iterative spilling with spill code insertion or a second coloring pass.
- [ ] **3.** Try different spill heuristics (degree, spill cost per use).
- [ ] **4.** Test coloring on random interval graphs and compare register counts.


### ALG-56 — Arithmetic Coder & rANS Entropy Coding

- [ ] **1.** Implement adaptive frequency models for arithmetic and rANS coding.
- [ ] **2.** Add order-1 context models and measure compression ratio on text.
- [ ] **3.** Compare 16-bit versus 32-bit rANS state and interleaved rANS for SIMD decoding.
- [ ] **4.** Integrate a simple LZ77 front-end before entropy coding.


### ALG-57 — Merkle DAG & Content-Addressed Storage

- [ ] **1.** Add binary Merkle inclusion proofs for individual chunks.
- [ ] **2.** Implement a streaming chunker and measure deduplication ratios on real datasets.
- [ ] **3.** Add garbage collection via reachability from roots.
- [ ] **4.** Support BLAKE3-style keyed or domain-separated hashing variants.


### ALG-58 — Raft Leader Election & Log Replication

- [ ] **1.** Add persistent term/vote/log state and snapshot installation.
- [ ] **2.** Simulate network delays and reordering with an event queue.
- [ ] **3.** Add client request forwarding and linearizable read-index checks.
- [ ] **4.** Fuzz partition/heal schedules under a deterministic simulator.


### ALG-59 — Black-Scholes-Merton Pricing & Greeks

- [ ] **1.** Add numerical Greeks via central differences and compare to analytic values.
- [ ] **2.** Implement implied-volatility solvers and Bachelier normal model comparisons.
- [ ] **3.** Add Monte Carlo pricing with antithetic variates and confidence intervals.
- [ ] **4.** Test behavior in deep ITM/OTM wings and near expiry.


### ALG-60 — Binomial & Trinomial American Option Pricing

- [ ] **1.** Implement the Longstaff-Schwartz least-squares Monte Carlo method.
- [ ] **2.** Add discrete dividend handling and compare tree vs PDE prices.
- [ ] **3.** Calibrate a tree to market prices and compute finite-difference Greeks.
- [ ] **4.** Vectorize or parallelize tree levels for performance.


### ALG-61 — Yield Curve Bootstrapping & Nelson-Siegel-Svensson

- [ ] **1.** Add cubic spline or monotone convex interpolation and compare forward-rate stability.
- [ ] **2.** Implement Jacobian-based Gauss-Newton NSS fitting with analytic derivatives.
- [ ] **3.** Bootstrap FRAs, OIS and basis swaps in a multi-curve framework.
- [ ] **4.** Stress-test curves under parallel and steepener shocks.


### ALG-62 — Markowitz Mean-Variance Optimization & Risk Parity

- [ ] **1.** Add transaction-cost-aware rebalancing and turnover constraints.
- [ ] **2.** Implement lasso/shrinkage covariance estimators (Ledoit-Wolf).
- [ ] **3.** Add quadratic-programming equality/inequality constraints and test efficient frontiers.
- [ ] **4.** Compare out-of-sample Sharpe ratios on rolling market data.


### ALG-63 — Value-at-Risk, Expected Shortfall & GARCH Volatility

- [ ] **1.** Add Student-t and Cornish-Fisher parametric VaR/ES.
- [ ] **2.** Implement GARCH with Gaussian quasi-MLE gradients or Nelder-Mead refinement.
- [ ] **3.** Backtest VaR with Kupiec and Christoffersen tests.
- [ ] **4.** Extend to GJR-GARCH and EGARCH asymmetry.


### ALG-64 — Almgren-Chriss Optimal Execution

- [ ] **1.** Add temporary impact nonlinearity and a simple dynamic-programming solver.
- [ ] **2.** Implement multi-asset cross-impact optimization.
- [ ] **3.** Calibrate impact parameters from synthetic order-book fills.
- [ ] **4.** Compare against VWAP/POV schedules and compute implementation shortfall.


### ALG-65 — Barnes-Hut N-Body & Velocity Verlet

- [ ] **1.** Implement a flat Morton-code octree for cache-friendly traversal.
- [ ] **2.** Add softening schedules and periodic boundary support.
- [ ] **3.** Validate energy drift over long symplectic integrations and compare theta accuracy.
- [ ] **4.** Parallelize force computation with rayon and benchmark scaling.


### ALG-66 — Lennard-Jones Molecular Dynamics & Thermostats

- [ ] **1.** Add cell lists or neighbor lists for O(N) force evaluation.
- [ ] **2.** Implement Nosé-Hoover chains or stochastic Langevin thermostats.
- [ ] **3.** Add cutoff/shift and long-range corrections to potential energy.
- [ ] **4.** Measure radial distribution functions and diffusion coefficients.


### ALG-67 — Ising Model Metropolis & Wolff Cluster Monte Carlo

- [ ] **1.** Implement Swendsen-Wang clusters and compare autocorrelation times.
- [ ] **2.** Add heat capacity and susceptibility measurements from fluctuations.
- [ ] **3.** Simulate three dimensions and estimate critical exponents.
- [ ] **4.** Add parallel tempering/replica exchange for near-critical temperatures.


### ALG-68 — Lattice Boltzmann D2Q9 Fluid Solver

- [ ] **1.** Add bounce-back walls and a lid-driven cavity boundary condition.
- [ ] **2.** Implement a body-force term for Poiseuille/channel flow.
- [ ] **3.** Add Smagorinsky subgrid turbulence model or multi-relaxation-time collision.
- [ ] **4.** Compare decay rates of Fourier modes against analytic Navier-Stokes solutions.


### ALG-69 — Split-Step Fourier Schrödinger & Spectral Solvers

- [ ] **1.** Implement 2D split-step propagation and absorbing boundary layers.
- [ ] **2.** Add imaginary-time propagation for ground-state eigenstates.
- [ ] **3.** Compare split-step against Crank-Nicolson for accuracy and cost.
- [ ] **4.** Compute momentum/position uncertainties and test Heisenberg limits.


### ALG-70 — Quantum Statevector Circuit Simulator

- [ ] **1.** Add parameterized gates, QFT and Grover search circuits.
- [ ] **2.** Implement density matrices and noisy channels.
- [ ] **3.** Add statevector stabilizer or tensor-network simulation comparisons.
- [ ] **4.** Optimize gate fusion and benchmark against larger qubit counts.


### ALG-71 — Conjugate Gradient & GMRES Krylov Solvers

- [ ] **1.** Add incomplete Cholesky or ILU preconditioners.
- [ ] **2.** Implement BiCGSTAB and compare against GMRES on nonsymmetric systems.
- [ ] **3.** Use matrix-free operator traits and block Krylov methods.
- [ ] **4.** Test convergence on 2D/3D Poisson and convection-diffusion discretizations.


### ALG-72 — QR Algorithm & Jacobi Eigensolver

- [ ] **1.** Implement full Hessenberg reduction and implicit double-shift QR for general real matrices.
- [ ] **2.** Add SVD via one-sided Jacobi and compare with bidiagonal QR.
- [ ] **3.** Use Householder reflections for a more stable QR factorization.
- [ ] **4.** Test convergence and orthogonality on ill-conditioned matrices.


### ALG-73 — Number-Theoretic Transform & Polynomial Arithmetic

- [ ] **1.** Implement multipoint evaluation and interpolation with a product tree.
- [ ] **2.** Add FPS log/exp and formal power series composition.
- [ ] **3.** Support arbitrary NTT-friendly moduli and CRT convolution for large coefficients.
- [ ] **4.** Benchmark against schoolbook multiplication and FFT-based convolution.


### ALG-74 — Pollard's Rho & Pollard's p-1 Factorization

- [ ] **1.** Add Pollard rho with Montgomery multiplication for larger integers.
- [ ] **2.** Implement ECM (elliptic curve method) for harder composites.
- [ ] **3.** Add a quadratic sieve prototype and benchmark against rho.
- [ ] **4.** Test on Carmichael numbers and semiprimes near 2^63.


### ALG-75 — Convex Hull, Rotating Calipers & Polygon Clipping

- [ ] **1.** Add polygon offsetting/minkowski sums and triangulation.
- [ ] **2.** Implement half-plane intersection for linear programming in 2D.
- [ ] **3.** Add robust predicates/shewchuk adaptive orientation tests.
- [ ] **4.** Test clipping and hulls on degenerate collinear and duplicate inputs.


### ALG-76 — Aberth-Ehrlich Polynomial Root Finder

- [ ] **1.** Implement Durand-Kerner as a fallback and compare convergence basins.
- [ ] **2.** Add defensive handling for multiple roots via gcd(p,p') deflation.
- [ ] **3.** Use compensated Horner evaluation for ill-conditioned polynomials.
- [ ] **4.** Benchmark conditioning on Wilkinson and Chebyshev polynomials.


### ALG-77 — BPE, Unigram & WordPiece Tokenizers

- [ ] **1.** Add byte-level BPE with a 256-byte base vocabulary.
- [ ] **2.** Train Unigram vocabulary pruning via EM and likelihood loss.
- [ ] **3.** Implement pair-frequency caching for fast BPE training on large corpora.
- [ ] **4.** Compare tokenization fertility and compression across languages.


### ALG-78 — Word2Vec Skip-Gram & Negative Sampling

- [ ] **1.** Implement frequent-word subsampling and Hogwild-style parallel updates.
- [ ] **2.** Compare CBOW versus skip-gram and tune window/dimension.
- [ ] **3.** Add negative sampling alias table for O(1) sampling.
- [ ] **4.** Evaluate analogies and nearest-neighbor quality on a small corpus.


### ALG-79 — Gaussian Process Regression & Kernel Ridge

- [ ] **1.** Add hyperparameter optimization by marginal likelihood gradients.
- [ ] **2.** Implement sparse inducing-point GP approximations.
- [ ] **3.** Add ARD kernels and automatic relevance determination.
- [ ] **4.** Compare GP and KRR inference time and uncertainty calibration.


### ALG-80 — Apriori & FP-Growth Frequent Itemsets

- [ ] **1.** Add Eclat/vertical bitset mining and compare on dense datasets.
- [ ] **2.** Implement closed/maximal itemset mining with CHARM or LCM.
- [ ] **3.** Add support for weighted/cost-based association rules.
- [ ] **4.** Benchmark on synthetic retail and market-basket datasets.


### ALG-81 — R-Tree & Hilbert Curve Spatial Indexing

- [ ] **1.** Add quadratic/linear R-tree splitting and deletion with condensing.
- [ ] **2.** Add bulk loading by Hilbert sort or STR packing.
- [ ] **3.** Implement k-NN queries with a priority queue.
- [ ] **4.** Benchmark query throughput versus brute force on clustered points.


### ALG-82 — Spectral Clustering & Laplacian Eigenmaps

- [ ] **1.** Add self-tuning local scaling affinity (Zelnik-Manor & Perona).
- [ ] **2.** Implement diffusion maps and heat-kernel scaling.
- [ ] **3.** Add Nyström out-of-sample extension for new points.
- [ ] **4.** Evaluate clustering quality with NMI/ARI on synthetic and image data.


### ALG-83 — scrypt Memory-Hard KDF & PBKDF2-HMAC

- [ ] **1.** Implement Argon2id and compare memory-hardness parameters.
- [ ] **2.** Add constant-time comparison and zeroizing key buffers.
- [ ] **3.** Parallelize scrypt lanes p using threads.
- [ ] **4.** Benchmark memory/time cost across N, r, p parameters.


### ALG-84 — Pedersen Commitments & Schnorr Proofs

- [ ] **1.** Replace toy parameters with a 256-bit prime-order subgroup and hash-to-scalar.
- [ ] **2.** Implement batch verification and zero-knowledge range proofs.
- [ ] **3.** Add transcript-separated Fiat-Shamir and domain separation.
- [ ] **4.** Test against RFC 8032 EdDSA-related Schnorr variants.


### ALG-85 — Fountain Codes (LT) & Erasure Coding

- [ ] **1.** Add belief-propagation LDPC/raptor precode before LT encoding.
- [ ] **2.** Measure decoding failure probability versus overhead for many seeds.
- [ ] **3.** Implement Gaussian elimination fallback for small k.
- [ ] **4.** Optimize memory layout for SIMD XOR of blocks.


### ALG-86 — CUBIC Congestion Control & CoDel AQM

- [ ] **1.** Implement pacing and HyStart++ slow start.
- [ ] **2.** Add FQ-CoDel with flow hashing and per-flow queues.
- [ ] **3.** Simulate a TCP/BBR and CoDel network with a deterministic link model.
- [ ] **4.** Visualize cwnd, RTT and drop traces over time.


### ALG-87 — Kademlia DHT Routing & RPC

- [ ] **1.** Add bucket splitting and periodic bucket refresh RPCs.
- [ ] **2.** Simulate message delays, churn and node failures.
- [ ] **3.** Implement RPC ID matching and iterative vs recursive lookup modes.
- [ ] **4.** Measure lookup hops and replication stability under churn.


### ALG-88 — Sparse Merkle Tree & Membership Proofs

- [ ] **1.** Add batch updates and persistent root versions.
- [ ] **2.** Replace the toy digest with SHA-256/BLAKE3 and domain separation per level.
- [ ] **3.** Implement compressed SMT proofs for non-inclusion.
- [ ] **4.** Benchmark proof size and verification against binary Merkle trees.


### ALG-89 — BVH with Surface Area Heuristic & Ray Traversal

- [ ] **1.** Add triangle strips/meshes and BVH refitting for animation.
- [ ] **2.** Implement QBVH/SIMD traversal and stackless traversal.
- [ ] **3.** Add Embree-style spatial splits and SAH cost visualization.
- [ ] **4.** Benchmark traversal against brute force on clustered and uniform scenes.


### ALG-90 — Perlin/Simplex Noise & Poisson-Disk Sampling

- [ ] **1.** Add 3D Perlin/simplex noise and curl noise for fluid-like fields.
- [ ] **2.** Implement tileable noise by wrapping permutation indices.
- [ ] **3.** Add variable-radius Poisson sampling and blue-noise texture generation.
- [ ] **4.** Visualize noise spectra and compare with white/blue noise.


### ALG-91 — YIN Pitch Detection & Phase Vocoder

- [ ] **1.** Add real-time streaming block processing and latency management.
- [ ] **2.** Implement pitch shifting by combining time stretch with resampling.
- [ ] **3.** Add harmonic-percussive separation before stretching.
- [ ] **4.** Benchmark pitch accuracy on noisy and polyphonic test signals.


### ALG-92 — ICP & RANSAC Point-Cloud Registration

- [ ] **1.** Extend to 3D Kabsch with SVD and point-to-plane ICP.
- [ ] **2.** Add KD-tree nearest neighbor acceleration and robust kernels.
- [ ] **3.** Implement RANSAC plane/cylinder fitting and PROSAC sampling.
- [ ] **4.** Test convergence on partial overlaps and noisy LiDAR-style clouds.


### ALG-93 — De Bruijn Graph Genome Assembler

- [ ] **1.** Add tip trimming and bubble popping based on coverage thresholds.
- [ ] **2.** Implement a succinct de Bruijn graph with BOSS representation.
- [ ] **3.** Add paired-end scaffolding and gap filling.
- [ ] **4.** Evaluate N50 and misassembly rates on simulated sequencing reads.


### ALG-94 — Neighbor-Joining & UPGMA Phylogenetics

- [ ] **1.** Add Fitch/parsimony and maximum-likelihood phylogenetic methods.
- [ ] **2.** Implement bootstrap resampling and consensus tree construction.
- [ ] **3.** Add rooted/unrooted tree viewers and distance-matrix validation.
- [ ] **4.** Compare NJ and UPGMA on non-ultrametric and additive benchmark trees.


### ALG-95 — Treap, Splay Tree & Persistent Segment Tree

- [ ] **1.** Add treap split by rank and persistent treap versions.
- [ ] **2.** Implement splay range reversal with lazy propagation.
- [ ] **3.** Compare persistent segment tree with persistent Fenwick trees.
- [ ] **4.** Run amortized splay rotation statistics on sequential and random access patterns.


### ALG-96 — CDCL SAT Solver with Watched Literals

- [ ] **1.** Add VSIDS activity scores and phase saving.
- [ ] **2.** Implement clause deletion/LBD metrics and Luby restarts.
- [ ] **3.** Add preprocessing (pure literal, failed literal probing).
- [ ] **4.** Benchmark on pigeonhole, graph-coloring and random 3-SAT formulas.


### ALG-97 — Buddy & Slab Memory Allocators

- [ ] **1.** Add a thread-safe per-CPU slab cache with magazines.
- [ ] **2.** Implement boundary-tag malloc or segregated free lists for comparison.
- [ ] **3.** Add fragmentation benchmarks and allocation trace replay.
- [ ] **4.** Add guard pages/red zones and leak diagnostics in a test harness.


### ALG-98 — LRU-K, CLOCK & ARC Cache Replacement

- [ ] **1.** Implement 2Q, S3-FIFO, and LIRS caches for comparison.
- [ ] **2.** Replay real block traces and compute hit ratios against Belady OPT.
- [ ] **3.** Add per-workload adaptive policies and concurrency-safe caches.
- [ ] **4.** Study scan resistance and loop workloads in synthetic traces.


### ALG-99 — LQR & Model Predictive Control

- [ ] **1.** Add linear-quadratic tracking with reference trajectories.
- [ ] **2.** Implement sparse/condensed MPC and active-set or interior-point QP solvers.
- [ ] **3.** Add Kalman state estimation for output-feedback LQG control.
- [ ] **4.** Test robustness under plant-model mismatch and input delays.


### ALG-100 — Job-Shop Scheduling with Branch-and-Bound

- [ ] **1.** Add shifting bottleneck or tabu search local search for larger instances.
- [ ] **2.** Implement an LP/CP-SAT model formulation for comparison.
- [ ] **3.** Add job-shop benchmarks (FT06, LA instances) and gap tracking.
- [ ] **4.** Introduce release dates, machine availability windows, or setup times.

### ALG-101 — Tarjan SCC, Bridges & Articulation Points

- [ ] **1.** Return the condensation DAG and topological ordering of its SCCs.
- [ ] **2.** Add tests for self-loops, parallel edges, disconnected graphs, and single-vertex graphs.
- [ ] **3.** Rewrite both DFS routines iteratively and verify identical output on deep chains.
- [ ] **4.** Extend bridge detection to report biconnected components' edge sets.


### ALG-102 — Disjoint-Set Union, Kruskal & Prim MSTs

- [ ] **1.** Implement DSU with union by rank and compare tree heights against union by size.
- [ ] **2.** Add a maximum spanning tree mode and test on negative edge weights.
- [ ] **3.** Implement Boruvka's MST algorithm and verify matching total weight with Kruskal/Prim.
- [ ] **4.** Build a dense-graph benchmark comparing Kruskal's O(E log E) and Prim's O(E log V) behavior.


### ALG-103 — Bellman-Ford & Floyd-Warshall Negative Cycles

- [ ] **1.** Reconstruct a shortest path and verify its weight equals the returned distance.
- [ ] **2.** Add Johnson's algorithm using Bellman-Ford potentials plus Dijkstra.
- [ ] **3.** Test unreachable vertices, zero-weight cycles, and negative self-loops.
- [ ] **4.** Compare O(VE) Bellman-Ford against SPFA on random graphs and adversarial cases.


### ALG-104 — 2-SAT via Implication Graph & SCCs

- [ ] **1.** Reconstruct an assignment satisfying a random satisfiable formula and test it with satisfies.
- [ ] **2.** Implement Tarjan SCCs as an alternative to Kosaraju and verify the same satisfiability results.
- [ ] **3.** Add unit clauses, duplicate literals, and tautologies.
- [ ] **4.** Model a small graph-coloring or scheduling problem as 2-SAT.


### ALG-105 — KMP, Z-Algorithm & Rabin-Karp Search

- [ ] **1.** Compare match results across all three algorithms on random and repetitive strings.
- [ ] **2.** Test empty patterns, patterns longer than text, overlapping matches, and UTF-8 byte boundaries.
- [ ] **3.** Add Aho-Corasick for simultaneous matching of a dictionary of patterns.
- [ ] **4.** Benchmark pathological patterns such as 'aaaa...ab' to demonstrate linear behavior.


### ALG-106 — B+ Tree Page Index & Range Scans

- [ ] **1.** Implement deletion with borrowing from a sibling and merging underfull nodes.
- [ ] **2.** Compare page counts and height against a sorted Vec on random insert workloads.
- [ ] **3.** Add range-scan iterators that do not allocate a Vec.
- [ ] **4.** Serialize pages to byte buffers and test rebuilding from serialized pages.


### ALG-107 — LSM-Tree Engine with WAL & Compaction

- [ ] **1.** Add write-ahead log persistence and recovery tests that replay only unflushed operations.
- [ ] **2.** Implement leveled compaction and compare read/write amplification against size-tiered compaction.
- [ ] **3.** Fuzz the Bloom filter false-positive rate against theory for various bits-per-key settings.
- [ ] **4.** Add merged range scans over memtable and SSTable iterators.


### ALG-108 — ARIES Write-Ahead-Log Crash Recovery

- [ ] **1.** Add checkpoint records and skip log scanning before the checkpoint's dirty-page table.
- [ ] **2.** Simulate a crash during undo and verify recovery is idempotent.
- [ ] **3.** Model page writes as byte buffers and validate torn-write detection with checksums.
- [ ] **4.** Generate random workloads and compare recovered state against a crash-free oracle.


### ALG-109 — MVCC Snapshot Isolation & Serializability

- [ ] **1.** Construct a write-skew schedule and show snapshot isolation allows it while serializable validation rejects it.
- [ ] **2.** Add garbage collection that removes versions older than the oldest active snapshot.
- [ ] **3.** Run deterministic interleavings of concurrent transactions and compare outcomes with a serial oracle.
- [ ] **4.** Add range scans over a snapshot-consistent BTreeMap view.


### ALG-110 — State-Based CRDTs: Counters, LWW & OR-Set

- [ ] **1.** Write property-style tests that randomize merge order and check all replicas converge.
- [ ] **2.** Add PN-Counter decrements and verify merge across three replicas.
- [ ] **3.** Implement delta-state CRDT variants and compare payload sizes.
- [ ] **4.** Add remove-wins set semantics and document the semantic difference.


### ALG-111 — Vector Clocks & Causal Broadcast

- [ ] **1.** Simulate three processes broadcasting with random delays and verify deliveries preserve causality.
- [ ] **2.** Detect concurrent updates in a replicated register and demonstrate merge-order independence.
- [ ] **3.** Implement causal stability detection from acknowledgments and garbage-collect clock entries.
- [ ] **4.** Compare vector clocks with Lamport timestamps on concurrent events.


### ALG-112 — Chandy-Lamport Distributed Snapshot

- [ ] **1.** Verify the recorded global state equals a valid cut for simple message schedules.
- [ ] **2.** Add channel message IDs and assert each message appears either in the snapshot or after the cut.
- [ ] **3.** Simulate multiple concurrent snapshots and compare results.
- [ ] **4.** Add process failure during snapshot and discuss why the algorithm assumes reliable FIFO channels.


### ALG-113 — Two-Phase Commit & Saga Coordinator

- [ ] **1.** Add durability: log coordinator decisions and recover after a crash between phases.
- [ ] **2.** Implement three-phase commit and compare blocking behavior under participant failure.
- [ ] **3.** Model sagas with parallel branches and idempotent compensations.
- [ ] **4.** Test empty step lists and failures on the first, middle, and last steps.


### ALG-114 — RV32I RISC-V Instruction-Set Emulator

- [ ] **1.** Assemble and run a loop computing factorial and a recursive Fibonacci routine.
- [ ] **2.** Add the RV32M multiply/divide extension and test edge cases.
- [ ] **3.** Add disassembly output for each executed instruction.
- [ ] **4.** Compare against RISC-V spec test vectors or an existing emulator.


### ALG-115 — ELF64 Parser & Static Relocation Linker

- [ ] **1.** Add symbol-table and string-table parsing and report unresolved symbols.
- [ ] **2.** Fuzz malformed ELF headers and assert no panics occur.
- [ ] **3.** Support section merging and link real object files produced by as/ld -r.
- [ ] **4.** Implement weak symbols and local-versus-global binding precedence.


### ALG-116 — Set-Associative Cache Hierarchy Simulator

- [ ] **1.** Compare LRU, random, and FIFO replacement hit rates on loop and stride traces.
- [ ] **2.** Add write-back and write-allocate policies with dirty eviction tracking.
- [ ] **3.** Simulate inclusive versus exclusive L1/L2 hierarchies on a matrix-multiply trace.
- [ ] **4.** Validate cache capacity and address mapping invariants with property tests.


### ALG-117 — Bimodal & Gshare Branch Predictor Simulator

- [ ] **1.** Generate synthetic branch traces (always-taken, alternating, correlated) and compare accuracy.
- [ ] **2.** Add a tournament predictor choosing between bimodal and gshare with a meta-predictor.
- [ ] **3.** Add branch target buffers (BTB) and estimate fetch latency.
- [ ] **4.** Measure warmup effects by varying table sizes and history lengths.


### ALG-118 — Thompson NFA Regular Expression Engine

- [ ] **1.** Add character classes [a-z], negated classes, and anchors ^ and $.
- [ ] **2.** Implement capture groups by tracking start/end positions per thread.
- [ ] **3.** Compile the NFA to a DFA lazily and compare matching speed.
- [ ] **4.** Fuzz-test regex semantics against a simple reference matcher.


### ALG-119 — Salsa-Style Incremental Query Engine

- [ ] **1.** Model a spreadsheet dependency DAG and measure recomputations after cell edits.
- [ ] **2.** Add dependency version validation like Salsa's red/green algorithm.
- [ ] **3.** Detect dependency cycles at runtime and report clean errors.
- [ ] **4.** Compare eager invalidation with lazy memo validation on random update/query sequences.


### ALG-120 — TSO Memory-Model Litmus Simulator

- [ ] **1.** Show store buffering r0=1,r1=1 is possible under TSO but forbidden under SC.
- [ ] **2.** Add message passing and demonstrate the role of fences.
- [ ] **3.** Add load buffering and compare TSO, PSO, and ARM models.
- [ ] **4.** Generate random litmus programs and compare simulator outcomes with expected model behavior.


### ALG-121 — Bloom & Cuckoo Filters

- [ ] **1.** Plot measured false-positive rate against theoretical (1 - e^{-kn/m})^k for several configs.
- [ ] **2.** Test Cuckoo filter insert/remove/contains cycles and measure load factor.
- [ ] **3.** Implement a counting Bloom filter with saturating counters and test deletions.
- [ ] **4.** Compare space per key for Bloom, Cuckoo, and a sorted Vec at target FP rates.


### ALG-122 — HPACK Header Compression (RFC 7541)

- [ ] **1.** Add Huffman decoding and encoding using the RFC 7541 Appendix B code table.
- [ ] **2.** Implement dynamic table size updates (0x20 prefix) and test eviction.
- [ ] **3.** Round-trip randomized header lists with repeated names and values.
- [ ] **4.** Check against RFC 7541 test vectors and report compression ratios.


### ALG-123 — Token Bucket Policing & WFQ Scheduler

- [ ] **1.** Verify WFQ bandwidth shares match flow weights over long synthetic traffic.
- [ ] **2.** Add strict priority queues and compare tail latency against WFQ.
- [ ] **3.** Implement deficit round robin and compare fairness guarantees and complexity.
- [ ] **4.** Simulate bursty traffic through token-bucket shapers and plot admitted throughput.


### ALG-124 — TLS 1.3 Key Schedule over HKDF-SHA256

- [ ] **1.** Verify SHA-256, HMAC, and HKDF against NIST/RFC vectors.
- [ ] **2.** Test the full key schedule against RFC 8448 example transcripts.
- [ ] **3.** Add SHA-384 and implement the cipher-suite hash abstraction.
- [ ] **4.** Implement record encryption/decryption with AES-GCM and sequence-number nonce XOR.


### ALG-125 — Shamir Secret Sharing & Feldman VSS

- [ ] **1.** Test threshold reconstruction with every subset of size t and show t-1 shares reveal nothing.
- [ ] **2.** Add share verification to detect tampered shares via commitments.
- [ ] **3.** Implement verifiable secret resharing without reconstructing the secret.
- [ ] **4.** Compare naive O(t^2) interpolation against product-tree optimized versions.


### ALG-126 — KD-Tree & Ball-Tree Nearest Neighbors

- [ ] **1.** Validate KD-tree and ball-tree nearest neighbors against brute force on random point sets.
- [ ] **2.** Compare query performance on clustered versus uniform distributions and in 2D versus higher dimensions.
- [ ] **3.** Add k-NN with a max-heap of size k.
- [ ] **4.** Implement incremental insertion with periodic rebalancing and test correctness.


### ALG-127 — Sobol Quasi-Monte Carlo & Variance Reduction

- [ ] **1.** Verify Sobol point discrepancy versus pseudo-random points on smooth and discontinuous integrands.
- [ ] **2.** Measure variance reduction of antithetic and control variates on an option-like payoff.
- [ ] **3.** Add scrambled Sobol via random digital shifts for unbiased error estimation.
- [ ] **4.** Compare convergence rates O(1/N) versus O(1/sqrt(N)) on a 2D test function.


### ALG-128 — Crank-Nicolson Heat Equation Solver

- [ ] **1.** Verify second-order convergence in dt and dx on a sine-wave exact solution.
- [ ] **2.** Add Neumann (insulated) boundary conditions and tests for heat conservation.
- [ ] **3.** Implement 2D ADI Crank-Nicolson and compare against explicit stability limits.
- [ ] **4.** Benchmark Thomas solve against naive Gaussian elimination for larger grids.


### ALG-129 — Exact Rationals & Symbolic Differentiation

- [ ] **1.** Differentiate polynomials and check against known derivatives via random rational evaluations.
- [ ] **2.** Add trig, exp, and log functions with chain-rule differentiation.
- [ ] **3.** Implement canonical polynomial simplification and compare coefficient vectors.
- [ ] **4.** Write a pretty-printer that inserts minimal parentheses while preserving precedence.


### ALG-130 — SMILES Parser & Morgan Fingerprints

- [ ] **1.** Parse diverse SMILES strings (benzene, ethanol, caffeine) and verify formulas and bond counts.
- [ ] **2.** Compute Tanimoto similarity between fingerprints of similar and dissimilar molecules.
- [ ] **3.** Add aromatic lowercase atoms and kekulization checks.
- [ ] **4.** Compare radius-1, radius-2, and radius-3 fingerprint collisions on a small molecule dataset.


### ALG-131 — Fitch Parsimony & Bootstrap Phylogenetics

- [ ] **1.** Verify parsimony scores against hand-computed examples on small trees.
- [ ] **2.** Implement consensus tree construction from bootstrap splits and compute support percentages.
- [ ] **3.** Add Sankoff dynamic programming with weighted substitution costs.
- [ ] **4.** Test gaps and ambiguous states (e.g., N) in alignments.


### ALG-132 — Price-Time Limit Order Book Matching Engine

- [ ] **1.** Test crossing orders, partial fills, multi-level sweeps, and cancels by id.
- [ ] **2.** Add modify/cancel-replace and document queue-position rules.
- [ ] **3.** Replay a deterministic order feed and verify invariants (no crossed book, non-negative quantities).
- [ ] **4.** Implement a call auction uncrossing at market open.


### ALG-133 — Monte Carlo Options with Antithetic & Control Variates

- [ ] **1.** Verify Black-Scholes against put-call parity and known textbook values.
- [ ] **2.** Quantify variance reduction as a function of sample size for both methods.
- [ ] **3.** Add importance sampling for deep out-of-the-money options.
- [ ] **4.** Compare convergence to the analytic closed form for 1k to 1M simulated paths.


### ALG-134 — CART Decision Trees & Random Forests

- [ ] **1.** Add regression trees using MSE and compare with classification trees on synthetic data.
- [ ] **2.** Implement out-of-bag accuracy estimation.
- [ ] **3.** Test pruning strategies to reduce overfitting on noisy datasets.
- [ ] **4.** Draw decision boundaries for 2D datasets and verify feature subsampling behavior.


### ALG-135 — Logistic/Softmax Regression & Classification Metrics

- [ ] **1.** Generate linearly separable and noisy datasets and track accuracy over epochs.
- [ ] **2.** Add mini-batch SGD and compare convergence with full-batch gradient descent.
- [ ] **3.** Implement precision, recall, F1, and per-class one-vs-rest AUC.
- [ ] **4.** Use Newton's method (IRLS) for logistic regression and compare iterations to gradient descent.


### ALG-136 — PCA & Whitening via Jacobi Eigendecomposition

- [ ] **1.** Verify reconstruction error decreases as components increase and reaches zero with all components.
- [ ] **2.** Compare Jacobi eigendecomposition against power iteration and QR on small matrices.
- [ ] **3.** Test PCA on correlated 2D Gaussian data and check the whitened covariance is identity.
- [ ] **4.** Add a streaming/incremental covariance update variant.


### ALG-137 — Value Iteration, Q-Learning & SARSA

- [ ] **1.** Plot learning curves across episodes and compare Q-learning and SARSA on a cliff-like grid.
- [ ] **2.** Add stochastic wind/slip transitions and verify convergence to the optimal policy.
- [ ] **3.** Implement expected SARSA and double Q-learning.
- [ ] **4.** Visualize value functions and greedy policies for multiple gamma values.


### ALG-138 — Gaussian Mixture Models with Expectation-Maximization

- [ ] **1.** Verify log-likelihood is non-decreasing across EM iterations on synthetic clusters.
- [ ] **2.** Compare random initialization versus K-means++ initialization convergence.
- [ ] **3.** Add full covariance support and test on elongated clusters.
- [ ] **4.** Use BIC/AIC to select the number of components on generated datasets.


### ALG-139 — Held-Karp TSP & 2-Opt Local Search

- [ ] **1.** Compare Held-Karp against brute-force permutations for n <= 8.
- [ ] **2.** Measure the gap between nearest-neighbor+2-opt and exact optima on random Euclidean instances.
- [ ] **3.** Add capacity constraints for a small VRP or multiple-TSP variant.
- [ ] **4.** Implement Held-Karp with rolling subset layers to reduce memory.


### ALG-140 — Sweep-Line Segment Intersection Reporting

- [ ] **1.** Fuzz-test segments_intersect against an exact rational orientation implementation.
- [ ] **2.** Extend orthogonal_intersections to report intersection coordinates and handle duplicates.
- [ ] **3.** Implement full Bentley-Ottmann for arbitrary segment orientations and compare with brute force.
- [ ] **4.** Benchmark sweep-line versus brute force on 10k orthogonal segments.
