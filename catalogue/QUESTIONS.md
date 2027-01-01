# 300-Project Catalogue — Active Recall Q&A Bank

Use this bank to drill the core systems, language, and algorithmic concepts across all 9 tiers and 140 Hall of Fame algorithms of the Master Catalogue. Format matches `interview/QUESTIONS.md` so it works directly with `tools/quiz_cli --deck catalogue/QUESTIONS.md`.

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

<details><summary>How does the ALG-41 project — HyperLogLog & Flajolet-Martin Cardinality Sketches — work, and what does it implement?</summary>
Estimate distinct stream cardinality in fixed memory with HyperLogLog registers, linear-counting small-range correction and sketch merges. Implements HyperLogLog(p) with 2^p u8 registers, a deterministic FNV-1a hash with avalanche finalizer, leading-zero rank updates, alpha correction, linear counting for small cardinalities, and register-wise merge.
</details>

<details><summary>How does the ALG-42 project — Count-Min Sketch & Misra-Gries Heavy Hitters — work, and what does it implement?</summary>
Combine a Count-Min point-query sketch with Misra-Gries k-counter heavy-hitter summaries for streaming frequency estimation. CountMinSketch stores width x depth counters with seeded splitmix hashes for conservative point estimates; MisraGries maintains at most k-1 weighted candidates with global decrement steps and lower-bound queries.
</details>

<details><summary>How does the ALG-43 project — Cuckoo Hashing & Hopscotch Hashing — work, and what does it implement?</summary>
Implement two high-load open-addressing maps: Cuckoo hashing with two choices and eviction chains, and Hopscotch hashing with bounded neighborhoods. CuckooMap indexes with two splitmix-derived hash functions and a randomized eviction walk with rehash on cycles; HopscotchMap keeps entries within 32 slots of home by relocating items into free slots and growing at 70% load.
</details>

<details><summary>How does the ALG-44 project — Wavelet Tree & Range Quantile Index — work, and what does it implement?</summary>
Build a wavelet matrix supporting O(log sigma) rank, k-th smallest in a subarray, count <= x and range quantile queries. WaveletMatrix::build records prefix-zero counts per bit level and zero-partition midpoints; rank, kth and count_less walk the levels using zero-prefix ranks.
</details>

<details><summary>How does the ALG-45 project — MinHash & SimHash Near-Duplicate Detection — work, and what does it implement?</summary>
Estimate Jaccard similarity with MinHash signatures and detect near-duplicates with 64-bit SimHash and a banded candidate index. minhash_signature computes deterministic min-hash per seed over sorted features; simhash_weighted votes bits with signed weights; SimHashIndex uses bands to return candidate IDs filtered by Hamming distance.
</details>

<details><summary>How does the ALG-46 project — t-digest & Reservoir Sampling Quantile Sketches — work, and what does it implement?</summary>
Implement deterministic reservoir sampling and a t-digest-style centroid sketch with scale-aware merging and quantile queries. ReservoirSampler uses Algorithm R with a seeded LCG; TDigest buffers points, compresses centroids with a 4q(1-q)/compression weight limit and answers quantiles by interpolating centroid midpoints.
</details>

<details><summary>How does the ALG-47 project — Dinic & Push-Relabel Max Flow — work, and what does it implement?</summary>
Solve maximum s-t flow with Dinic level graphs and push-relabel with height labels, excess tracking and residual min-cut extraction. FlowNetwork stores paired forward/reverse edges with flow fields; max_flow_dinic builds level graphs and runs blocking-flow DFS; max_flow_push_relabel initializes height and excess, discharges active vertices and relabels; min_cut_reachable BFSes residual edges.
</details>

<details><summary>How does the ALG-48 project — Min-Cost Max-Flow (Successive Shortest Paths) — work, and what does it implement?</summary>
Send maximum flow at minimum cost using successive shortest augmenting paths with negative-cost support via SPFA. MinCostFlow keeps residual capacities and costs in paired edges; min_cost_max_flow repeatedly finds shortest s-t paths by SPFA, augments bottleneck capacity and accumulates cost until no path remains.
</details>

<details><summary>How does the ALG-49 project — Link-Cut Tree & Heavy-Light Decomposition — work, and what does it implement?</summary>
Support tree path queries with static Heavy-Light Decomposition and dynamic forest paths with a splay-based Link-Cut Tree. Hld precomputes parent/depth/subtree sizes/heavy child/chain heads/positions for O(log n) path sum/max and LCA; LinkCutTree uses access/splay/makeroot/link/cut with lazy reversal and sum aggregates.
</details>

<details><summary>How does the ALG-50 project — Dominator Tree & Lengauer-Tarjan — work, and what does it implement?</summary>
Compute immediate dominators in directed flow graphs and dominance frontiers using iterative Cooper-Harvey-Kennedy refinement. DominatorTree::new runs DFS for reverse postorder, then iterates idom updates via intersect until fixed point; dominates/dominators walk idom chains and dominance_frontier applies the standard runner algorithm.
</details>

<details><summary>How does the ALG-51 project — Gale-Shapley Stable Matching & Deferred Acceptance — work, and what does it implement?</summary>
Compute proposer-optimal and receiver-optimal stable matchings with the deferred-acceptance algorithm and verify absence of blocking pairs. gale_shapley maintains free proposers, receiver preference ranks and tentative matches with eviction; receiver_optimal swaps market sides then inverts; is_stable checks ranks for every blocking pair.
</details>

<details><summary>How does the ALG-52 project — Simulated Annealing & Genetic Algorithm Metaheuristics — work, and what does it implement?</summary>
Implement deterministic seeded simulated annealing and a binary genetic algorithm for combinatorial and bit-vector optimization. Rng is a splitmix-backed LCG; simulated_annealing uses swap moves and geometric cooling; genetic_algorithm evolves bitstrings with tournament selection, one-point crossover, mutation, and elitism.
</details>

<details><summary>How does the ALG-53 project — Suffix Automaton & Eertree Palindromic Tree — work, and what does it implement?</summary>
Build a suffix automaton for substring indexing and an eertree for online distinct-palindrome enumeration. SuffixAutomaton stores transitions, suffix links, lengths and occurrence counts for online construction and substring queries; PalindromicTree maintains two roots and suffix links to count distinct palindromes on append.
</details>

<details><summary>How does the ALG-54 project — Rope, Piece Table & Gap Buffer Text Editors — work, and what does it implement?</summary>
Implement three classic text-editor buffers: a binary rope, a piece table over original/added buffers and a movable-gap buffer. Rope is a recursive binary tree with split/concat/insert/delete; PieceTable tracks slices of original and append-only added text; GapBuffer maintains a movable gap inside a byte vector with UTF-8 aware deletion.
</details>

