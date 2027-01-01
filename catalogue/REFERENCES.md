# 200-Project Master Catalogue — Reference Bibliography

Curated project-to-reference mapping across all 9 tiers of the *Must-Do Rust Projects: 200-Project Master Reference Catalogue*. Every external link is a canonical specification, RFC, textbook, or crate; internal links connect directly to existing `rust_practice` guides and crates.

> See also the repository-wide list in [`../RUST_REFERENCES.md`](../RUST_REFERENCES.md) (searchable inside `tools/quiz_cli` via `l`).

---

## Internal `rust_practice` Cross-Links

- **Roadmap & Mastery Rubric:** [`../ROADMAP.md`](../ROADMAP.md)
- **Rust Language & Ownership:** [`../interview/RUST_LANGUAGE_GUIDE.md`](../interview/RUST_LANGUAGE_GUIDE.md), [`../interview/QUESTIONS.md`](../interview/QUESTIONS.md), [`../interview/EXERCISES.md`](../interview/EXERCISES.md)
- **Algorithms & Competitive Prep:** [`../leetcode/README.md`](../leetcode/README.md), [`../leetcode/HINTS.md`](../leetcode/HINTS.md), [`../leetcode/docs/README.md`](../leetcode/docs/README.md), [`../leetcode/EASY_MEDIUM_LADDER.md`](../leetcode/EASY_MEDIUM_LADDER.md)
- **Portfolio Projects:** [`../projects/README.md`](../projects/README.md) (`task-cli`, `tokio-service`, `web-api`)
- **Performance & SIMD:** [`../sort-bench/JOURNEY.md`](../sort-bench/JOURNEY.md), [`../sort-bench/OPTIMIZATIONS.md`](../sort-bench/OPTIMIZATIONS.md), [`../sort-bench/RUST_TECHNIQUES.md`](../sort-bench/RUST_TECHNIQUES.md), [`../sort-bench/C_TECHNIQUES.md`](../sort-bench/C_TECHNIQUES.md)
- **Embedded Rust & Robotics:** [`../embedded/README.md`](../embedded/README.md), [`../embedded/08_advanced_topics.md`](../embedded/08_advanced_topics.md)

---

## Tier 0 — Fluency Ramp (0.01–0.20)

