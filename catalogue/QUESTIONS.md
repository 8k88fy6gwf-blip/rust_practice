# 200-Project Catalogue — Active Recall Q&A Bank

Use this bank to drill the core systems, language, and algorithmic concepts across all 9 tiers of the Master Catalogue. Format matches `interview/QUESTIONS.md` so it works directly with `tools/quiz_cli --deck catalogue/QUESTIONS.md`.

<details><summary>Why should Tier 0–5 projects split core logic into `src/lib.rs` and keep `src/main.rs` thin?</summary>
Putting core logic in `src/lib.rs` with typed error enums and zero `stdout`/process-exit side effects makes every component directly unit-testable, reusable across binaries/benchmarks/fuzzers, and clean under `cargo test --doc`. `src/main.rs` only handles CLI parsing, I/O wiring, and error reporting.
</details>

<details><summary>What is the difference between `String` and `&str`, and when does zero-copy parsing (`Token<'a>`) pay off?</summary>
`String` owns a heap-allocated UTF-8 buffer; `&str` is a borrowed fat pointer `(ptr, len)` into existing UTF-8 memory. Zero-copy lexers/parsers emit tokens borrowing `&'a str` slices directly from the input buffer, eliminating per-token allocations and `clone()` overhead.
</details>

<details><summary>Why do cyclic graphs, VMs, DOMs, and tries prefer arena indices (`Vec<Node>` + `usize`) over `Rc<RefCell<Node>>` in Rust?</summary>
Arenas avoid reference-counting overhead, prevent reference cycles/memory leaks, remove runtime `BorrowMutError` panics, improve CPU cache locality by packing nodes contiguously, and make serialization/snapshots trivial because edges are plain integers.
</details>

<details><summary>How does the typestate pattern (`Conn<Disconnected>` -> `Conn<Connected>`) enforce protocol invariants at zero runtime cost?</summary>
By parameterizing a struct with zero-sized marker types via `PhantomData<State>` and consuming `self` in transition methods, illegal state transitions become compile-time type errors with zero extra bytes or runtime checks.
</details>

<details><summary>What makes a Thompson NFA regex engine immune to catastrophic backtracking?</summary>
Instead of recursively backtracking through capture branches (which can take O(2^n) time on ambiguous patterns), Thompson's simulation tracks the set of all currently active NFA states in lockstep per input character, guaranteeing O(n * m) worst-case time.
</details>

<details><summary>How do LSM-Trees sustain high write throughput compared to in-place B-Trees?</summary>
Writes append sequentially to a Write-Ahead Log (WAL) and insert into an in-memory sorted memtable, turning random writes into sequential I/O. Full memtables flush as immutable sorted SSTables merged later by background compaction.
</details>

<details><summary>What is cancellation safety in `tokio::select!`?</summary>
When one branch of `select!` completes, all other branch futures are dropped immediately at their last `.await`. A future is cancellation-safe if dropping it mid-flight loses no buffered data and leaves shared state consistent (e.g., `TcpStream::readable()` is safe; partially consumed multi-step `read_exact` into a local buffer is not).
</details>

<details><summary>Why must real-time audio callbacks (and hard real-time robotics/BCI loops) avoid heap allocations and mutexes?</summary>
Heap allocators and OS mutexes have unbounded worst-case latency (global locks, page faults, priority inversion). Missing a 48 kHz audio buffer deadline causes audible glitches; lock-free SPSC ring buffers (`rtrb`) and pre-allocated state guarantee deterministic execution.
</details>

<details><summary>Why does an archetype ECS group entities with identical component signatures into dense Structure-of-Arrays tables?</summary>
Systems usually iterate over a subset of components (e.g., `(&mut Pos, &Vel)`). Storing each component type in a contiguous typed column maximizes SIMD/cache utilization and lets the scheduler run disjoint queries concurrently.
</details>

<details><summary>Why must constant-time cryptographic comparisons never short-circuit on the first differing byte?</summary>
Early returns leak the length of the matching prefix through timing side channels. Constant-time equality accumulates `diff |= a ^ b` across all bytes and converts `diff == 0` branchlessly (e.g., via `subtle::ConstantTimeEq`).
</details>