<details><summary>How does the ALG-55 project — Graph-Coloring Register Allocator — work, and what does it implement?</summary>
Build interference graphs from live intervals and allocate K registers with Chaitin-Briggs simplify/select graph coloring. InterferenceGraph stores adjacency sets; build_interference_graph adds edges for overlapping live intervals; chaitin_briggs repeatedly removes low-degree nodes, spills max-degree nodes when needed, then selects lowest available colors.
</details>

<details><summary>How does the ALG-56 project — Arithmetic Coder & rANS Entropy Coding — work, and what does it implement?</summary>
Implement static-model arithmetic coding and byte-renormalized order-0 rANS with a shared 12-bit frequency model. Model::from_data builds 12-bit normalized frequencies and cumulative tables; arithmetic_encode/decode use classic low/high interval renormalization with pending bits; rans_encode iterates symbols in reverse with 32-bit state and 12-bit scale.
</details>

<details><summary>How does the ALG-57 project — Merkle DAG & Content-Addressed Storage — work, and what does it implement?</summary>
Implement SHA-256, content-addressed blocks, chunk deduplication, Merkle DAG construction and recursive verification. sha256 implements FIPS 180-4 compression; MerkleStore stores DagNode(data, children) keyed by SHA-256 digests, build_dag chunks and builds binary parent nodes, verify_and_read recomputes every digest.
</details>

<details><summary>How does the ALG-58 project — Raft Leader Election & Log Replication — work, and what does it implement?</summary>
Simulate Raft terms, randomized election timeouts, RequestVote, AppendEntries log matching and majority commit in one deterministic process. RaftCluster holds RaftNode state (term, voted_for, log, commit_index, role, timers, next/match indices); tick advances elections/heartbeats; replicate aligns logs and advances commit by majority; crash/recover model partitions.
</details>

<details><summary>How does the ALG-59 project — Black-Scholes-Merton Pricing & Greeks — work, and what does it implement?</summary>
Price European calls and puts with continuous dividend yield and compute analytic Delta, Gamma, Vega, Theta and Rho. BsmInput captures S,K,r,q,sigma,T; norm_cdf uses the A&S erf approximation; bsm_price and bsm_greeks implement closed-form formulas; put_call_parity_gap verifies parity.
</details>

<details><summary>How does the ALG-60 project — Binomial & Trinomial American Option Pricing — work, and what does it implement?</summary>
Price American options with CRR binomial and Boyle trinomial trees and recover implied volatility with a deterministic bisection solver. crr builds a recombining up/down tree with risk-neutral p and backward induction; trinomial_american uses u=exp(sigma*sqrt(2dt)) and log-drift-corrected probabilities; implied_volatility bisects on BSM price.
</details>

<details><summary>How does the ALG-61 project — Yield Curve Bootstrapping & Nelson-Siegel-Svensson — work, and what does it implement?</summary>
Bootstrap a discount curve from deposits and par swaps, compute forward rates, and fit Nelson-Siegel-Svensson parameters to yields. discount_factor interpolates log discount factors; bootstrap_curve pins intermediate coupon dates and solves swap pillars from par rates; Nss evaluates the four-factor curve and fit_nss minimizes squared error by coordinate descent.
</details>

<details><summary>How does the ALG-62 project — Markowitz Mean-Variance Optimization & Risk Parity — work, and what does it implement?</summary>
Solve minimum-variance and maximum-Sharpe portfolios with analytic and long-only projected-gradient methods, plus equal-risk-contribution parity. sample_covariance, global_min_variance and max_sharpe_weights use linear solves for unconstrained portfolios and projected gradient with simplex projection for long-only; risk_parity_weights iterates w_i proportional to 1/(Sigma w)_i.
</details>

<details><summary>How does the ALG-63 project — Value-at-Risk, Expected Shortfall & GARCH Volatility — work, and what does it implement?</summary>
Compute historical and parametric VaR/ES, EWMA volatility and fit/forecast a GARCH(1,1) model with deterministic grid likelihood search. historical_var_es sorts losses and averages the worst tail; parametric_var_es uses normal quantiles and tail expectation; ewma_variance recurses; garch_fit grid-searches alpha/beta with variance targeting and log-likelihood scoring.
</details>

<details><summary>How does the ALG-64 project — Almgren-Chriss Optimal Execution — work, and what does it implement?</summary>
Optimize trade schedules under temporary/permanent market impact with a risk-aversion tradeoff between expected cost and execution variance. kappa computes sqrt(lambda sigma^2/eta); optimal_holdings builds the closed-form sinh trajectory; optimal_trades differ holdings; expected_cost_variance computes temporary/permanent cost and risk; efficient_frontier sweeps lambdas.
</details>

<details><summary>How does the ALG-65 project — Barnes-Hut N-Body & Velocity Verlet — work, and what does it implement?</summary>
Simulate gravitational N-body systems with velocity Verlet integration and Barnes-Hut octree force approximation. Vec3/Body define particle state; Octree recursively inserts bodies and computes center-of-mass; direct_accelerations and barnes_hut_accelerations evaluate forces within opening angle theta; velocity_verlet_step performs kick-drift-kick integration.
</details>

<details><summary>How does the ALG-66 project — Lennard-Jones Molecular Dynamics & Thermostats — work, and what does it implement?</summary>
Simulate Lennard-Jones particles with Velocity Verlet, periodic minimum-image boundaries and Berendsen/rescale thermostats. lj_potential and lj_force evaluate the pair potential and radial force; forces_with_box uses minimum-image displacements; velocity_verlet_step integrates with optional wrapping; berendsen_thermostat and rescale_to_temperature control kinetic temperature.
</details>

<details><summary>How does the ALG-67 project — Ising Model Metropolis & Wolff Cluster Monte Carlo — work, and what does it implement?</summary>
Simulate the 2D Ising model with Metropolis single-spin updates and Wolff cluster flips, measuring energy and magnetization. Ising stores spins on an n x n torus with energy counting right/down bonds; metropolis_sweep flips spins according to deltaE and Boltzmann acceptance; wolff_step grows a same-spin cluster with probability 1-exp(-2 beta J) and flips it.
</details>

<details><summary>How does the ALG-68 project — Lattice Boltzmann D2Q9 Fluid Solver — work, and what does it implement?</summary>
Solve 2D incompressible flow with the D2Q9 lattice Boltzmann method using BGK collision and periodic streaming. Lbm stores f[i][dir] with D2Q9 weights/directions; equilibrium computes the quadratic Maxwellian; macroscopic recovers density and velocity; step collides toward equilibrium with relaxation omega and streams periodically.
</details>

