# 200-Project Catalogue — Flashcards

Compact active-recall cards covering concepts from Tier 0 through Tier God, LeetCode Tier, and Algorithms Hall of Fame. Table format matches `leetcode/FLASHCARDS.md` and works with `tools/quiz_cli`.

| Front | Back |
|---|---|
| `src/lib.rs` vs `src/main.rs` split | Put typed errors, data structures, and testable logic in `lib.rs`; keep CLI parsing and I/O wiring thin in `main.rs`. |
| Zero-copy lexer lifetime `Token<'a>` | Tokens hold `&'a str` slices into the original input buffer to avoid per-token `String` clones. |
| Arena-indexed graph pattern | Store nodes in `Vec<Node>` and edges as `usize` indices to eliminate `Rc<RefCell<_>>` overhead and cycles. |
| Typestate pattern ingredients | Zero-sized marker types + `PhantomData<S>` + `self`-consuming transitions (+ optional sealed traits). |
| Thompson NFA time complexity | O(n * m) worst-case (text length × NFA states), avoiding exponential backtracking. |
| LSM-Tree write path | Sequential WAL append + sorted in-memory memtable -> immutable SSTable flush -> compaction. |
| `tokio::select!` cancellation safety | Losing branches are dropped at their last `.await`; avoid partial stateful reads across `select!` iterations. |
| Real-time audio / DSP rule | Zero heap allocations and zero mutexes on the audio callback thread; communicate via lock-free SPSC rings. |
| Archetype ECS memory layout | Dense Structure-of-Arrays (SoA) columns grouped by component signature for cache-friendly parallel iteration. |
| Constant-time equality rule | Never early-return on mismatch; XOR all bytes and OR into an accumulator to prevent timing leaks. |
| Sans-I/O design | Pure state machine `step(event) -> Vec<Action>` with no sockets, threads, or clocks inside the core. |
| `io_uring` buffer safety hazard | Kernel reads/writes submitted buffers asynchronously; dropping a future early can cause use-after-free. |
| Lock-free memory reclamation | Defer freeing unlinked nodes via epoch-based reclamation or hazard pointers until readers finish. |
| Deterministic simulation testing | Abstract clock, RNG, network, and disk behind traits in a single-threaded runtime keyed by one `u64` seed. |
| `unsafe` invariant contract | Every `unsafe` block needs a concise `// SAFETY:` comment proving all preconditions uphold soundness. |
| Proof-Carrying Code (PCC) | Heavy verification runs offline at the producer; the trusted kernel runs a tiny fast proof checker before loading. |
| E-graph equality saturation | Compactly represents exponentially many equivalent AST rewrites simultaneously for cost-guided extraction. |
| Suffix automaton size bound | At most `2n - 1` states and `3n - 4` transitions for any string of length `n`. |
| Link-Cut Tree decomposition | Partitions a dynamic forest into preferred paths stored in Splay trees for O(log n) amortized link/cut/evert. |
| NTT modulus `998244353` | `119 * 2^23 + 1` — NTT-friendly prime supporting exact polynomial convolution up to length `2^23`. |
| Online safe-softmax trick (FlashAttention) | Track running `(max, sum_exp)` per tile and rescale old accumulator when a larger max arrives. |
| SwissTable control bytes | Store 7-bit H2 tags in a contiguous metadata array; match 16 slots in one SIMD compare. |
| Jump Consistent Hash complexity | O(ln n) time, O(1) memory, minimal key movement when buckets grow/shrink (uniform keys only). |
| GF(2^8) addition & subtraction | Both are bitwise XOR (`a ^ b`); multiplication uses reduction modulo an irreducible polynomial (e.g., `0x11d`). |
| Dancing Links (DLX) trick | Unlink/relink toroidal doubly-linked nodes in O(1) during backtracking for exact cover problems. |
| Myers diff complexity | O(ND) where `N = a.len() + b.len()` and `D` is the minimum edit distance (fast when files are similar). |
| Miri vs Loom vs Kani | Miri catches UB in concrete tests; Loom exhaustively checks atomic interleavings; Kani formally proves properties via SMT. |
| `proptest` vs `cargo-fuzz` | `proptest` generates structured random inputs & shrinks counterexamples; `cargo-fuzz` mutates bytes using edge coverage. |
| `trybuild` use case | Verifies that invalid macro/typestate usages fail to compile with expected error messages. |
| Gorilla timestamp compression | Stores delta-of-deltas (`(t[i] - t[i-1]) - (t[i-1] - t[i-2])`) with variable-width bit codes. |