- [The Rust Programming Language ("The Book")](https://doc.rust-lang.org/book/) — primary companion for ownership, borrowing, structs, enums, `Option`/`Result`, iterators, and Cargo modules.
- [Rust by Example](https://doc.rust-lang.org/rust-by-example/) — concise runnable snippets for `FromStr`, `Display`, slices, file I/O, and threads.
- [Command Line Applications in Rust](https://rust-cli.github.io/book/index.html) — idiomatic CLI parsing, exit codes, stdout buffering, and error ergonomics (`0.01`–`0.14`, `0.19`).
- [Standard Library `std::io`, `std::fs`, `std::net`](https://doc.rust-lang.org/std/) — `BufReader`, `BufWriter`, `OpenOptions`, `TcpStream`, `Instant`, `Duration`.
- [Serde Documentation](https://serde.rs/) — `Serialize` / `Deserialize` for JSON flashcard decks (`0.13`).

## Tier 1 — Educational Foundations (01–20)

- [PNG Specification (ISO/IEC 15948)](https://www.w3.org/TR/png/) & [ELF Format (System V ABI)](https://refspecs.linuxfoundation.org/elf/elf.pdf) — binary framing, big/little-endian parsing, CRC-32 (`01`).
- [Cowgod's CHIP-8 Technical Reference](http://devernay.free.fr/hacks/chip8/C8TECH10.HTM) — opcodes, timers, display, and keypad layout (`02`).
- [Crafting Interpreters](https://craftinginterpreters.com/) — recursive descent, tokens, ASTs, and bytecode VMs (`03`, `23`).
- [Ray Tracing in One Weekend](https://raytracing.github.io/) — spheres, materials, diffuse/specular reflection, BVH (`04`, `48`).
- [Redis RESP2 Protocol Spec](https://redis.io/docs/latest/develop/reference/protocol-spec/) — framing and TCP commands (`05`).
- [ripgrep internals & BurntSushi's blog](https://blog.burntsushi.net/ripgrep/) — fast search, mmap, UTF-8 boundaries (`06`).
- [Rust Design Patterns — Typestate](https://rust-unofficial.github.io/patterns/patterns/behavioural/typestate.html) — zero-sized markers, `PhantomData`, sealed traits (`07`).
- [Git Internals — Git Objects](https://git-scm.com/book/en/v2/Git-Internals-Git-Objects) — SHA-1 content addressing, zlib streams, trees, commits (`10`).
- [Regular Expression Matching Can Be Simple And Fast (Russ Cox)](https://swtch.com/~rsc/regexp/regexp1.html) — Thompson NFA linear-time matching (`12`).
- [RFC 9112 — HTTP/1.1](https://www.rfc-editor.org/rfc/rfc9112) — raw request parsing, chunked encoding, keep-alive (`18`).
- [Argon2 RFC 9106](https://www.rfc-editor.org/rfc/rfc9106) & [ChaCha20-Poly1305 RFC 8439](https://www.rfc-editor.org/rfc/rfc8439) — KDF and AEAD vault (`16`).
- [Knuth & Plass (1981), *Breaking Paragraphs into Lines*](http://www.eprg.org/G53DOC/pdfs/knuth-plass-breaking.pdf) & [PDF 1.7 Spec](https://opensource.adobe.com/dc-acrobat-sdk-docs/pdfstandards/PDF32000_2008.pdf) (`20`).

## Tier 2 — Production Architecture, Async & Metaprogramming (21–40)

- [LevelDB / RocksDB Format Docs](https://github.com/google/leveldb/blob/main/doc/impl.md) — memtable, WAL, SSTables, compaction (`21`).
- [Tokio Tutorial](https://tokio.rs/tokio/tutorial) & [Mini-Redis](https://github.com/tokio-rs/mini-redis) — `select!`, cancellation safety, backpressure (`22`, `25`).
- [Learn wgpu](https://sotrh.github.io/learn-wgpu/) — pipelines, indirect draws, WGSL compute (`24`, `36`, `38`).
- [Proc-Macro Workshop (dtolnay)](https://github.com/dtolnay/proc-macro-workshop) — `syn`, `quote`, `trybuild`, spans (`26`).
- [SQLite File Format & Architecture](https://www.sqlite.org/fileformat.html) — slotted pages, B+Trees, WAL recovery (`27`).
- [Pan Docs (GameBoy Technical Reference)](https://gbdev.io/pandocs/) — LR35902 CPU, PPU, APU, MBC (`28`).
- [Salsa Book](https://salsa-rs.github.io/salsa/) — demand-driven incremental computation (`35`).
- [PubGrub Version Solver Algorithm](https://nex3.medium.com/pubgrub-2fb6470504f) — CDCL-style dependency resolution (`40`).
- [RFC 9113 — HTTP/2](https://www.rfc-editor.org/rfc/rfc9113) & [RFC 7541 — HPACK](https://www.rfc-editor.org/rfc/rfc7541) (`33`).
- [Language Server Protocol Spec](https://microsoft.github.io/language-server-protocol/) (`34`).
- [Extended Position Based Dynamics (Müller et al.)](https://matthias-research.github.io/pages/publications/XPBD.pdf) (`37`).

## Tier 3 — Interop, WASM, Data, Embedded & Security (41–60)

- [The Rustonomicon — FFI](https://doc.rust-lang.org/nomicon/ffi.html) & [PyO3 Guide](https://pyo3.rs/) (`41`).
- [Wasmtime Docs](https://docs.wasmtime.dev/) & [WebAssembly Core Spec](https://webassembly.github.io/spec/core/) (`42`, `83`).
- [Embassy Book](https://embassy.dev/book/) & [The Embedded Rust Book](https://docs.rust-embedded.org/book/) (`44`).
- [RFC 8446 — TLS 1.3](https://www.rfc-editor.org/rfc/rfc8446) & [RFC 8448 Test Vectors](https://www.rfc-editor.org/rfc/rfc8448) (`45`).
- [Gorilla: A Fast, Scalable, In-Memory Time Series Database](https://www.vldb.org/pvldb/vol8/p1816-teller.pdf) (`47`).
- [Physically Based Rendering (PBRT)](https://www.pbr-book.org/) (`48`).
- [rkyv Architecture Docs](https://rkyv.org/) (`49`).
- [HNSW Paper (Malkov & Yashunin)](https://arxiv.org/abs/1603.09320) (`50`).
- [RFC 1035 — Domain Names](https://www.rfc-editor.org/rfc/rfc1035) (`53`).
- [A Prettier Printer (Wadler)](https://homepages.inf.ed.ac.uk/wadler/papers/prettier/prettier.pdf) (`54`).
- [GGUF Format Spec (ggml)](https://github.com/ggml-org/ggml/blob/master/docs/gguf.md) (`55`).
- [Noise Protocol Framework](https://noiseprotocol.org/) & [WireGuard Paper](https://www.wireguard.com/papers/wireguard.pdf) (`57`).

## Tier 4 — Advanced Systems, `unsafe` & Runtime Internals (61–80)

- [Rust Atomics and Locks (Mara Bos)](https://marabos.nl/atomics/) — memory ordering, atomics, spinlocks, channels (`62`, `70`).
- [Asynchronous Programming in Rust](https://rust-lang.github.io/async-book/) — `Future`, `Pin`, `Waker`, executors (`61`).
- [In Search of an Understandable Consensus Algorithm (Raft)](https://raft.github.io/raft.pdf) (`63`).
- [Linux `namespaces(7)`, `cgroups(7)`, `seccomp(2)`](https://man7.org/linux/man-pages/) (`64`).
- [RFC 9293 — TCP](https://www.rfc-editor.org/rfc/rfc9293) (`65`).
- [Aya eBPF Book](https://aya-rs.dev/book/) (`66`, `76`).
- [Cranelift Docs](https://cranelift.dev/) (`67`, `83`).
- [RFC 9000 — QUIC](https://www.rfc-editor.org/rfc/rfc9000) & [RFC 9002 — Loss Detection](https://www.rfc-editor.org/rfc/rfc9002) (`69`).
- [Lord of the `io_uring`](https://unixism.net/loti/) (`71`).
- [DWARF Standard](https://dwarfstd.org/) (`72`, `76`).
- [AFL Technical Whitepaper](https://lcamtuf.coredump.cx/afl/technical_details.txt) (`74`).
- [GFS Paper (Ghemawat et al.)](https://research.google/pubs/the-google-file-system/) (`80`).

## Tier 5 — Grandmaster Challenges (81–100)

- [Writing an OS in Rust (Philipp Oppermann)](https://os.phil-opp.com/) (`81`, `100`).
- [Linux KVM API Documentation](https://docs.kernel.org/virt/kvm/api.html) & [Firecracker Architecture](https://github.com/firecracker-microvm/firecracker/blob/main/docs/design.md) (`82`).
- [FoundationDB Deterministic Simulation](https://apple.github.io/foundationdb/testing.html) (`85`).
- [HotStuff BFT Paper](https://arxiv.org/abs/1803.05069) (`92`).
- [Distributed Snapshots (Chandy & Lamport)](https://lamport.azurewebsites.net/pubs/chandy.pdf) (`93`).
- [MiniSat / CDCL Handbook](https://minisat.se/) (`96`).
- [Kademlia DHT Paper](https://pdos.csail.mit.edu/~petar/papers/maymounkov-kademlia-lncs.pdf) (`98`).
- [seL4 Microkernel Docs](https://sel4.systems/) (`100`, `101`).

## Tier God — Frontier Research (101–120)

- [Verus Verification Guide](https://verus-lang.github.io/verus/guide/) & [Kani Verifier](https://model-checking.github.io/kani/) (`101`, `103`).
- [TFHE / Zama Concrete Docs](https://docs.zama.ai/) (`102`).
- [NIST FIPS 203 (ML-KEM) & FIPS 204 (ML-DSA)](https://csrc.nist.gov/pubs/fips/203/final) (`103`).
- [4D Gaussian Splatting (Wu et al.)](https://arxiv.org/abs/2310.08528) (`105`).
- [The Little Typer / Proof Theory & NbE](https://davidchristiansen.dk/tutorials/nbe/) (`107`).
- [Jolt / Lasso zkVM Papers](https://a16zcrypto.com/posts/article/building-jolt/) (`108`).
- [egg — Fast and Extensible Equality Saturation](https://egraphs-good.github.io/) (`116`).
- [RFC 9171 — Bundle Protocol v7 (DTN)](https://www.rfc-editor.org/rfc/rfc9171) (`118`).

## LeetCode Tier (LC-01–LC-20)

- [Algorithms for Competitive Programming (`cp-algorithms`)](https://cp-algorithms.com/) — segment trees, DSU, KMP, Z, Dinic, HLD, FFT/NTT, geometry.
- [CSES Problem Set](https://cses.fi/problemset/) — canonical benchmarks for every pattern in LC-01–LC-20.
- [Repository Deep Dives: `leetcode/docs/`](../leetcode/docs/README.md) — Rust-specific idioms, ownership, and complexity traps.

## Algorithms Hall of Fame (ALG-01–ALG-40)

- [RFC 8878 — Zstandard Compression & FSE](https://www.rfc-editor.org/rfc/rfc8878) (`ALG-06`).
- [RFC 1951 — Deflate](https://www.rfc-editor.org/rfc/rfc1951) (`ALG-08`).
- [RFC 6234 — SHA-256](https://www.rfc-editor.org/rfc/rfc6234) & [BLAKE3 Spec](https://github.com/BLAKE3-team/BLAKE3-specs) (`ALG-13`).
- [RFC 7748 — Curve25519 (X25519)](https://www.rfc-editor.org/rfc/rfc7748) (`ALG-12`).
- [FlashAttention Paper (Dao et al.)](https://arxiv.org/abs/2205.14135) (`ALG-19`).
- [Paxos Made Simple (Lamport)](https://lamport.azurewebsites.net/pubs/paxos-simple.pdf) (`ALG-23`).
- [Jump Consistent Hash (Lamping & Veach)](https://arxiv.org/abs/1406.2294) & [Maglev](https://research.google/pubs/maglev-a-fast-and-reliable-software-network-load-balancer/) (`ALG-24`).
- [Myers Diff Algorithm (1986)](http://www.xmailserver.org/diff2.pdf) (`ALG-26`).
- [Knuth's Dancing Links (DLX)](https://arxiv.org/abs/cs/0011047) (`ALG-37`).
- [SwissTable / hashbrown Design Notes](https://abseil.io/about/design/swisstables) (`ALG-40`).

- Flajolet, Fusy, Gandouet & Meunier, HyperLogLog: the analysis of a near-optimal cardinality estimation algorithm (AofA 2007) (`ALG-41`).
- Cormode & Muthukrishnan, An Improved Data Stream Summary: The Count-Min Sketch and its Applications (JCSS 2005) (`ALG-42`).
- Pagh & Rodler, Cuckoo Hashing (Journal of Algorithms 2004) (`ALG-43`).
- Grossi, Gupta & Vitter, High-order entropy-compressed text indexes (SODA 2003) (`ALG-44`).
- Broder, On the resemblance and containment of documents (SEQUENCES 1997) (`ALG-45`).
- Vitter, Random sampling with a reservoir (ACM TOMS 1985) (`ALG-46`).
- Dinic, Algorithm for solution of a problem of maximum flow in networks with power estimation (Soviet Math Doklady 1970) (`ALG-47`).
- Busacker & Gowen, A Procedure for Determining a Family of Minimum-Cost Network Flow Patterns (ORO 1961) (`ALG-48`).
- Sleator & Tarjan, A data structure for dynamic trees (JCSS 1983) (`ALG-49`).
- Lengauer & Tarjan, A fast algorithm for finding dominators in a flowgraph (TOPLAS 1979) (`ALG-50`).
- Gale & Shapley, College Admissions and the Stability of Marriage (American Mathematical Monthly 1962) (`ALG-51`).
- Kirkpatrick, Gelatt & Vecchi, Optimization by Simulated Annealing (Science 1983) (`ALG-52`).
- Blumer, Blumer, Haussler, Ehrenfeucht, Chen & Seiferas, The smallest automaton recognizing the subwords of a text (TCS 1985) (`ALG-53`).
- Boehm, Atkinson & Plass, Ropes: an alternative to strings (Software Practice & Experience 1987) (`ALG-54`).
- Chaitin et al., Register allocation via coloring (Computer Languages 1981) (`ALG-55`).
- Witten, Neal & Cleary, Arithmetic coding for data compression (CACM 1987) (`ALG-56`).
- Merkle, A digital signature based on a conventional encryption function (CRYPTO 1987) (`ALG-57`).
- Ongaro & Ousterhout, In Search of an Understandable Consensus Algorithm (USENIX ATC 2014) (`ALG-58`).
- Black & Scholes, The Pricing of Options and Corporate Liabilities (Journal of Political Economy 1973) (`ALG-59`).
- Cox, Ross & Rubinstein, Option pricing: A simplified approach (Journal of Financial Economics 1979) (`ALG-60`).
- Nelson & Siegel, Parsimonious Modeling of Yield Curves (Journal of Business 1987) (`ALG-61`).
- Markowitz, Portfolio Selection (Journal of Finance 1952) (`ALG-62`).
- Jorion, Value at Risk: The New Benchmark for Managing Financial Risk (McGraw-Hill) (`ALG-63`).
- Almgren & Chriss, Optimal execution of portfolio transactions (Journal of Risk 2000/2001) (`ALG-64`).
- Barnes & Hut, A hierarchical O(N log N) force-calculation algorithm (Nature 1986) (`ALG-65`).
- Lennard-Jones, Cohesion (Proceedings of the Physical Society 1931) (`ALG-66`).
- Metropolis, Rosenbluth, Rosenbluth, Teller & Teller, Equation of state calculations by fast computing machines (Journal of Chemical Physics 1953) (`ALG-67`).
- McNamara & Zanetti, Use of the Boltzmann equation to simulate lattice-gas automata (Physical Review Letters 1988) (`ALG-68`).
- Cooley & Tukey, An algorithm for the machine calculation of complex Fourier series (Mathematics of Computation 1965) (`ALG-69`).
- Feynman, Simulating physics with computers (International Journal of Theoretical Physics 1982) (`ALG-70`).
- Hestenes & Stiefel, Methods of conjugate gradients for solving linear systems (J. Res. NBS 1952) (`ALG-71`).
- Golub & Van Loan, Matrix Computations (Johns Hopkins University Press) (`ALG-72`).
- Cooley & Tukey, An algorithm for the machine calculation of complex Fourier series (1965) (`ALG-73`).
- Miller, Riemann's hypothesis and tests for primality (JCSS 1976) (`ALG-74`).
- Andrew, Another efficient algorithm for convex hulls in two dimensions (Information Processing Letters 1979) (`ALG-75`).
- Aberth, Iteration methods for finding all zeros of a polynomial simultaneously (Mathematics of Computation 1973) (`ALG-76`).
- Sennrich, Haddow & Birch, Neural Machine Translation of Rare Words with Subword Units (ACL 2016) (`ALG-77`).
- Mikolov, Chen, Corrado & Dean, Efficient Estimation of Word Representations in Vector Space (arXiv:1301.3781) (`ALG-78`).
- Rasmussen & Williams, Gaussian Processes for Machine Learning (MIT Press 2006) (`ALG-79`).
- Agrawal & Srikant, Fast Algorithms for Mining Association Rules (VLDB 1994) (`ALG-80`).
- Guttman, R-Trees: A Dynamic Index Structure for Spatial Searching (SIGMOD 1984) (`ALG-81`).
- Ng, Jordan & Weiss, On Spectral Clustering: Analysis and an Algorithm (NIPS 2001) (`ALG-82`).
- Percival, Stronger key derivation via sequential memory-hard functions (BSDCon 2009) (`ALG-83`).
- Pedersen, Non-interactive and information-theoretic secure verifiable secret sharing (CRYPTO 1991) (`ALG-84`).
- Luby, LT Codes (FOCS 2002) (`ALG-85`).
- Ha, Rhee & Xu, CUBIC: a new TCP-friendly high-speed TCP variant (ACM SIGOPS OSR 2008) (`ALG-86`).
- Maymounkov & Mazières, Kademlia: A Peer-to-Peer Information System Based on the XOR Metric (IPTPS 2002) (`ALG-87`).
- Laurie, Langley & Kasper, Certificate Transparency (RFC 6962, IETF 2013) (`ALG-88`).
- Möller & Trumbore, Fast, Minimum Storage Ray/Triangle Intersection (Journal of Graphics Tools 1997) (`ALG-89`).
- Perlin, An image synthesizer (SIGGRAPH 1985) (`ALG-90`).
- de Cheveigné & Kawahara, YIN, a fundamental frequency estimator for speech and music (JASA 2002) (`ALG-91`).
- Besl & McKay, A Method for Registration of 3-D Shapes (IEEE TPAMI 1992) (`ALG-92`).
- Pevzner, Tang & Waterman, An Eulerian path approach to DNA fragment assembly (PNAS 2001) (`ALG-93`).
- Saitou & Nei, The neighbor-joining method: a new method for reconstructing phylogenetic trees (Molecular Biology and Evolution 1987) (`ALG-94`).
- Aragon & Seidel, Randomized search trees (FOCS 1989) (`ALG-95`).
- Marques-Silva & Sakallah, GRASP: A Search Algorithm for Propositional Satisfiability (IEEE Transactions on Computers 1999) (`ALG-96`).
- Knowlton, A Fast Storage Allocator (Communications of the ACM 1965) (`ALG-97`).
- O'Neil, O'Neil & Weikum, The LRU-K Page Replacement Algorithm For Database Disk Buffering (SIGMOD 1993) (`ALG-98`).
- Anderson & Moore, Optimal Control: Linear Quadratic Methods (Prentice Hall 1990) (`ALG-99`).
- Giffler & Thompson, Algorithms for Solving Production-Scheduling Problems (Operations Research 1960) (`ALG-100`).

## Verification Toolkit

- [Miri](https://github.com/rust-lang/miri) — undefined-behavior detector for `unsafe` code.
- [Loom](https://docs.rs/loom/latest/loom/) — exhaustive concurrency/atomic interleaving checker.
- [Proptest Book](https://proptest-rs.github.io/proptest/intro.html) — property-based testing with shrinking.
- [Cargo Fuzz Book](https://rust-fuzz.github.io/book/) — coverage-guided fuzzing (`libFuzzer`).
- [trybuild](https://docs.rs/trybuild/latest/trybuild/) — compile-fail tests for typestates & proc-macros.
- [Criterion.rs](https://bheisler.github.io/criterion.rs/book/) — statistical benchmarking.