<details><summary>How does the ALG-69 project — Split-Step Fourier Schrödinger & Spectral Solvers — work, and what does it implement?</summary>
Propagate 1D quantum wavepackets with FFT split-step Fourier methods and a radix-2 FFT implementation. Complex and fft implement radix-2 Cooley-Tukey transforms; step applies half potential phases, FFT, kinetic phase exp(-i k^2 dt/2), inverse FFT, half potential; propagate loops steps; diagnostic helpers compute norm/position/variance.
</details>

<details><summary>How does the ALG-70 project — Quantum Statevector Circuit Simulator — work, and what does it implement?</summary>
Simulate pure quantum circuits with a statevector: single-qubit gates, rotations, CNOT/CZ/swap, probabilities and seeded measurement collapse. C defines complex arithmetic; QuantumCircuit stores 2^n amplitudes; apply_1q updates paired amplitudes; cnot/cz/swap operate on masked basis states; measure computes qubit marginals, samples and renormalizes.
</details>

<details><summary>How does the ALG-71 project — Conjugate Gradient & GMRES Krylov Solvers — work, and what does it implement?</summary>
Solve sparse SPD systems with Jacobi-preconditioned CG and general systems with restarted GMRES using Arnoldi and Givens rotations. SparseMatrix stores adjacency rows with mul/diagonal; conjugate_gradient implements PCG; gmres restarts Arnoldi with modified Gram-Schmidt, applies Givens rotations to the Hessenberg least-squares problem and updates x.
</details>

<details><summary>How does the ALG-72 project — QR Algorithm & Jacobi Eigensolver — work, and what does it implement?</summary>
Compute symmetric eigenpairs with cyclic Jacobi rotations and shifted QR iterations, plus power and inverse iteration. jacobi_eigen_symmetric rotates off-diagonal entries to zero and updates eigenvectors; qr_decompose uses modified Gram-Schmidt and qr_eigenvalues applies shifted QR; power_iteration and inverse_iteration solve shifted systems.
</details>

<details><summary>How does the ALG-73 project — Number-Theoretic Transform & Polynomial Arithmetic — work, and what does it implement?</summary>
Implement NTT modulo 998244353 for fast polynomial multiplication, evaluation, division/remainder and series inversion. ntt performs iterative Cooley-Tukey butterflies with primitive root 3 modulo 998244353; poly_mul pads to power of two; poly_divmod does long division with modular inverses; poly_inv_series uses Newton doubling.
</details>

<details><summary>How does the ALG-74 project — Pollard's Rho & Pollard's p-1 Factorization — work, and what does it implement?</summary>
Factor 64-bit integers with deterministic Miller-Rabin, Pollard-Brent rho, Pollard p-1 and complete recursive factorization. is_prime uses deterministic 64-bit witness bases; pollard_rho implements Brent cycle detection with gcd batching; pollard_p_minus_one raises a to successive j; factorize recurses and sorts prime factors.
</details>

<details><summary>How does the ALG-75 project — Convex Hull, Rotating Calipers & Polygon Clipping — work, and what does it implement?</summary>
Compute convex hulls with Andrew monotone chain, diameters/width with rotating calipers, and clip polygons with Sutherland-Hodgman. convex_hull sorts/dedups points and builds lower/upper chains using orientation; polygon_diameter uses antipodal calipers; clip_polygon_sutherland_hodgman clips against each CCW edge and intersects segment boundaries.
</details>

<details><summary>How does the ALG-76 project — Aberth-Ehrlich Polynomial Root Finder — work, and what does it implement?</summary>
Find all complex roots of a polynomial simultaneously with Aberth-Ehrlich iteration, Cauchy bounds and Horner evaluation. Complex implements arithmetic/division; eval_poly and derivative_poly use Horner; aberth_ehrlich initializes roots on a Cauchy-bound circle and applies the Newton-like Aberth correction including pairwise repulsion terms.
</details>

<details><summary>How does the ALG-77 project — BPE, Unigram & WordPiece Tokenizers — work, and what does it implement?</summary>
Implement byte-pair-encoding merge training, WordPiece greedy longest-match with continuations, and Unigram Viterbi segmentation. train_bpe counts adjacent symbol pairs on whitespace words, merges the most frequent pair and records merge order; BpeTokenizer applies merges in order; WordPieceTokenizer greedily matches longest vocab pieces; UnigramModel segments by Viterbi over log probabilities.
</details>

<details><summary>How does the ALG-78 project — Word2Vec Skip-Gram & Negative Sampling — work, and what does it implement?</summary>
Train deterministic skip-gram word embeddings with negative sampling, unigram^0.75 noise distribution and cosine nearest neighbors. Word2Vec::train initializes input/output matrices, builds a unigram^0.75 CDF noise table, iterates sentence center-context pairs within a window, draws negative samples and updates embeddings with logistic gradients.
</details>

<details><summary>How does the ALG-79 project — Gaussian Process Regression & Kernel Ridge — work, and what does it implement?</summary>
Implement RBF and Matérn-3/2 kernels, Cholesky solves, kernel ridge prediction, GP posterior mean/variance and log marginal likelihood. Kernel::eval handles RBF and Matérn-3/2; cholesky/cholesky_solve implement factorization and triangular solves; GaussianProcess::fit solves (K+noise I) alpha = y; predict computes posterior mean and variance; KernelRidge adds lambda on the diagonal.
</details>

<details><summary>How does the ALG-80 project — Apriori & FP-Growth Frequent Itemsets — work, and what does it implement?</summary>
Mine frequent itemsets with Apriori candidate generation and FP-Growth over FP-trees, plus confidence/lift association rule metrics. apriori joins frequent k-itemsets, counts support and prunes by threshold; build_fp_tree sorts items by frequency and stores prefix counts, mine_fp recursively projects conditional pattern bases; rule_confidence_lift computes metrics directly.
</details>

<details><summary>How does the ALG-81 project — R-Tree & Hilbert Curve Spatial Indexing — work, and what does it implement?</summary>
Implement Hilbert curve coordinate mapping and a bounding-box tree with insert, rectangle intersection queries and nearest-neighbor search. xy2d/d2xy implement Hilbert rotation recursion; Rect provides area/union/intersection/distance; RTree stores leaf buckets and internal children with bounding boxes, splitting leaves by spread along the wider axis and recursing on minimal enlargement.
</details>

