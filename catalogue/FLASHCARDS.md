# 300-Project Catalogue — Flashcards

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
| ALG-41 HyperLogLog & Flajolet-Martin Cardinality Sketches — core idea | Estimate distinct stream cardinality in fixed memory with HyperLogLog registers, linear-counting small-range correction and sketch merges. |
| ALG-42 Count-Min Sketch & Misra-Gries Heavy Hitters — core idea | Combine a Count-Min point-query sketch with Misra-Gries k-counter heavy-hitter summaries for streaming frequency estimation. |
| ALG-43 Cuckoo Hashing & Hopscotch Hashing — core idea | Implement two high-load open-addressing maps: Cuckoo hashing with two choices and eviction chains, and Hopscotch hashing with bounded neighborhoods. |
| ALG-44 Wavelet Tree & Range Quantile Index — core idea | Build a wavelet matrix supporting O(log sigma) rank, k-th smallest in a subarray, count <= x and range quantile queries. |
| ALG-45 MinHash & SimHash Near-Duplicate Detection — core idea | Estimate Jaccard similarity with MinHash signatures and detect near-duplicates with 64-bit SimHash and a banded candidate index. |
| ALG-46 t-digest & Reservoir Sampling Quantile Sketches — core idea | Implement deterministic reservoir sampling and a t-digest-style centroid sketch with scale-aware merging and quantile queries. |
| ALG-47 Dinic & Push-Relabel Max Flow — core idea | Solve maximum s-t flow with Dinic level graphs and push-relabel with height labels, excess tracking and residual min-cut extraction. |
| ALG-48 Min-Cost Max-Flow (Successive Shortest Paths) — core idea | Send maximum flow at minimum cost using successive shortest augmenting paths with negative-cost support via SPFA. |
| ALG-49 Link-Cut Tree & Heavy-Light Decomposition — core idea | Support tree path queries with static Heavy-Light Decomposition and dynamic forest paths with a splay-based Link-Cut Tree. |
| ALG-50 Dominator Tree & Lengauer-Tarjan — core idea | Compute immediate dominators in directed flow graphs and dominance frontiers using iterative Cooper-Harvey-Kennedy refinement. |
| ALG-51 Gale-Shapley Stable Matching & Deferred Acceptance — core idea | Compute proposer-optimal and receiver-optimal stable matchings with the deferred-acceptance algorithm and verify absence of blocking pairs. |
| ALG-52 Simulated Annealing & Genetic Algorithm Metaheuristics — core idea | Implement deterministic seeded simulated annealing and a binary genetic algorithm for combinatorial and bit-vector optimization. |
| ALG-53 Suffix Automaton & Eertree Palindromic Tree — core idea | Build a suffix automaton for substring indexing and an eertree for online distinct-palindrome enumeration. |
| ALG-54 Rope, Piece Table & Gap Buffer Text Editors — core idea | Implement three classic text-editor buffers: a binary rope, a piece table over original/added buffers and a movable-gap buffer. |
| ALG-55 Graph-Coloring Register Allocator — core idea | Build interference graphs from live intervals and allocate K registers with Chaitin-Briggs simplify/select graph coloring. |
| ALG-56 Arithmetic Coder & rANS Entropy Coding — core idea | Implement static-model arithmetic coding and byte-renormalized order-0 rANS with a shared 12-bit frequency model. |
| ALG-57 Merkle DAG & Content-Addressed Storage — core idea | Implement SHA-256, content-addressed blocks, chunk deduplication, Merkle DAG construction and recursive verification. |
| ALG-58 Raft Leader Election & Log Replication — core idea | Simulate Raft terms, randomized election timeouts, RequestVote, AppendEntries log matching and majority commit in one deterministic process. |
| ALG-59 Black-Scholes-Merton Pricing & Greeks — core idea | Price European calls and puts with continuous dividend yield and compute analytic Delta, Gamma, Vega, Theta and Rho. |
| ALG-60 Binomial & Trinomial American Option Pricing — core idea | Price American options with CRR binomial and Boyle trinomial trees and recover implied volatility with a deterministic bisection solver. |
| ALG-61 Yield Curve Bootstrapping & Nelson-Siegel-Svensson — core idea | Bootstrap a discount curve from deposits and par swaps, compute forward rates, and fit Nelson-Siegel-Svensson parameters to yields. |
| ALG-62 Markowitz Mean-Variance Optimization & Risk Parity — core idea | Solve minimum-variance and maximum-Sharpe portfolios with analytic and long-only projected-gradient methods, plus equal-risk-contribution parity. |
| ALG-63 Value-at-Risk, Expected Shortfall & GARCH Volatility — core idea | Compute historical and parametric VaR/ES, EWMA volatility and fit/forecast a GARCH(1,1) model with deterministic grid likelihood search. |
| ALG-64 Almgren-Chriss Optimal Execution — core idea | Optimize trade schedules under temporary/permanent market impact with a risk-aversion tradeoff between expected cost and execution variance. |
| ALG-65 Barnes-Hut N-Body & Velocity Verlet — core idea | Simulate gravitational N-body systems with velocity Verlet integration and Barnes-Hut octree force approximation. |
| ALG-66 Lennard-Jones Molecular Dynamics & Thermostats — core idea | Simulate Lennard-Jones particles with Velocity Verlet, periodic minimum-image boundaries and Berendsen/rescale thermostats. |
| ALG-67 Ising Model Metropolis & Wolff Cluster Monte Carlo — core idea | Simulate the 2D Ising model with Metropolis single-spin updates and Wolff cluster flips, measuring energy and magnetization. |
| ALG-68 Lattice Boltzmann D2Q9 Fluid Solver — core idea | Solve 2D incompressible flow with the D2Q9 lattice Boltzmann method using BGK collision and periodic streaming. |
| ALG-69 Split-Step Fourier Schrödinger & Spectral Solvers — core idea | Propagate 1D quantum wavepackets with FFT split-step Fourier methods and a radix-2 FFT implementation. |
| ALG-70 Quantum Statevector Circuit Simulator — core idea | Simulate pure quantum circuits with a statevector: single-qubit gates, rotations, CNOT/CZ/swap, probabilities and seeded measurement collapse. |
| ALG-71 Conjugate Gradient & GMRES Krylov Solvers — core idea | Solve sparse SPD systems with Jacobi-preconditioned CG and general systems with restarted GMRES using Arnoldi and Givens rotations. |
| ALG-72 QR Algorithm & Jacobi Eigensolver — core idea | Compute symmetric eigenpairs with cyclic Jacobi rotations and shifted QR iterations, plus power and inverse iteration. |
| ALG-73 Number-Theoretic Transform & Polynomial Arithmetic — core idea | Implement NTT modulo 998244353 for fast polynomial multiplication, evaluation, division/remainder and series inversion. |
| ALG-74 Pollard's Rho & Pollard's p-1 Factorization — core idea | Factor 64-bit integers with deterministic Miller-Rabin, Pollard-Brent rho, Pollard p-1 and complete recursive factorization. |
| ALG-75 Convex Hull, Rotating Calipers & Polygon Clipping — core idea | Compute convex hulls with Andrew monotone chain, diameters/width with rotating calipers, and clip polygons with Sutherland-Hodgman. |
| ALG-76 Aberth-Ehrlich Polynomial Root Finder — core idea | Find all complex roots of a polynomial simultaneously with Aberth-Ehrlich iteration, Cauchy bounds and Horner evaluation. |
| ALG-77 BPE, Unigram & WordPiece Tokenizers — core idea | Implement byte-pair-encoding merge training, WordPiece greedy longest-match with continuations, and Unigram Viterbi segmentation. |
| ALG-78 Word2Vec Skip-Gram & Negative Sampling — core idea | Train deterministic skip-gram word embeddings with negative sampling, unigram^0.75 noise distribution and cosine nearest neighbors. |
| ALG-79 Gaussian Process Regression & Kernel Ridge — core idea | Implement RBF and Matérn-3/2 kernels, Cholesky solves, kernel ridge prediction, GP posterior mean/variance and log marginal likelihood. |
| ALG-80 Apriori & FP-Growth Frequent Itemsets — core idea | Mine frequent itemsets with Apriori candidate generation and FP-Growth over FP-trees, plus confidence/lift association rule metrics. |
| ALG-81 R-Tree & Hilbert Curve Spatial Indexing — core idea | Implement Hilbert curve coordinate mapping and a bounding-box tree with insert, rectangle intersection queries and nearest-neighbor search. |
| ALG-82 Spectral Clustering & Laplacian Eigenmaps — core idea | Cluster data via spectral embedding: RBF/kNN affinity, symmetric normalized Laplacian, eigen-decomposition and k-means. |
| ALG-83 scrypt Memory-Hard KDF & PBKDF2-HMAC — core idea | Implement SHA-256, HMAC-SHA256, PBKDF2-HMAC-SHA256 and scrypt ROMix/BlockMix/Salsa20-8 against RFC 7914 vectors. |
| ALG-84 Pedersen Commitments & Schnorr Proofs — core idea | Implement toy-field Pedersen commitments and Fiat-Shamir Schnorr signatures with completeness, soundness and forgery checks. |
| ALG-85 Fountain Codes (LT) & Erasure Coding — core idea | Encode data into XORed LT fountain symbols with robust-soliton degrees and recover it with a belief-propagation peeling decoder. |
| ALG-86 CUBIC Congestion Control & CoDel AQM — core idea | Implement CUBIC window growth with TCP-friendly estimation and CoDel controlled-delay AQM dropping. |
| ALG-87 Kademlia DHT Routing & RPC — core idea | Simulate a Kademlia DHT with XOR-distance IDs, k-buckets, iterative FIND_NODE/FIND_VALUE lookups and STORE replication. |
| ALG-88 Sparse Merkle Tree & Membership Proofs — core idea | Maintain a fixed-depth sparse Merkle tree with deterministic 256-bit digests, inclusion/non-inclusion proofs and tamper verification. |
| ALG-89 BVH with Surface Area Heuristic & Ray Traversal — core idea | Build a bounding-volume hierarchy with binned SAH splits and trace rays through triangles with slab tests and Möller-Trumbore intersection. |
| ALG-90 Perlin/Simplex Noise & Poisson-Disk Sampling — core idea | Generate deterministic Perlin and simplex 2D gradient noise with fBm, and sample well-spaced points with Bridson Poisson-disk sampling. |
| ALG-91 YIN Pitch Detection & Phase Vocoder — core idea | Estimate fundamental frequency with YIN difference functions and time-stretch audio with an STFT phase vocoder. |
| ALG-92 ICP & RANSAC Point-Cloud Registration — core idea | Align 2D point clouds with iterative closest point and estimate rigid transforms via closed-form rotation, plus robust RANSAC line fitting. |
| ALG-93 De Bruijn Graph Genome Assembler — core idea | Assemble sequencing reads via k-mer counting, de Bruijn graph construction and unitig/contig compaction. |
| ALG-94 Neighbor-Joining & UPGMA Phylogenetics — core idea | Reconstruct phylogenetic trees with UPGMA and Saitou-Nei neighbor-joining, including branch lengths and Newick output. |
| ALG-95 Treap, Splay Tree & Persistent Segment Tree — core idea | Implement randomized treaps, bottom-up splay trees, and fully persistent segment trees with versioned point updates. |
| ALG-96 CDCL SAT Solver with Watched Literals — core idea | Solve CNF formulas with two-watched-literal propagation, 1-UIP conflict analysis, clause learning and backjumping. |
| ALG-97 Buddy & Slab Memory Allocators — core idea | Implement a power-of-two buddy allocator with splitting/coalescing and a size-class slab allocator with free lists. |
| ALG-98 LRU-K, CLOCK & ARC Cache Replacement — core idea | Compare classic and adaptive cache eviction policies: LRU-K, CLOCK second chance and ARC adaptive replacement. |
| ALG-99 LQR & Model Predictive Control — core idea | Design discrete-time LQR controllers via Riccati iteration and receding-horizon MPC with unconstrained and box-constrained projected-gradient solvers. |
| ALG-100 Job-Shop Scheduling with Branch-and-Bound — core idea | Model job-shop instances, verify schedules and find optimal makespans with branch-and-bound over Giffler-Thompson active schedules. |
| ALG-101 Tarjan SCC, Bridges & Articulation Points — core idea | Compute strongly connected components in directed graphs with Tarjan's lowlink DFS and find bridges and articulation points in undirected graphs. |
| ALG-102 Disjoint-Set Union, Kruskal & Prim MSTs — core idea | Implement union-find with path compression and union by size, then compute minimum spanning trees with Kruskal's edge-sorting algorithm and Prim's priority-queue expansion. |
| ALG-103 Bellman-Ford & Floyd-Warshall Negative Cycles — core idea | Find single-source shortest paths with negative-cycle detection using Bellman-Ford, and all-pairs shortest paths with negative-cycle flags using Floyd-Warshall. |
| ALG-104 2-SAT via Implication Graph & SCCs — core idea | Solve 2-CNF satisfiability by building the implication graph, running SCC decomposition, detecting contradictions, and extracting a satisfying assignment. |
| ALG-105 KMP, Z-Algorithm & Rabin-Karp Search — core idea | Implement linear-time pattern matching with the KMP prefix function, the Z-algorithm, and rolling-hash Rabin-Karp, reporting all match positions. |
| ALG-106 B+ Tree Page Index & Range Scans — core idea | Implement a configurable-order B+ tree with sorted linked leaf pages for range scans, recursive internal splits, root splits, and point lookups. |
| ALG-107 LSM-Tree Engine with WAL & Compaction — core idea | Build a log-structured merge tree with a mutable memtable, sorted string tables, bloom filters, tombstones, and compaction. |
| ALG-108 ARIES Write-Ahead-Log Crash Recovery — core idea | Simulate ARIES-style analysis, redo, and undo over a write-ahead log with page LSNs, committed and loser transactions, and compensation log records. |
| ALG-109 MVCC Snapshot Isolation & Serializability — core idea | Implement a multi-version key-value store with snapshot reads, optimistic write-conflict checks, read-set validation, and commit-time serializability checks. |
| ALG-110 State-Based CRDTs: Counters, LWW & OR-Set — core idea | Implement state-based CRDTs — G-Counter, PN-Counter, LWW-Register, and OR-Set — with deterministic merge operations that converge under arbitrary message reordering. |
| ALG-111 Vector Clocks & Causal Broadcast — core idea | Track logical time with vector clocks, compare events for happened-before and concurrency, and deliver messages in a causal broadcast simulation with deferred buffering. |
| ALG-112 Chandy-Lamport Distributed Snapshot — core idea | Simulate a FIFO-channel distributed system and capture a consistent global snapshot with the Chandy-Lamport marker algorithm. |
| ALG-113 Two-Phase Commit & Saga Coordinator — core idea | Simulate a two-phase commit coordinator collecting participant votes and deciding commit/abort, and a saga coordinator executing compensating actions on failure. |
| ALG-114 RV32I RISC-V Instruction-Set Emulator — core idea | Fetch, decode, and execute RV32I instructions — arithmetic, branches, jumps, loads, and stores — with little-endian memory and register x0 hardwired to zero. |
| ALG-115 ELF64 Parser & Static Relocation Linker — core idea | Parse ELF64 headers, program headers, and section headers safely, then resolve symbols and apply relocations to produce a linked static image. |
| ALG-116 Set-Associative Cache Hierarchy Simulator — core idea | Simulate set-associative caches with LRU replacement, hit/miss accounting, and a two-level hierarchy with AMAT computation. |
| ALG-117 Bimodal & Gshare Branch Predictor Simulator — core idea | Simulate bimodal and gshare branch predictors with saturating two-bit counters and compare their accuracy on branch traces. |
| ALG-118 Thompson NFA Regular Expression Engine — core idea | Compile regular expressions (literals, '.', '*', '+', '?', concatenation, '|', and groups) into Thompson NFAs and simulate matching by state-set transitions. |
| ALG-119 Salsa-Style Incremental Query Engine — core idea | Build a memoized query engine where input changes mark dependent queries dirty and recomputation happens lazily only when requested. |
| ALG-120 TSO Memory-Model Litmus Simulator — core idea | Explore outcomes of small litmus programs under Total Store Order and sequential consistency using store buffers, including store buffering and message passing tests. |
| ALG-121 Bloom & Cuckoo Filters — core idea | Implement Bloom filters with double hashing and mergeable bit vectors, plus Cuckoo filters with fingerprint buckets, relocations, membership, and deletion. |
| ALG-122 HPACK Header Compression (RFC 7541) — core idea | Implement HPACK prefix-integer coding, static and dynamic header tables, indexed and literal header representations, and header block decoding. |
| ALG-123 Token Bucket Policing & WFQ Scheduler — core idea | Implement token-bucket traffic policing with burst capacity and refill rate, and a weighted fair queueing packet scheduler using finish tags. |
| ALG-124 TLS 1.3 Key Schedule over HKDF-SHA256 — core idea | Implement SHA-256, HMAC, HKDF extract/expand, TLS 1.3 Derive-Secret and HKDF-Expand-Label, and the handshake/master/traffic secret schedule. |
| ALG-125 Shamir Secret Sharing & Feldman VSS — core idea | Split secrets with Shamir threshold sharing over the Mersenne prime 2^61-1 and verify shares with Feldman polynomial commitments. |
| ALG-126 KD-Tree & Ball-Tree Nearest Neighbors — core idea | Build balanced KD-trees with nearest-neighbor and orthogonal range queries, plus ball trees with bounding-sphere pruning for metric nearest-neighbor search. |
| ALG-127 Sobol Quasi-Monte Carlo & Variance Reduction — core idea | Generate low-discrepancy 2D Sobol sequences using Gray-code direction numbers and compare quasi-Monte Carlo, antithetic, and control-variate integration. |
| ALG-128 Crank-Nicolson Heat Equation Solver — core idea | Solve the 1D heat equation with Crank-Nicolson time stepping, assembling tridiagonal systems and solving them with the Thomas algorithm. |
| ALG-129 Exact Rationals & Symbolic Differentiation — core idea | Implement exact rational arithmetic with normalization and a symbolic expression type with simplification, formal differentiation, and rational evaluation. |
| ALG-130 SMILES Parser & Morgan Fingerprints — core idea | Parse a practical subset of SMILES strings into molecular graphs and compute Morgan/ECFP-style circular fingerprints. |
| ALG-131 Fitch Parsimony & Bootstrap Phylogenetics — core idea | Score rooted phylogenetic trees with Fitch parsimony, compute split sets, and evaluate clade support with bootstrap site resampling. |
| ALG-132 Price-Time Limit Order Book Matching Engine — core idea | Implement a price-time-priority limit order book supporting limit and market orders, partial fills, cancellations, best bid/ask quotes, and trade printing. |
| ALG-133 Monte Carlo Options with Antithetic & Control Variates — core idea | Price European call options with Black-Scholes, plain Monte Carlo, antithetic variates, and stock-price control variates, reporting estimate and standard error. |
| ALG-134 CART Decision Trees & Random Forests — core idea | Train CART classification trees with Gini impurity and minimum-leaf-constrained threshold splits, then build bootstrap and feature-bagged random forests with majority voting. |
| ALG-135 Logistic/Softmax Regression & Classification Metrics — core idea | Fit binary logistic regression and multiclass softmax regression by gradient descent with L2 regularization, and compute accuracy, log loss, ROC AUC, and confusion matrices. |
| ALG-136 PCA & Whitening via Jacobi Eigendecomposition — core idea | Compute principal components from a mean-centered covariance matrix with Jacobi rotations, project and reconstruct data, and produce whitened features. |
| ALG-137 Value Iteration, Q-Learning & SARSA — core idea | Solve deterministic gridworld MDPs with value iteration and tabular Q-learning/SARSA, evaluating greedy policies and comparing them to shortest paths. |
| ALG-138 Gaussian Mixture Models with Expectation-Maximization — core idea | Fit diagonal-covariance Gaussian mixture models with the EM algorithm, compute per-component responsibilities, predict cluster assignments, and evaluate log-likelihood. |
| ALG-139 Held-Karp TSP & 2-Opt Local Search — core idea | Solve small TSP instances exactly with Held-Karp dynamic programming, construct nearest-neighbor tours, and improve tours with 2-opt reversals. |
| ALG-140 Sweep-Line Segment Intersection Reporting — core idea | Detect general segment intersections with a robust orientation predicate and report all orthogonal horizontal/vertical intersections with a sweep line and active interval structure. |
