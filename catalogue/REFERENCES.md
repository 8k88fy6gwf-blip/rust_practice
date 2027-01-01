# 300-Project Master Catalogue — Reference Bibliography

Curated project-to-reference mapping across all 9 tiers of the *Must-Do Rust Projects: 300-Project Master Reference Catalogue*. Every external link is a canonical specification, RFC, textbook, or crate; internal links connect directly to existing `rust_practice` guides and crates.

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

## Algorithms Hall of Fame (ALG-01–ALG-140)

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
- R. Tarjan, Depth-First Search and Linear Graph Algorithms (SIAM Journal on Computing, 1972) (`ALG-101`).
- J. Hopcroft & R. Tarjan, Algorithm 447: Efficient Algorithms for Graph Manipulation (Communications of the ACM, 1973) (`ALG-101`).
- T. H. Cormen, C. E. Leiserson, R. L. Rivest & C. Stein, Introduction to Algorithms, Ch. 22 (MIT Press) (`ALG-101`).
- J. B. Kruskal, On the Shortest Spanning Subtree of a Graph and the Traveling Salesman Problem (Proceedings of the AMS, 1956) (`ALG-102`).
- R. C. Prim, Shortest Connection Networks and Some Generalizations (Bell System Technical Journal, 1957) (`ALG-102`).
- R. E. Tarjan, Efficiency of a Good But Not Linear Set Union Algorithm (Journal of the ACM, 1975) (`ALG-102`).
- R. Bellman, On a Routing Problem (Quarterly of Applied Mathematics, 1958) (`ALG-103`).
- R. W. Floyd, Algorithm 97: Shortest Path (Communications of the ACM, 1962) (`ALG-103`).
- D. B. Johnson, Efficient Algorithms for Shortest Paths in Sparse Networks (Journal of the ACM, 1977) (`ALG-103`).
- B. Aspvall, M. F. Plass & R. E. Tarjan, A Linear-Time Algorithm for Testing the Truth of Certain Quantified Boolean Formulas (Information Processing Letters, 1979) (`ALG-104`).
- M. R. Garey & D. S. Johnson, Computers and Intractability: A Guide to the Theory of NP-Completeness (W. H. Freeman, 1979) (`ALG-104`).
- R. Tarjan, Depth-First Search and Linear Graph Algorithms (SIAM Journal on Computing, 1972) (`ALG-104`).
- D. E. Knuth, J. H. Morris & V. R. Pratt, Fast Pattern Matching in Strings (SIAM Journal on Computing, 1977) (`ALG-105`).
- R. M. Karp & M. O. Rabin, Efficient Randomized Pattern-Matching Algorithms (IBM Journal of Research and Development, 1987) (`ALG-105`).
- D. Gusfield, Algorithms on Strings, Trees, and Sequences (Cambridge University Press, 1997) (`ALG-105`).
- R. Bayer & E. McCreight, Organization and Maintenance of Large Ordered Indexes (Acta Informatica, 1972) (`ALG-106`).
- D. Comer, The Ubiquitous B-Tree (ACM Computing Surveys, 1979) (`ALG-106`).
- G. Graefe, Modern B-Tree Techniques (Foundations and Trends in Databases, 2011) (`ALG-106`).
- P. O'Neil, E. Cheng, D. Gawlick & E. O'Neil, The Log-Structured Merge-Tree (Acta Informatica, 1996) (`ALG-107`).
- B. H. Bloom, Space/Time Trade-offs in Hash Coding with Allowable Errors (Communications of the ACM, 1970) (`ALG-107`).
- F. Chang et al., Bigtable: A Distributed Storage System for Structured Data (OSDI, 2006) (`ALG-107`).
- C. Mohan, D. Haderle, B. Lindsay, H. Pirahesh & P. Schwarz, ARIES: A Transaction Recovery Method Supporting Fine-Granularity Locking and Partial Rollbacks (ACM TODS, 1992) (`ALG-108`).
- J. Gray & A. Reuter, Transaction Processing: Concepts and Techniques (Morgan Kaufmann, 1993) (`ALG-108`).
- P. A. Bernstein, V. Hadzilacos & N. Goodman, Concurrency Control and Recovery in Database Systems (Addison-Wesley, 1987) (`ALG-108`).
- H. Berenson, P. Bernstein, J. Gray, J. Melton, E. O'Neil & P. O'Neil, A Critique of ANSI SQL Isolation Levels (SIGMOD, 1995) (`ALG-109`).
- M. J. Cahill, U. Röhm & A. D. Fekete, Serializable Isolation for Snapshot Databases (SIGMOD, 2008) (`ALG-109`).
- P. A. Bernstein, V. Hadzilacos & N. Goodman, Concurrency Control and Recovery in Database Systems (Addison-Wesley, 1987) (`ALG-109`).
- M. Shapiro, N. Preguiça, C. Baquero & M. Zawirski, Conflict-Free Replicated Data Types (SSS, 2011) (`ALG-110`).
- M. Shapiro, N. Preguiça, C. Baquero & M. Zawirski, A Comprehensive Study of Convergent and Commutative Replicated Data Types (INRIA TR 7506, 2011) (`ALG-110`).
- P. R. Johnson & R. Thomas, The Maintenance of Duplicate Databases (RFC 677, IETF, 1975) (`ALG-110`).
- L. Lamport, Time, Clocks, and the Ordering of Events in a Distributed System (Communications of the ACM, 1978) (`ALG-111`).
- C. J. Fidge, Timestamps in Message-Passing Systems That Preserve the Partial Ordering (Australian Computer Science Communications, 1988) (`ALG-111`).
- F. Mattern, Virtual Time and Global States of Distributed Systems (Parallel and Distributed Algorithms, 1989) (`ALG-111`).
- K. M. Chandy & L. Lamport, Distributed Snapshots: Determining Global States of Distributed Systems (ACM TOCS, 1985) (`ALG-112`).
- L. Lamport, Time, Clocks, and the Ordering of Events in a Distributed System (Communications of the ACM, 1978) (`ALG-112`).
- A. Kshemkalyani & M. Singhal, Distributed Computing: Principles, Algorithms, and Systems (Cambridge University Press, 2008) (`ALG-112`).
- J. N. Gray, Notes on Data Base Operating Systems (Operating Systems: An Advanced Course, 1978) (`ALG-113`).
- H. Garcia-Molina & K. Salem, Sagas (SIGMOD, 1987) (`ALG-113`).
- P. A. Bernstein, V. Hadzilacos & N. Goodman, Concurrency Control and Recovery in Database Systems (Addison-Wesley, 1987) (`ALG-113`).
- A. Waterman & K. Asanović (eds.), The RISC-V Instruction Set Manual, Volume I: Unprivileged ISA (RISC-V International) (`ALG-114`).
- D. A. Patterson & J. L. Hennessy, Computer Organization and Design RISC-V Edition (Morgan Kaufmann, 2017) (`ALG-114`).
- RISC-V International, ISA Specifications and Opcode Tables (riscv.org/technical/specifications) (`ALG-114`).
- System V Application Binary Interface — ELF64 Specification (Tool Interface Standard) (`ALG-115`).
- J. R. Levine, Linkers and Loaders (Morgan Kaufmann, 1999) (`ALG-115`).
- W. R. Stevens & S. A. Rago, Advanced Programming in the UNIX Environment (Addison-Wesley) (`ALG-115`).
- A. J. Smith, Cache Memories (ACM Computing Surveys, 1982) (`ALG-116`).
- J. L. Hennessy & D. A. Patterson, Computer Architecture: A Quantitative Approach (Morgan Kaufmann) (`ALG-116`).
- D. A. Patterson & J. L. Hennessy, Computer Organization and Design (Morgan Kaufmann) (`ALG-116`).
- J. E. Smith, A Study of Branch Prediction Strategies (ISCA, 1981) (`ALG-117`).
- T.-Y. Yeh & Y. N. Patt, Alternative Implementations of Two-Level Adaptive Branch Training (ISCA, 1992) (`ALG-117`).
- S. McFarling, Combining Branch Predictors (WRL Technical Note TN-36, 1993) (`ALG-117`).
- K. Thompson, Programming Techniques: Regular Expression Search Algorithm (Communications of the ACM, 1968) (`ALG-118`).
- R. Cox, Regular Expression Matching Can Be Simple And Fast (2007) (`ALG-118`).
- M. O. Rabin & D. Scott, Finite Automata and Their Decision Problems (IBM Journal of Research and Development, 1959) (`ALG-118`).
- N. D. Matsakis, Salsa: Incremental Computation Framework for Rust (salsa-rs) (`ALG-119`).
- A. Gupta, I. S. Mumick & V. S. Subrahmanian, Maintaining Views Incrementally (SIGMOD, 1993) (`ALG-119`).
- T. Reps & T. Teitelbaum, The Synthesizer Generator (Springer, 1989) (`ALG-119`).
- L. Lamport, How to Make a Multiprocessor Computer That Correctly Executes Multiprocess Programs (IEEE Transactions on Computers, 1979) (`ALG-120`).
- P. Sewell, S. Sarkar, S. Owens, F. Z. Nardelli & M. O. Myreen, x86-TSO: A Rigorous and Usable Programmer's Model for x86 Multiprocessors (Communications of the ACM, 2010) (`ALG-120`).
- J. Alglave, L. Maranget & M. Tautschnig, Herding Cats: Modelling, Simulation, Testing, and Data Mining for Weak Memory (ACM TOPLAS, 2014) (`ALG-120`).
- B. H. Bloom, Space/Time Trade-offs in Hash Coding with Allowable Errors (Communications of the ACM, 1970) (`ALG-121`).
- B. Fan, D. G. Andersen, M. Kaminsky & M. D. Mitzenmacher, Cuckoo Filter: Practically Better Than Bloom (CoNEXT, 2014) (`ALG-121`).
- A. Broder & M. Mitzenmacher, Network Applications of Bloom Filters: A Survey (Internet Mathematics, 2004) (`ALG-121`).
- R. Peon & H. Ruellan, HPACK: Header Compression for HTTP/2 (RFC 7541, IETF, 2015) (`ALG-122`).
- M. Belshe, R. Peon & M. Thomson, Hypertext Transfer Protocol Version 2 (HTTP/2) (RFC 7540, IETF, 2015) (`ALG-122`).
- A. Demers, S. Keshav & S. Shenker, Analysis and Simulation of a Fair Queueing Algorithm (SIGCOMM, 1989) (`ALG-123`).
- A. K. Parekh & R. G. Gallager, A Generalized Processor Sharing Approach to Flow Control in Integrated Services Networks (IEEE/ACM Transactions on Networking, 1993) (`ALG-123`).
- J. Heinanen & R. Guerin, A Single Rate Three Color Marker (RFC 2697, IETF, 1999) (`ALG-123`).
- E. Rescorla, The Transport Layer Security (TLS) Protocol Version 1.3 (RFC 8446, IETF, 2018) (`ALG-124`).
- H. Krawczyk & P. Eronen, HMAC-based Extract-and-Expand Key Derivation Function (HKDF) (RFC 5869, IETF, 2010) (`ALG-124`).
- NIST, FIPS 180-4: Secure Hash Standard (SHS) (2015) (`ALG-124`).
- A. Shamir, How to Share a Secret (Communications of the ACM, 1979) (`ALG-125`).
- P. Feldman, A Practical Scheme for Non-interactive Verifiable Secret Sharing (FOCS, 1987) (`ALG-125`).
- G. R. Blakley, Safeguarding Cryptographic Keys (AFIPS National Computer Conference, 1979) (`ALG-125`).
- J. L. Bentley, Multidimensional Binary Search Trees Used for Associative Searching (Communications of the ACM, 1975) (`ALG-126`).
- J. H. Friedman, J. L. Bentley & R. A. Finkel, An Algorithm for Finding Best Matches in Logarithmic Expected Time (ACM TOMS, 1977) (`ALG-126`).
- S. M. Omohundro, Five Balltree Construction Algorithms (ICSI Technical Report TR-89-063, 1989) (`ALG-126`).
- I. M. Sobol, On the Distribution of Points in a Cube and the Approximate Evaluation of Integrals (USSR Computational Mathematics and Mathematical Physics, 1967) (`ALG-127`).
- P. Boyle, M. Broadie & P. Glasserman, Monte Carlo Methods for Security Pricing (Journal of Economic Dynamics and Control, 1997) (`ALG-127`).
- P. Glasserman, Monte Carlo Methods in Financial Engineering (Springer, 2003) (`ALG-127`).
- J. Crank & P. Nicolson, A Practical Method for Numerical Evaluation of Solutions of Partial Differential Equations of the Heat-Conduction Type (Proceedings of the Cambridge Philosophical Society, 1947) (`ALG-128`).
- R. L. Burden & J. D. Faires, Numerical Analysis (Cengage) (`ALG-128`).
- W. H. Press, S. A. Teukolsky, W. T. Vetterling & B. P. Flannery, Numerical Recipes (Cambridge University Press) (`ALG-128`).
- J. H. Davenport, Y. Siret & E. Tournier, Computer Algebra: Systems and Algorithms for Algebraic Computation (Academic Press, 1993) (`ALG-129`).
- D. E. Knuth, The Art of Computer Programming, Volume 2: Seminumerical Algorithms (Addison-Wesley) (`ALG-129`).
- S. Wolfram, The Mathematica Book (Cambridge University Press) (`ALG-129`).
- D. Weininger, SMILES, a Chemical Language and Information System. 1. Introduction to Methodology and Encoding Rules (Journal of Chemical Information and Computer Sciences, 1988) (`ALG-130`).
- D. Rogers & M. Hahn, Extended-Connectivity Fingerprints (Journal of Chemical Information and Modeling, 2010) (`ALG-130`).
- J. Gasteiger (ed.), Handbook of Chemoinformatics (Wiley-VCH, 2003) (`ALG-130`).
- W. M. Fitch, Toward Defining the Course of Evolution: Minimum Change for a Specific Tree Topology (Systematic Zoology, 1971) (`ALG-131`).
- J. Felsenstein, Inferring Phylogenies (Sinauer Associates, 2004) (`ALG-131`).
- P. H. A. Sneath & R. R. Sokal, Numerical Taxonomy (W. H. Freeman, 1973) (`ALG-131`).
- L. Harris, Trading and Exchanges: Market Microstructure for Practitioners (Oxford University Press, 2003) (`ALG-132`).
- B. Biais, L. Glosten & C. Spatt, Market Microstructure: A Survey of Microfoundations, Empirical Results, and Policy Implications (Journal of Financial Markets, 2005) (`ALG-132`).
- R. Cont, S. Stoikov & R. Talreja, A Stochastic Model for Order Book Dynamics (Operations Research, 2010) (`ALG-132`).
- J. C. Hull, Options, Futures, and Other Derivatives (Pearson) (`ALG-133`).
- P. Glasserman, Monte Carlo Methods in Financial Engineering (Springer, 2003) (`ALG-133`).
- A. B. Owen, Monte Carlo Theory, Methods and Examples (open textbook, 2013) (`ALG-133`).
- L. Breiman, J. H. Friedman, R. A. Olshen & C. J. Stone, Classification and Regression Trees (Wadsworth, 1984) (`ALG-134`).
- L. Breiman, Random Forests (Machine Learning, 2001) (`ALG-134`).
- T. Hastie, R. Tibshirani & J. Friedman, The Elements of Statistical Learning (Springer) (`ALG-134`).
- D. W. Hosmer, S. Lemeshow & R. X. Sturdivant, Applied Logistic Regression (Wiley) (`ALG-135`).
- C. M. Bishop, Pattern Recognition and Machine Learning (Springer, 2006) (`ALG-135`).
- T. Fawcett, An Introduction to ROC Analysis (Pattern Recognition Letters, 2006) (`ALG-135`).
- I. T. Jolliffe, Principal Component Analysis (Springer, 2002) (`ALG-136`).
- G. H. Golub & C. F. Van Loan, Matrix Computations (Johns Hopkins University Press, 2013) (`ALG-136`).
- C. M. Bishop, Pattern Recognition and Machine Learning (Springer, 2006) (`ALG-136`).
- R. S. Sutton & A. G. Barto, Reinforcement Learning: An Introduction (MIT Press, 2nd ed., 2018) (`ALG-137`).
- R. Bellman, Dynamic Programming (Princeton University Press, 1957) (`ALG-137`).
- C. J. C. H. Watkins & P. Dayan, Q-learning (Machine Learning, 1992) (`ALG-137`).
- A. P. Dempster, N. M. Laird & D. B. Rubin, Maximum Likelihood from Incomplete Data via the EM Algorithm (Journal of the Royal Statistical Society B, 1977) (`ALG-138`).
- C. M. Bishop, Pattern Recognition and Machine Learning, Ch. 9 (Springer, 2006) (`ALG-138`).
- K. P. Murphy, Machine Learning: A Probabilistic Perspective (MIT Press, 2012) (`ALG-138`).
- M. Held & R. M. Karp, A Dynamic Programming Approach to Sequencing Problems (Journal of the Society for Industrial and Applied Mathematics, 1962) (`ALG-139`).
- G. A. Croes, A Method for Solving Traveling-Salesman Problems (Operations Research, 1958) (`ALG-139`).
- D. L. Applegate, R. E. Bixby, V. Chvátal & W. J. Cook, The Traveling Salesman Problem: A Computational Study (Princeton University Press, 2006) (`ALG-139`).
- J. L. Bentley & T. A. Ottmann, Algorithms for Reporting and Counting Geometric Intersections (IEEE Transactions on Computers, 1979) (`ALG-140`).
- M. de Berg, O. Cheong, M. van Kreveld & M. Overmars, Computational Geometry: Algorithms and Applications (Springer) (`ALG-140`).
- T. H. Cormen, C. E. Leiserson, R. L. Rivest & C. Stein, Introduction to Algorithms, Ch. 33 (MIT Press) (`ALG-140`).

## Verification Toolkit

- [Miri](https://github.com/rust-lang/miri) — undefined-behavior detector for `unsafe` code.
- [Loom](https://docs.rs/loom/latest/loom/) — exhaustive concurrency/atomic interleaving checker.
- [Proptest Book](https://proptest-rs.github.io/proptest/intro.html) — property-based testing with shrinking.
- [Cargo Fuzz Book](https://rust-fuzz.github.io/book/) — coverage-guided fuzzing (`libFuzzer`).
- [trybuild](https://docs.rs/trybuild/latest/trybuild/) — compile-fail tests for typestates & proc-macros.
- [Criterion.rs](https://bheisler.github.io/criterion.rs/book/) — statistical benchmarking.