<details><summary>How does the ALG-82 project — Spectral Clustering & Laplacian Eigenmaps — work, and what does it implement?</summary>
Cluster data via spectral embedding: RBF/kNN affinity, symmetric normalized Laplacian, eigen-decomposition and k-means. rbf_affinity/knn_affinity build similarity matrices; normalized_laplacian forms I - D^-1/2 W D^-1/2; eigen_symmetric uses Jacobi rotations; spectral_embedding takes row-normalized smallest eigenvectors; kmeans uses farthest-point initialization and Lloyd updates.
</details>

<details><summary>How does the ALG-83 project — scrypt Memory-Hard KDF & PBKDF2-HMAC — work, and what does it implement?</summary>
Implement SHA-256, HMAC-SHA256, PBKDF2-HMAC-SHA256 and scrypt ROMix/BlockMix/Salsa20-8 against RFC 7914 vectors. sha256 implements FIPS 180-4; hmac_sha256 pads keys to 64 bytes; pbkdf2_hmac_sha256 iterates HMAC blocks; salsa20_8_core, block_mix and romix implement scrypt; scrypt derives p*128*r blocks via PBKDF2 and applies ROMix per lane.
</details>

<details><summary>How does the ALG-84 project — Pedersen Commitments & Schnorr Proofs — work, and what does it implement?</summary>
Implement toy-field Pedersen commitments and Fiat-Shamir Schnorr signatures with completeness, soundness and forgery checks. Uses subgroup order-11 generator arithmetic mod 23 as a pedagogical field; pedersen_commit computes g^m h^r; schnorr_keypair/sign/verify implement deterministic nonce hashing, challenge and verification equations using modular exponentiation.
</details>

<details><summary>How does the ALG-85 project — Fountain Codes (LT) & Erasure Coding — work, and what does it implement?</summary>
Encode data into XORed LT fountain symbols with robust-soliton degrees and recover it with a belief-propagation peeling decoder. sample_degree samples a robust soliton degree distribution; source_indices deterministically picks source blocks from a seed; lt_encode XORs selected blocks; lt_decode maintains equation sets and peels singleton equations while propagating XORs.
</details>

<details><summary>How does the ALG-86 project — CUBIC Congestion Control & CoDel AQM — work, and what does it implement?</summary>
Implement CUBIC window growth with TCP-friendly estimation and CoDel controlled-delay AQM dropping. Cubic tracks cwnd, w_max, k, beta and w_est; on_loss reduces cwnd by beta and recomputes k; on_ack takes max of cubic and Reno-friendly estimates; CoDel tracks first_above_time and schedules drops at interval/sqrt(count).
</details>

<details><summary>How does the ALG-87 project — Kademlia DHT Routing & RPC — work, and what does it implement?</summary>
Simulate a Kademlia DHT with XOR-distance IDs, k-buckets, iterative FIND_NODE/FIND_VALUE lookups and STORE replication. KadNode keeps 64 k-buckets indexed by leading zeros of XOR distance and a local key-value store; KadNetwork runs iterative lookups over alpha closest unqueried peers; store replicates to k closest nodes; get performs FIND_VALUE.
</details>

<details><summary>How does the ALG-88 project — Sparse Merkle Tree & Membership Proofs — work, and what does it implement?</summary>
Maintain a fixed-depth sparse Merkle tree with deterministic 256-bit digests, inclusion/non-inclusion proofs and tamper verification. SparseMerkleTree caches node hashes by (level,prefix), precomputes zero hashes for empty subtrees, updates the path to root and produces sibling arrays; verify_proof folds leaf-to-root using key bits.
</details>

<details><summary>How does the ALG-89 project — BVH with Surface Area Heuristic & Ray Traversal — work, and what does it implement?</summary>
Build a bounding-volume hierarchy with binned SAH splits and trace rays through triangles with slab tests and Möller-Trumbore intersection. Vec3/Ray/Aabb/Triangle primitives support intersection; Bvh::build_node computes binned SAH splits over centroid axes (or median strategy); trace_node visits nearer child first and tracks closest hit.
</details>

<details><summary>How does the ALG-90 project — Perlin/Simplex Noise & Poisson-Disk Sampling — work, and what does it implement?</summary>
Generate deterministic Perlin and simplex 2D gradient noise with fBm, and sample well-spaced points with Bridson Poisson-disk sampling. Noise2D builds a seeded permutation table and evaluates Perlin noise via fade/lerp/grad2, simplex noise via skew/unskew triangle contributions, and fBm octave summation; poisson_disk uses an active list and background grid with annulus candidates.
</details>

<details><summary>How does the ALG-91 project — YIN Pitch Detection & Phase Vocoder — work, and what does it implement?</summary>
Estimate fundamental frequency with YIN difference functions and time-stretch audio with an STFT phase vocoder. yin_pitch_detection computes difference, CMNDF, threshold selection and parabolic lag refinement; phase_vocoder_time_stretch uses Hann windows, local radix-2 FFT, phase deviation propagation and normalized overlap-add.
</details>

<details><summary>How does the ALG-92 project — ICP & RANSAC Point-Cloud Registration — work, and what does it implement?</summary>
Align 2D point clouds with iterative closest point and estimate rigid transforms via closed-form rotation, plus robust RANSAC line fitting. Rigid2D stores cos/sin/translation with apply/compose; estimate_rigid_2d computes centroid-aligned cross/dot sums to recover rotation; icp_2d alternates nearest matching and transform updates; ransac_line samples seeded point pairs and counts inliers.
</details>

<details><summary>How does the ALG-93 project — De Bruijn Graph Genome Assembler — work, and what does it implement?</summary>
Assemble sequencing reads via k-mer counting, de Bruijn graph construction and unitig/contig compaction. kmer_counts/de_bruijn_graph build k-mer spectra; assemble_contigs builds edge multiplicities, walks unitig boundaries and cycles marking used edges, and emits contigs; kmer_coverage measures assembled spectrum coverage.
</details>

<details><summary>How does the ALG-94 project — Neighbor-Joining & UPGMA Phylogenetics — work, and what does it implement?</summary>
Reconstruct phylogenetic trees with UPGMA and Saitou-Nei neighbor-joining, including branch lengths and Newick output. PhyloTree stores named leaves and internal children with edge lengths; upgma merges closest clusters with weighted-average distances; neighbor_joining computes Q matrices, branch lengths and reduced distance matrices; newick serializes the tree.
</details>

<details><summary>How does the ALG-95 project — Treap, Splay Tree & Persistent Segment Tree — work, and what does it implement?</summary>
Implement randomized treaps, bottom-up splay trees, and fully persistent segment trees with versioned point updates. Treap uses deterministic splitmix priorities and split/merge; SplayTree performs bottom-up rotations and tracks rotation counts; PersistentSegTree path-copies nodes during updates and queries historical roots without mutation.
</details>