<details><summary>What is Sans-I/O architecture and why is it ideal for Raft, Paxos, TCP, and QUIC?</summary>
A Sans-I/O core exposes a pure state machine (`step(event) -> Vec<Action>`) decoupled from sockets, threads, and wall-clock time. The exact same protocol core runs under production Tokio I/O and inside single-threaded deterministic fault simulations that reproduce rare bugs from a single `u64` seed.
</details>

<details><summary>Why is completion-based async (`io_uring`) trickier for Rust ownership than readiness-based async (`epoll`/`kqueue`)?</summary>
With `epoll`, the OS signals readiness and userspace borrows the buffer only during the synchronous syscall. With `io_uring`, the kernel asynchronously reads/writes the buffer *after* submission; dropping/cancelling a future before the completion queue entry arrives would cause kernel use-after-free unless buffer ownership is transferred to the driver (`'static` or registered buffers).
</details>

<details><summary>Why do lock-free concurrent hash maps need epoch-based reclamation or hazard pointers?</summary>
A lock-free reader may hold a pointer to an old bucket or entry after a writer unlinks or resizes it. Freeing immediately causes use-after-free; reclamation schemes defer `drop`/deallocation until all concurrent readers have exited the epoch or cleared their hazard slot.
</details>

<details><summary>How does deterministic simulation testing (FoundationDB-style) make distributed bugs 100% reproducible?</summary>
Every source of non-determinism (virtual clock, PRNG, packet drops/reordering, disk corruption, task scheduling) is abstracted behind traits inside a single-threaded executor driven by one `u64` seed. Years of simulated faults run in seconds and replay identically on failure.
</details>

<details><summary>What does FlashAttention change about Transformer attention without approximating the math?</summary>
Naive attention materializes the full N×N score matrix in slow GPU HBM. FlashAttention tiles Q/K/V into fast on-chip SRAM and maintains running online-softmax statistics `(max, sum_exp)`, computing exact attention in O(N) extra memory and far fewer HBM reads/writes.
</details>

<details><summary>Why does tANS / FSE (used in Zstandard) beat Huffman coding on skewed symbol distributions?</summary>
Huffman assigns an integer number of bits per symbol, wasting up to nearly 1 bit per symbol on high-probability symbols. Asymmetric Numeral Systems encode fractional bits into a single integer state machine using small lookup tables, approaching Shannon entropy at Huffman-like speed.
</details>

<details><summary>Why does SwissTable (`hashbrown`) probe 16 slots at once?</summary>
It splits the hash into H1 (starting bucket) and a 7-bit H2 fingerprint stored in a separate 1-byte-per-slot metadata array. One 128-bit SIMD compare matches 16 H2 tags simultaneously without touching the key/value cache lines, dramatically cutting cache misses and probe length.
</details>

<details><summary>How does `i128` cross-product math improve computational geometry kernels (convex hull, Delaunay)?</summary>
Floating-point orientation/incircle predicates suffer catastrophic cancellation on nearly collinear or cocircular points, breaking topological invariants. Using exact integer cross products (`i128`) or adaptive exact predicates eliminates degeneracy bugs.
</details>

<details><summary>How does a suffix automaton represent all O(n^2) substrings of a string in O(n) space?</summary>
It groups substrings that share the exact same set of ending positions (`endpos` equivalence classes) into a single state, creating a minimal DAG with at most `2n - 1` states and `3n - 4` transitions built online in linear time.
</details>

<details><summary>When writing `unsafe` Rust (allocators, lock-free rings, FFI), what two verification tools should you always run alongside `cargo test`?</summary>
Run `cargo +nightly miri test` to catch uninitialized memory reads, leaks, and Stacked/Tree Borrows aliasing UB, and run `loom` (for atomics/concurrency) or `kani` (for bounded formal invariants) on tricky invariants—plus document every `unsafe` block with a `// SAFETY:` proof.
</details>