<details><summary>How does the ALG-96 project — CDCL SAT Solver with Watched Literals — work, and what does it implement?</summary>
Solve CNF formulas with two-watched-literal propagation, 1-UIP conflict analysis, clause learning and backjumping. Solver stores clauses with watched literals, assignment/level/reason arrays and a trail; propagate scans false-literal watch lists; analyze derives 1-UIP clauses; learned clauses are added and the solver backtracks before asserting them.
</details>

<details><summary>How does the ALG-97 project — Buddy & Slab Memory Allocators — work, and what does it implement?</summary>
Implement a power-of-two buddy allocator with splitting/coalescing and a size-class slab allocator with free lists. BuddyAllocator keeps free BTreeSets per order, splits larger blocks on allocate and merges buddies on free; SlabAllocator maps sizes to classes, allocates slabs of slots on demand and tracks live allocations with encoded handles.
</details>

<details><summary>How does the ALG-98 project — LRU-K, CLOCK & ARC Cache Replacement — work, and what does it implement?</summary>
Compare classic and adaptive cache eviction policies: LRU-K, CLOCK second chance and ARC adaptive replacement. LruKCache stores k-th access histories and evicts by k-th recency; ClockCache scans slots with reference bits clearing on first pass; ArcCache maintains T1/T2 resident and B1/B2 ghost queues with target p adapted on ghost hits.
</details>

<details><summary>How does the ALG-99 project — LQR & Model Predictive Control — work, and what does it implement?</summary>
Design discrete-time LQR controllers via Riccati iteration and receding-horizon MPC with unconstrained and box-constrained projected-gradient solvers. Matrix helpers support multiplication/inversion; dlqr iterates the discrete Riccati equation and returns P and K; finite_horizon_gain runs backward recursion; mpc_control rolls out a constant finite-horizon gain; mpc_control_constrained optimizes control sequences via adjoint gradients and projection.
</details>

<details><summary>How does the ALG-100 project — Job-Shop Scheduling with Branch-and-Bound — work, and what does it implement?</summary>
Model job-shop instances, verify schedules and find optimal makespans with branch-and-bound over Giffler-Thompson active schedules. JobShop stores jobs as ordered (machine,duration) operations with verification and makespan checks; Solver recursively enumerates active schedules from the earliest-completion conflict set and prunes with job/machine remaining-work lower bounds.
</details>

<details><summary>How does the ALG-101 project — Tarjan SCC, Bridges & Articulation Points — work, and what does it implement?</summary>
Compute strongly connected components in directed graphs with Tarjan's lowlink DFS and find bridges and articulation points in undirected graphs. TarjanScc runs one DFS per root over adjacency lists, pushing vertices onto an active stack and popping an SCC whenever low[v] == disc[v]. BridgesAndArticulationPoints performs DFS from each unvisited vertex, skipping the parent edge exactly once; a tree edge is a bridge when low[v] > disc[u], and u is an articulation point when a non-root child satisfies low[v] >= disc[u] or the root has two or more DFS children.
</details>

<details><summary>How does the ALG-102 project — Disjoint-Set Union, Kruskal & Prim MSTs — work, and what does it implement?</summary>
Implement union-find with path compression and union by size, then compute minimum spanning trees with Kruskal's edge-sorting algorithm and Prim's priority-queue expansion. Dsu stores parent and size arrays with find performing path compression and union attaching the smaller tree; components tracks the current component count. Kruskal sorts edges by weight, unions endpoints, and accepts edges whose endpoints were in different components, returning None for disconnected graphs. Prim grows a tree from vertex 0 using a BinaryHeap frontier with stale-edge skipping.
</details>

<details><summary>How does the ALG-103 project — Bellman-Ford & Floyd-Warshall Negative Cycles — work, and what does it implement?</summary>
Find single-source shortest paths with negative-cycle detection using Bellman-Ford, and all-pairs shortest paths with negative-cycle flags using Floyd-Warshall. BellmanFord returns None when any vertex reachable from the source relaxes on the V-th pass; distances use i64 INF with guarded additions. FloydWarshall fills a distance matrix from edges (diagonal 0), minimizes through intermediate vertices k, and returns (dist, has_negative_cycle) where a negative diagonal entry signals a negative cycle.
</details>

<details><summary>How does the ALG-104 project — 2-SAT via Implication Graph & SCCs — work, and what does it implement?</summary>
Solve 2-CNF satisfiability by building the implication graph, running SCC decomposition, detecting contradictions, and extracting a satisfying assignment. solve_2sat maps variable v to literal indices 2*v (false) and 2*v+1 (true) and adds edges not-a->b and not-b->a for each clause (a or b). Kosaraju computes finishing order and SCC ids on the reversed graph; if a variable and its negation share an SCC it returns None, otherwise the assignment chooses truth from SCC ordering. satisfies checks each clause against the assignment.
</details>

<details><summary>How does the ALG-105 project — KMP, Z-Algorithm & Rabin-Karp Search — work, and what does it implement?</summary>
Implement linear-time pattern matching with the KMP prefix function, the Z-algorithm, and rolling-hash Rabin-Karp, reporting all match positions. kmp_prefix computes the longest proper border for each prefix; kmp_search scans text while falling back via the prefix table on mismatch. z_function maintains a Z-box [l, r] to copy values and extend matches; rabin_karp_search computes a polynomial rolling hash over bytes and verifies each hash hit with a direct slice comparison.
</details>

<details><summary>How does the ALG-106 project — B+ Tree Page Index & Range Scans — work, and what does it implement?</summary>
Implement a configurable-order B+ tree with sorted linked leaf pages for range scans, recursive internal splits, root splits, and point lookups. BPlusTree stores internal and leaf nodes in a Vec arena; internal nodes hold sorted keys and child indices, while leaves hold sorted key-value pairs plus a next pointer. Point lookup descends via partition_point; insertion splits overfull leaves and propagates a promoted separator upward recursively, creating a new root when the old root splits. range finds the leaf for start and walks next pointers to the end bound.
</details>

<details><summary>How does the ALG-107 project — LSM-Tree Engine with WAL & Compaction — work, and what does it implement?</summary>
Build a log-structured merge tree with a mutable memtable, sorted string tables, bloom filters, tombstones, and compaction. LsmEngine buffers puts/deletes in a BTreeMap memtable plus a WAL Vector; when the memtable reaches its limit it flushes to an SsTable with a BloomFilter. Reads probe the memtable then SSTables from newest to oldest, using bloom filters to skip tables and honoring Option<i64> tombstones. Compaction merges runs into a new SsTable keeping the latest value per key.
</details>

<details><summary>How does the ALG-108 project — ARIES Write-Ahead-Log Crash Recovery — work, and what does it implement?</summary>
Simulate ARIES-style analysis, redo, and undo over a write-ahead log with page LSNs, committed and loser transactions, and compensation log records. recover scans the log to identify committed transactions and losers, redoes updates whose page_lsn is behind the log record (including CLRs), then undoes loser records in reverse LSN order, appending CLRs whose undo_next chains skip already-undone updates. simulate builds pages from initial values, appends updates/commits, flushes some pages, and returns resulting pages, log, and committed transaction ids.
</details>

<details><summary>How does the ALG-109 project — MVCC Snapshot Isolation & Serializability — work, and what does it implement?</summary>
Implement a multi-version key-value store with snapshot reads, optimistic write-conflict checks, read-set validation, and commit-time serializability checks. SerializableMvcc stores per-key version chains tagged with commit sequence numbers and keeps active transactions with begin sequence, write sets, and read sets. Reads return the latest version <= the transaction snapshot; writes buffer in the transaction; commit validates read and write sets against newer commits before appending versions.
</details>

<details><summary>How does the ALG-110 project — State-Based CRDTs: Counters, LWW & OR-Set — work, and what does it implement?</summary>
Implement state-based CRDTs — G-Counter, PN-Counter, LWW-Register, and OR-Set — with deterministic merge operations that converge under arbitrary message reordering. GCounter tracks per-replica counts and merges by component-wise max. PnCounter combines positive and negative GCounters for signed totals. LwwRegister compares (ts, replica) lexicographically on merge. OrSet tracks unique add tags and tombstones, merging by set union/intersection so observed removals win only for the elements and tags they observed.
</details>

<details><summary>How does the ALG-111 project — Vector Clocks & Causal Broadcast — work, and what does it implement?</summary>
Track logical time with vector clocks, compare events for happened-before and concurrency, and deliver messages in a causal broadcast simulation with deferred buffering. VectorClock stores one u64 per process with tick incrementing a slot, merge taking component-wise max, happens_before requiring <= on all and < on at least one, and concurrent meaning neither direction holds. CausalBroadcast holds per-receiver delivered clocks and pending queues; undeliverable messages are buffered until dependencies arrive, and topological_sort_causal orders events by vector-clock dominance.
</details>

<details><summary>How does the ALG-112 project — Chandy-Lamport Distributed Snapshot — work, and what does it implement?</summary>
Simulate a FIFO-channel distributed system and capture a consistent global snapshot with the Chandy-Lamport marker algorithm. SnapshotSim maintains per-process state values, FIFO channels, recorded per-channel message logs, and snapshot state. initiate_snapshot marks the initiator's local state and sends Marker events on outgoing channels; on receiving the first marker a process records local state, marks the incoming channel empty, and sends markers out; subsequent markers close that channel's recording.
</details>

<details><summary>How does the ALG-113 project — Two-Phase Commit & Saga Coordinator — work, and what does it implement?</summary>
Simulate a two-phase commit coordinator collecting participant votes and deciding commit/abort, and a saga coordinator executing compensating actions on failure. TwoPhaseCommit drives participants through Prepare, Vote, and Commit/Abort events; run collects votes and only commits when every participant votes yes, leaving all participants uniformly committed or aborted. SagaStep holds forward and compensating actions; run_saga executes steps in order and, on the first failing step, runs compensations for completed steps in reverse order.
</details>

<details><summary>How does the ALG-114 project — RV32I RISC-V Instruction-Set Emulator — work, and what does it implement?</summary>
Fetch, decode, and execute RV32I instructions — arithmetic, branches, jumps, loads, and stores — with little-endian memory and register x0 hardwired to zero. Rv32i holds 32 registers, a PC, and byte-addressable memory. step fetches the instruction at PC, decodes opcode/funct3/funct7/rd/rs1/rs2 fields, sign-extends I/S/B/J immediates, executes the operation against registers and memory, enforces x0 == 0, and advances or redirects PC. Loads and stores access little-endian 32-bit words; unsupported encodings return errors.
</details>

<details><summary>How does the ALG-115 project — ELF64 Parser & Static Relocation Linker — work, and what does it implement?</summary>
Parse ELF64 headers, program headers, and section headers safely, then resolve symbols and apply relocations to produce a linked static image. parse_elf64 validates magic, class, endianness, and table bounds before decoding header, program, and section headers from raw bytes. link_objects lays out object sections starting at a base address, builds a global symbol table, checks duplicate definitions, and applies Abs64/PcRel32 relocations against resolved symbol addresses, returning a LinkedImage.
</details>

<details><summary>How does the ALG-116 project — Set-Associative Cache Hierarchy Simulator — work, and what does it implement?</summary>
Simulate set-associative caches with LRU replacement, hit/miss accounting, and a two-level hierarchy with AMAT computation. CacheLevel splits addresses into tag, set index, and offset based on its config, maintains lines per set, and updates LRU timestamps on access. CacheHierarchy accesses L1 first, consults L2 on miss, updates per-level hit/miss counters, and computes AMAT from hit rates and configured latencies; access_many returns total accesses for throughput loops.
</details>

<details><summary>How does the ALG-117 project — Bimodal & Gshare Branch Predictor Simulator — work, and what does it implement?</summary>
Simulate bimodal and gshare branch predictors with saturating two-bit counters and compare their accuracy on branch traces. BimodalPredictor indexes a table of 2-bit counters by low PC bits, predicting taken when the counter's high bit is set and updating saturating counters. GSharePredictor XORs PC bits with the global history register before indexing and shifts actual outcomes into history. record runs predict then update and tracks correct/taken statistics for accuracy; compare_predictors contrasts both on one trace.
</details>

<details><summary>How does the ALG-118 project — Thompson NFA Regular Expression Engine — work, and what does it implement?</summary>
Compile regular expressions (literals, '.', '*', '+', '?', concatenation, '|', and groups) into Thompson NFAs and simulate matching by state-set transitions. Regex stores NFA states with epsilon transitions built by a recursive-descent parser for alternation, concatenation, repetition, and atoms. is_match simulates the NFA by computing epsilon closures of the active state set per input character; full_match requires acceptance only after consuming all input.
</details>

<details><summary>How does the ALG-119 project — Salsa-Style Incremental Query Engine — work, and what does it implement?</summary>
Build a memoized query engine where input changes mark dependent queries dirty and recomputation happens lazily only when requested. IncrementalEngine stores input values, memo entries with value/version/dependencies, and a dirty set. set_input updates a value, bumps revision, and marks dependent memos dirty transitively; memoize recomputes only when missing or dirty, records dependency keys, increments the query version, and clears dirty status; cached/version_of expose current state.
</details>

<details><summary>How does the ALG-120 project — TSO Memory-Model Litmus Simulator — work, and what does it implement?</summary>
Explore outcomes of small litmus programs under Total Store Order and sequential consistency using store buffers, including store buffering and message passing tests. explore_outcomes searches all interleavings of per-thread operations under either sequential consistency (writes immediately visible) or TSO (each thread buffers writes and reads forward from its newest buffered write before shared memory). State deduplication via visited-state sets enumerates reachable read-value vectors; helper functions construct store-buffering and message-passing litmus programs.
</details>

<details><summary>How does the ALG-121 project — Bloom & Cuckoo Filters — work, and what does it implement?</summary>
Implement Bloom filters with double hashing and mergeable bit vectors, plus Cuckoo filters with fingerprint buckets, relocations, membership, and deletion. BloomFilter derives multiple probe indices from a 64-bit mix of the key and sets/checks bits in a Vec<u64>; merge ORs bit arrays of equal size. CuckooFilter stores fixed-size buckets of short fingerprints; insert computes two candidate buckets and relocates existing fingerprints via kick-out loops up to a limit, while contains/remove probe both buckets.
</details>

<details><summary>How does the ALG-122 project — HPACK Header Compression (RFC 7541) — work, and what does it implement?</summary>
Implement HPACK prefix-integer coding, static and dynamic header tables, indexed and literal header representations, and header block decoding. encode_int/decode_int implement HPACK variable-length prefix integers with continuation octets. HpackContext holds a VecDeque dynamic table with size accounting and eviction; lookup indexes static then dynamic tables. encode_headers emits indexed or literal representations with incremental indexing where useful; decode_headers parses representations, updates the dynamic table, and returns the header list.
</details>

<details><summary>How does the ALG-123 project — Token Bucket Policing & WFQ Scheduler — work, and what does it implement?</summary>
Implement token-bucket traffic policing with burst capacity and refill rate, and a weighted fair queueing packet scheduler using finish tags. TokenBucket refills tokens proportional to elapsed time up to capacity and admits a packet only when enough tokens exist, deducting on success. WfqScheduler maintains per-flow queues and weights, computes each packet's finish tag = max(virtual_time, last_finish) + size/weight, and dequeues the packet with the smallest finish tag while updating virtual time.
</details>

<details><summary>How does the ALG-124 project — TLS 1.3 Key Schedule over HKDF-SHA256 — work, and what does it implement?</summary>
Implement SHA-256, HMAC, HKDF extract/expand, TLS 1.3 Derive-Secret and HKDF-Expand-Label, and the handshake/master/traffic secret schedule. sha256 and hmac_sha256 implement the primitives; hkdf_extract and hkdf_expand follow RFC 5869. hkdf_expand_label constructs the TLS 1.3 HkdfLabel structure (length, 'tls13 ' prefix, context) and derive_secret uses the transcript hash. Tls13KeySchedule derives handshake/master secrets, derives traffic secrets with labels, and extracts 16-byte keys and 12-byte IVs.
</details>

<details><summary>How does the ALG-125 project — Shamir Secret Sharing & Feldman VSS — work, and what does it implement?</summary>
Split secrets with Shamir threshold sharing over the Mersenne prime 2^61-1 and verify shares with Feldman polynomial commitments. evaluate_polynomial evaluates coefficients mod P using Horner's rule with u128 multiplication; split_secret generates a random polynomial with constant term equal to the secret and issues (x, f(x)) shares. combine_shares reconstructs f(0) via Lagrange interpolation at x=0 using modular inverses; feldman_commit produces g^a_i commitments and verify_share checks g^y against the commitment product.
</details>

<details><summary>How does the ALG-126 project — KD-Tree & Ball-Tree Nearest Neighbors — work, and what does it implement?</summary>
Build balanced KD-trees with nearest-neighbor and orthogonal range queries, plus ball trees with bounding-sphere pruning for metric nearest-neighbor search. KdTree recursively partitions points on a splitting axis at the median and stores bounding boxes for pruning. nearest does branch-and-bound: visit the near child first, then the far child only if the query's distance to the splitting plane or box is less than the best distance. range prunes nodes whose bounding boxes miss the query rectangle. BallTree stores centroid and radius and prunes subtrees when dist(query, center) - radius exceeds the best distance.
</details>

<details><summary>How does the ALG-127 project — Sobol Quasi-Monte Carlo & Variance Reduction — work, and what does it implement?</summary>
Generate low-discrepancy 2D Sobol sequences using Gray-code direction numbers and compare quasi-Monte Carlo, antithetic, and control-variate integration. sobol_point maps an index through Gray-code XOR of direction numbers to produce points in [0,1)^2; sobol_integrate averages f over the sequence. Lcg provides deterministic draws for plain Monte Carlo; antithetic_integrate pairs f(u) with f(1-u); control_variate_estimate computes the optimal regression coefficient to subtract correlation with a known-mean control variate.
</details>

<details><summary>How does the ALG-128 project — Crank-Nicolson Heat Equation Solver — work, and what does it implement?</summary>
Solve the 1D heat equation with Crank-Nicolson time stepping, assembling tridiagonal systems and solving them with the Thomas algorithm. thomas solves tridiagonal linear systems in O(n). Heat1D stores grid values, spacing, and diffusivity; step builds the Crank-Nicolson tridiagonal coefficients for interior nodes and solves for the next time level, applying Dirichlet boundary values at both ends. run advances multiple steps, while max_value and l2_norm expose diagnostics.
</details>

<details><summary>How does the ALG-129 project — Exact Rationals & Symbolic Differentiation — work, and what does it implement?</summary>
Implement exact rational arithmetic with normalization and a symbolic expression type with simplification, formal differentiation, and rational evaluation. Rational keeps reduced num/den with positive denominator and supports add/sub/mul/div/pow via gcd reduction. Expr represents constants, variables, sums, products, and powers; simplify applies constant folding and zero/one identities; diff applies sum, product, and power rules recursively; eval evaluates the expression under a rational assignment.
</details>

<details><summary>How does the ALG-130 project — SMILES Parser & Morgan Fingerprints — work, and what does it implement?</summary>
Parse a practical subset of SMILES strings into molecular graphs and compute Morgan/ECFP-style circular fingerprints. parse_smiles scans tokens for atoms (organic subset, bracket atoms), bonds (-, =, #), branches, and ring closures, maintaining a current atom and pending ring slots to build Molecule { atoms, bonds }. morgan_fingerprint iteratively hashes atom invariants combined with sorted neighbor hashes per radius, folding the hashes into a bit vector of u64 words; fingerprint_popcount counts set bits.
</details>

<details><summary>How does the ALG-131 project — Fitch Parsimony & Bootstrap Phylogenetics — work, and what does it implement?</summary>
Score rooted phylogenetic trees with Fitch parsimony, compute split sets, and evaluate clade support with bootstrap site resampling. Clade is a rooted binary tree of leaf labels. fitch_rec walks bottom-up returning a state set: intersecting child sets when they overlap, otherwise unioning them and adding one to the score. fitch_score returns the site score, parsimony_score sums over an alignment, fitch_split_sets extracts leaf bipartitions, and bootstrap_parsimony_scores resamples site columns with an LCG.
</details>

<details><summary>How does the ALG-132 project — Price-Time Limit Order Book Matching Engine — work, and what does it implement?</summary>
Implement a price-time-priority limit order book supporting limit and market orders, partial fills, cancellations, best bid/ask quotes, and trade printing. OrderBook keeps BTreeMap price levels for bids and asks, each holding a VecDeque of orders in time priority; best_bid/best_ask read level extremes. limit_order crosses the opposite side while prices match, printing trades at the resting order's price and partially filling orders before resting remaining quantity; market_order crosses any available price; cancel removes a resting order by id.
</details>

<details><summary>How does the ALG-133 project — Monte Carlo Options with Antithetic & Control Variates — work, and what does it implement?</summary>
Price European call options with Black-Scholes, plain Monte Carlo, antithetic variates, and stock-price control variates, reporting estimate and standard error. Lcg provides deterministic uniform and Box-Muller normal draws. black_scholes_call computes the analytic price via a normal CDF approximation. mc_call simulates discounted terminal payoffs and returns mean/standard error; mc_call_antithetic averages paired plus/minus z paths; mc_call_control_variate regresses out the terminal stock price against its known expectation and returns the adjusted mean/SE.
</details>

<details><summary>How does the ALG-134 project — CART Decision Trees & Random Forests — work, and what does it implement?</summary>
Train CART classification trees with Gini impurity and minimum-leaf-constrained threshold splits, then build bootstrap and feature-bagged random forests with majority voting. TreeNode is a Leaf or Split(feature, threshold, left, right). build sorts candidate thresholds per feature and picks the split maximizing Gini decrease subject to min_leaf on each side, recursing until max_depth or purity. RandomForest fits n_trees trees on bootstrap samples with a random subset of about sqrt(d) features using a seeded LCG for determinism, and predicts by majority vote.
</details>

<details><summary>How does the ALG-135 project — Logistic/Softmax Regression & Classification Metrics — work, and what does it implement?</summary>
Fit binary logistic regression and multiclass softmax regression by gradient descent with L2 regularization, and compute accuracy, log loss, ROC AUC, and confusion matrices. LogisticRegression stores weights and bias and fits via full-batch gradient descent on binary cross-entropy with L2 penalty; predict_proba applies the sigmoid. SoftmaxRegression stores per-class weight vectors and biases and fits with softmax cross-entropy gradients. Metrics include accuracy, clipped log_loss, pairwise ROC AUC with ties counted as 0.5, and a classes by classes confusion matrix.
</details>

<details><summary>How does the ALG-136 project — PCA & Whitening via Jacobi Eigendecomposition — work, and what does it implement?</summary>
Compute principal components from a mean-centered covariance matrix with Jacobi rotations, project and reconstruct data, and produce whitened features. Pca::fit computes the centered covariance matrix, runs cyclic Jacobi rotations on the symmetric matrix to obtain eigenvalues and eigenvectors sorted descending, and keeps the top n_components. transform projects centered rows onto components; inverse_transform reconstructs; whitened_transform divides component scores by sqrt(explained_variance); explained_variance_ratio normalizes by total variance.
</details>

<details><summary>How does the ALG-137 project — Value Iteration, Q-Learning & SARSA — work, and what does it implement?</summary>
Solve deterministic gridworld MDPs with value iteration and tabular Q-learning/SARSA, evaluating greedy policies and comparing them to shortest paths. GridWorld defines deterministic moves with walls, a goal state, -1 step reward, and gamma. value_iteration sweeps Bellman backups to convergence; best_policy greedily selects actions from values and greedy_rollout executes a policy; shortest_path_len provides a BFS baseline. q_learning updates toward r + gamma*max Q(s', .), while sarsa updates toward r + gamma*Q(s', a') using the next epsilon-greedy action with deterministic LCG exploration.
</details>

<details><summary>How does the ALG-138 project — Gaussian Mixture Models with Expectation-Maximization — work, and what does it implement?</summary>
Fit diagonal-covariance Gaussian mixture models with the EM algorithm, compute per-component responsibilities, predict cluster assignments, and evaluate log-likelihood. GaussianMixture stores mixing weights, component means, and diagonal variances. fit initializes means from spaced samples and global variances, then alternates E-step responsibilities computed in log space via log-sum-exp and M-step updates of weights, means, and variances with variance floors; empty components are re-seeded. predict returns the highest-responsibility component and log_likelihood sums marginal log densities.
</details>

<details><summary>How does the ALG-139 project — Held-Karp TSP & 2-Opt Local Search — work, and what does it implement?</summary>
Solve small TSP instances exactly with Held-Karp dynamic programming, construct nearest-neighbor tours, and improve tours with 2-opt reversals. held_karp uses bitmask DP over subsets of vertices excluding vertex 0, storing minimal path cost ending at j plus parent pointers, then closes the tour and reconstructs the cycle. tour_length computes cyclic distance. nearest_neighbor_tour greedily visits the closest unvisited city. two_opt repeatedly tests segment reversals and accepts improving moves until no negative delta remains, keeping vertex 0 fixed.
</details>

<details><summary>How does the ALG-140 project — Sweep-Line Segment Intersection Reporting — work, and what does it implement?</summary>
Detect general segment intersections with a robust orientation predicate and report all orthogonal horizontal/vertical intersections with a sweep line and active interval structure. segments_intersect uses orientation tests with epsilon tolerance and on-segment bounding checks to handle proper crossings, endpoint touches, and collinear overlap. orthogonal_intersections creates Add/Remove events for horizontal segments and Query events for verticals, sorts by x with Add before Query before Remove, maintains active horizontal y coordinates in a BTreeMap keyed by scaled y, and range-queries vertical spans; results are sorted and deduped.
</details>
