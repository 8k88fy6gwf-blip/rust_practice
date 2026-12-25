# Algorithms Hall of Fame — 40 Landmark Algorithms

Re-implement the 40 most influential algorithms in computing history—from Dijkstra and Timsort to Zstd, ChaCha20, SHA-256, FlashAttention, Paxos, Myers Diff, DLX, and SwissTable.

> **Grader quick commands:** `./catalogue/project_grader/pgrade list --tier alg` · `./catalogue/project_grader/pgrade init --tier alg` · `./catalogue/project_grader/pgrade grade --tier alg`

Back to [Master Catalogue Hub](../README.md) · [Hints](../HINTS.md) · [Exercises](../EXERCISES.md) · [References](../REFERENCES.md) · [Progress Tracker](../PROGRESS_TRACKER.md)

## Index

| Code | Project | Core Concepts | Stack | Files |
|---|---|---|---|---|
| `ALG-01` | [Dijkstra, Bidirectional Dijkstra & A* Search](#alg-01-dijkstra-bidirectional-dijkstra-a) | BinaryHeap<Reverse<State>>, lazy stale-entry skipping, and CSR graph storage. | std only | [template](../templates/alg/alg_01_dijkstra_bidirectional_dijkstra_a.rs) · [tests](../tests/alg/alg_01_dijkstra_bidirectional_dijkstra_a.rs) · [solution](../solutions/alg/alg_01_dijkstra_bidirectional_dijkstra_a.rs) |
| `ALG-02` | [Quicksort, Timsort & Pattern-Defeating Quicksort (pdqsort)](#alg-02-quicksort-timsort-pattern) | Generic &mut [T] slicing, panic-safe element moves, and insertion-sort base cases. | std only | [template](../templates/alg/alg_02_quicksort_timsort_pattern.rs) · [tests](../tests/alg/alg_02_quicksort_timsort_pattern.rs) · [solution](../solutions/alg/alg_02_quicksort_timsort_pattern.rs) |
| `ALG-03` | [Red-Black Tree & AVL Self-Balancing Maps](#alg-03-red-black-tree-avl-self-balancing) | Arena-indexed tree rotations without raw pointers, strict black-height/balance-factor invariant checks. | std only | [template](../templates/alg/alg_03_red_black_tree_avl_self_balancing.rs) · [tests](../tests/alg/alg_03_red_black_tree_avl_self_balancing.rs) · [solution](../solutions/alg/alg_03_red_black_tree_avl_self_balancing.rs) |
| `ALG-04` | [PageRank & HITS Link-Analysis Engine](#alg-04-pagerank-hits-link-analysis-engine) | Compressed Sparse Row (CSR) matrices, dangling-node mass redistribution, and L1 convergence criteria. | std, rayon | [template](../templates/alg/alg_04_pagerank_hits_link_analysis_engine.rs) · [tests](../tests/alg/alg_04_pagerank_hits_link_analysis_engine.rs) · [solution](../solutions/alg/alg_04_pagerank_hits_link_analysis_engine.rs) |
| `ALG-05` | [Cooley-Tukey Fast Fourier Transform (FFT)](#alg-05-cooley-tukey-fast-fourier) | Bit-reversal permutations, precomputed twiddle factors, and SIMD complex multiply-add loops. | std, wide | [template](../templates/alg/alg_05_cooley_tukey_fast_fourier.rs) · [tests](../tests/alg/alg_05_cooley_tukey_fast_fourier.rs) · [solution](../solutions/alg/alg_05_cooley_tukey_fast_fourier.rs) |
| `ALG-06` | [Zstandard (Zstd) & Finite State Entropy (tANS)](#alg-06-zstandard-zstd-finite-state) | Bit-exact reverse bitstreams, normalized frequency tables, state-transition decoding tables, and RFC 8878 framing. | std only | [template](../templates/alg/alg_06_zstandard_zstd_finite_state.rs) · [tests](../tests/alg/alg_06_zstandard_zstd_finite_state.rs) · [solution](../solutions/alg/alg_06_zstandard_zstd_finite_state.rs) |
| `ALG-07` | [LZ4 & Snappy Ultra-Fast Compressors](#alg-07-lz4-snappy-ultra-fast-compressors) | 4-byte hash-table match finding, overlapping 8-byte copy loops, and minimal branch misprediction. | std only | [template](../templates/alg/alg_07_lz4_snappy_ultra_fast_compressors.rs) · [tests](../tests/alg/alg_07_lz4_snappy_ultra_fast_compressors.rs) · [solution](../solutions/alg/alg_07_lz4_snappy_ultra_fast_compressors.rs) |
| `ALG-08` | [Deflate (zlib/gzip) & Brotli Compressor](#alg-08-deflate-zlib-gzip-brotli) | Canonical Huffman code-length reconstruction, fast lookup tables, and Adler-32/CRC-32 checksums. | std only | [template](../templates/alg/alg_08_deflate_zlib_gzip_brotli.rs) · [tests](../tests/alg/alg_08_deflate_zlib_gzip_brotli.rs) · [solution](../solutions/alg/alg_08_deflate_zlib_gzip_brotli.rs) |
| `ALG-09` | [Burrows-Wheeler Transform (bzip2 Pipeline)](#alg-09-burrows-wheeler-transform-bzip2) | SA-IS linear-time suffix array construction and O(n) LF-mapping inverse BWT reconstruction. | std only | [template](../templates/alg/alg_09_burrows_wheeler_transform_bzip2.rs) · [tests](../tests/alg/alg_09_burrows_wheeler_transform_bzip2.rs) · [solution](../solutions/alg/alg_09_burrows_wheeler_transform_bzip2.rs) |
| `ALG-10` | [AES-GCM & ChaCha20-Poly1305 AEAD](#alg-10-aes-gcm-chacha20-poly1305-aead) | Bitsliced/constant-time AES SubBytes & MixColumns, GF(2128) GHASH, and ChaCha20 quarter-rounds. | std, subtle | [template](../templates/alg/alg_10_aes_gcm_chacha20_poly1305_aead.rs) · [tests](../tests/alg/alg_10_aes_gcm_chacha20_poly1305_aead.rs) · [solution](../solutions/alg/alg_10_aes_gcm_chacha20_poly1305_aead.rs) |
| `ALG-11` | [RSA Cryptosystem & Miller-Rabin Primality](#alg-11-rsa-cryptosystem-miller-rabin) | Limb-based bigint arithmetic, Montgomery modular exponentiation, Extended Euclidean GCD, and CRT speedup. | std only | [template](../templates/alg/alg_11_rsa_cryptosystem_miller_rabin.rs) · [tests](../tests/alg/alg_11_rsa_cryptosystem_miller_rabin.rs) · [solution](../solutions/alg/alg_11_rsa_cryptosystem_miller_rabin.rs) |
| `ALG-12` | [Elliptic Curve Diffie-Hellman (X25519 / Ed25519)](#alg-12-elliptic-curve-diffie-hellman) | Radix-251 field-element limbs, constant-time Montgomery ladder with conditional swaps, and point compression. | std, subtle | [template](../templates/alg/alg_12_elliptic_curve_diffie_hellman.rs) · [tests](../tests/alg/alg_12_elliptic_curve_diffie_hellman.rs) · [solution](../solutions/alg/alg_12_elliptic_curve_diffie_hellman.rs) |
| `ALG-13` | [SHA-256, Keccak (SHA-3) & BLAKE3](#alg-13-sha-256-keccak-sha-3-blake3) | Bitwise message schedules, sponge absorb/squeeze phases, and parallel 4-way/8-way SIMD chunk hashing. | std, wide | [template](../templates/alg/alg_13_sha_256_keccak_sha_3_blake3.rs) · [tests](../tests/alg/alg_13_sha_256_keccak_sha_3_blake3.rs) · [solution](../solutions/alg/alg_13_sha_256_keccak_sha_3_blake3.rs) |
| `ALG-14` | [Reed-Solomon & LDPC Error-Correcting Codes](#alg-14-reed-solomon-ldpc-error-correcting) | GF(28) log/antilog tables, Berlekamp-Massey / Chien search error locators, and log- likelihood ratio updates. | std, wide | [template](../templates/alg/alg_14_reed_solomon_ldpc_error_correcting.rs) · [tests](../tests/alg/alg_14_reed_solomon_ldpc_error_correcting.rs) · [solution](../solutions/alg/alg_14_reed_solomon_ldpc_error_correcting.rs) |
| `ALG-15` | [Viterbi & Baum-Welch (Hidden Markov Models)](#alg-15-viterbi-baum-welch-hidden-markov) | Log-space probability arithmetic (log-sum-exp) to prevent floating-point underflow, and forward-backward DP tables. | std only | [template](../templates/alg/alg_15_viterbi_baum_welch_hidden_markov.rs) · [tests](../tests/alg/alg_15_viterbi_baum_welch_hidden_markov.rs) · [solution](../solutions/alg/alg_15_viterbi_baum_welch_hidden_markov.rs) |
| `ALG-16` | [Kalman Filter, EKF & Particle Filter](#alg-16-kalman-filter-ekf-particle-filter) | Fixed-size const-generic matrix math, covariance prediction/update steps, Jacobian linearization, and systematic resampling. | std or nalgebra | [template](../templates/alg/alg_16_kalman_filter_ekf_particle_filter.rs) · [tests](../tests/alg/alg_16_kalman_filter_ekf_particle_filter.rs) · [solution](../solutions/alg/alg_16_kalman_filter_ekf_particle_filter.rs) |
| `ALG-17` | [Simplex & Interior-Point Linear Programming](#alg-17-simplex-interior-point-linear) | Two-phase feasibility tableaux, Bland's anti-cycling pivot rule, and primal-dual optimality certificates. | std only | [template](../templates/alg/alg_17_simplex_interior_point_linear.rs) · [tests](../tests/alg/alg_17_simplex_interior_point_linear.rs) · [solution](../solutions/alg/alg_17_simplex_interior_point_linear.rs) |
| `ALG-18` | [Backpropagation, SGD & AdamW Optimizer](#alg-18-backpropagation-sgd-adamw) | Topological gradient accumulation, numerical finite-difference gradient checking, and cosine learning-rate schedules. | std only | [template](../templates/alg/alg_18_backpropagation_sgd_adamw.rs) · [tests](../tests/alg/alg_18_backpropagation_sgd_adamw.rs) · [solution](../solutions/alg/alg_18_backpropagation_sgd_adamw.rs) |
| `ALG-19` | [FlashAttention (IO-Aware Exact Attention)](#alg-19-flashattention-io-aware-exact) | Online safe-softmax rescaling, L1/SRAM cache-blocked matrix tiles, and causal masking without materializing N × N matrices. | wide / wgpu | [template](../templates/alg/alg_19_flashattention_io_aware_exact.rs) · [tests](../tests/alg/alg_19_flashattention_io_aware_exact.rs) · [solution](../solutions/alg/alg_19_flashattention_io_aware_exact.rs) |
| `ALG-20` | [K-Means++, DBSCAN & KD-Tree Clustering](#alg-20-k-means-dbscan-kd-tree-clustering) | Spatial KD-Tree radius queries, Lloyd's parallel assignment/update steps, and outlier noise classification. | std, rayon | [template](../templates/alg/alg_20_k_means_dbscan_kd_tree_clustering.rs) · [tests](../tests/alg/alg_20_k_means_dbscan_kd_tree_clustering.rs) · [solution](../solutions/alg/alg_20_k_means_dbscan_kd_tree_clustering.rs) |
| `ALG-21` | [Gradient Boosted Decision Trees (XGBoost / LightGBM)](#alg-21-gradient-boosted-decision-trees) | Column-wise feature histograms, exact split-gain scoring with L1/L2 penalties, and parallel feature evaluation. | std, rayon | [template](../templates/alg/alg_21_gradient_boosted_decision_trees.rs) · [tests](../tests/alg/alg_21_gradient_boosted_decision_trees.rs) · [solution](../solutions/alg/alg_21_gradient_boosted_decision_trees.rs) |
| `ALG-22` | [Monte Carlo Tree Search (MCTS & UCB1)](#alg-22-monte-carlo-tree-search-mcts-ucb1) | Arena node pools, virtual loss for parallel tree search, and generic GameState traits. | std, rayon | [template](../templates/alg/alg_22_monte_carlo_tree_search_mcts_ucb1.rs) · [tests](../tests/alg/alg_22_monte_carlo_tree_search_mcts_ucb1.rs) · [solution](../solutions/alg/alg_22_monte_carlo_tree_search_mcts_ucb1.rs) |
| `ALG-23` | [Paxos & Multi-Paxos Distributed Consensus](#alg-23-paxos-multi-paxos-distributed) | Monotonic ballot numbers, majority quorum intersections, leader lease optimization, and deterministic fault simulation. | std only | [template](../templates/alg/alg_23_paxos_multi_paxos_distributed.rs) · [tests](../tests/alg/alg_23_paxos_multi_paxos_distributed.rs) · [solution](../solutions/alg/alg_23_paxos_multi_paxos_distributed.rs) |
| `ALG-24` | [Consistent Hashing, Jump Hash & Maglev](#alg-24-consistent-hashing-jump-hash) | Sorted BTreeMap rings, permutation-table filling, and statistical load-balance variance testing. | std only | [template](../templates/alg/alg_24_consistent_hashing_jump_hash.rs) · [tests](../tests/alg/alg_24_consistent_hashing_jump_hash.rs) · [solution](../solutions/alg/alg_24_consistent_hashing_jump_hash.rs) |
| `ALG-25` | [MapReduce & Multi-Way External Merge Sort](#alg-25-mapreduce-multi-way-external-merge) | Buffered file-run iterators, loser-tree / min-heap K-way merge, and deterministic hash partitioning. | std, rayon | [template](../templates/alg/alg_25_mapreduce_multi_way_external_merge.rs) · [tests](../tests/alg/alg_25_mapreduce_multi_way_external_merge.rs) · [solution](../solutions/alg/alg_25_mapreduce_multi_way_external_merge.rs) |
| `ALG-26` | [Myers Diff & Patience Diff Engine](#alg-26-myers-diff-patience-diff-engine) | Negative-index diagonal arrays, linear-space Hirschberg divide-and-conquer, and unified diff hunk formatting. | std only | [template](../templates/alg/alg_26_myers_diff_patience_diff_engine.rs) · [tests](../tests/alg/alg_26_myers_diff_patience_diff_engine.rs) · [solution](../solutions/alg/alg_26_myers_diff_patience_diff_engine.rs) |
| `ALG-27` | [Aho-Corasick & Boyer-Moore-Horspool](#alg-27-aho-corasick-boyer-moore-horspool) | BFS failure-link construction, output-link chains, and 256-entry bad-character shift tables. | std only | [template](../templates/alg/alg_27_aho_corasick_boyer_moore_horspool.rs) · [tests](../tests/alg/alg_27_aho_corasick_boyer_moore_horspool.rs) · [solution](../solutions/alg/alg_27_aho_corasick_boyer_moore_horspool.rs) |
| `ALG-28` | [Smith-Waterman & FM-Index Sequence Aligner](#alg-28-smith-waterman-fm-index-sequence) | Striped SIMD Farrar alignment, wavelet-tree / rank-select bitvectors, and BWT backward search. | std, wide | [template](../templates/alg/alg_28_smith_waterman_fm_index_sequence.rs) · [tests](../tests/alg/alg_28_smith_waterman_fm_index_sequence.rs) · [solution](../solutions/alg/alg_28_smith_waterman_fm_index_sequence.rs) |
| `ALG-29` | [Baseline JPEG Encoder & Decoder (2D DCT)](#alg-29-baseline-jpeg-encoder-decoder-2d) | Fast separable AAN DCT, zigzag coefficient ordering, DC delta coding, and JFIF marker framing. | std only | [template](../templates/alg/alg_29_baseline_jpeg_encoder_decoder_2d.rs) · [tests](../tests/alg/alg_29_baseline_jpeg_encoder_decoder_2d.rs) · [solution](../solutions/alg/alg_29_baseline_jpeg_encoder_decoder_2d.rs) |
| `ALG-30` | [Bresenham, Xiaolin Wu & Scanline Rasterizer](#alg-30-bresenham-xiaolin-wu-scanline) | Fixed-point integer error accumulators, edge-function half-space tests, and Z-buffer depth interpolation. | std only | [template](../templates/alg/alg_30_bresenham_xiaolin_wu_scanline.rs) · [tests](../tests/alg/alg_30_bresenham_xiaolin_wu_scanline.rs) · [solution](../solutions/alg/alg_30_bresenham_xiaolin_wu_scanline.rs) |
| `ALG-31` | [Marching Cubes & Dual Contouring](#alg-31-marching-cubes-dual-contouring) | 256-case edge lookup tables, linear edge interpolation, and Quadratic Error Function (QEF) vertex placement. | glam, rayon | [template](../templates/alg/alg_31_marching_cubes_dual_contouring.rs) · [tests](../tests/alg/alg_31_marching_cubes_dual_contouring.rs) · [solution](../solutions/alg/alg_31_marching_cubes_dual_contouring.rs) |
| `ALG-32` | [Bowyer-Watson Delaunay Triangulation](#alg-32-bowyer-watson-delaunay) | Robust exact orientation/incircle predicates, cavity polygon boundary extraction, and super-triangle cleanup. | std only | [template](../templates/alg/alg_32_bowyer_watson_delaunay.rs) · [tests](../tests/alg/alg_32_bowyer_watson_delaunay.rs) · [solution](../solutions/alg/alg_32_bowyer_watson_delaunay.rs) |
| `ALG-33` | [Strassen Matrix Multiply & Karatsuba BigInt](#alg-33-strassen-matrix-multiply-karatsuba) | Sub-matrix strided views, scratchpad arena reuse to avoid recursive allocations, and parallel fork-join tasks. | std, rayon | [template](../templates/alg/alg_33_strassen_matrix_multiply_karatsuba.rs) · [tests](../tests/alg/alg_33_strassen_matrix_multiply_karatsuba.rs) · [solution](../solutions/alg/alg_33_strassen_matrix_multiply_karatsuba.rs) |
| `ALG-34` | [LU, QR & Singular Value Decomposition (SVD)](#alg-34-lu-qr-singular-value-decomposition) | Partial-pivoting LU, Householder QR reflections, Golub-Kahan bidiagonalization, and numerical condition-number checks. | std only | [template](../templates/alg/alg_34_lu_qr_singular_value_decomposition.rs) · [tests](../tests/alg/alg_34_lu_qr_singular_value_decomposition.rs) · [solution](../solutions/alg/alg_34_lu_qr_singular_value_decomposition.rs) |
| `ALG-35` | [Adaptive Runge-Kutta (RK45 / Dormand-Prince)](#alg-35-adaptive-runge-kutta-rk45-dormand) | Embedded 4th/5th-order Butcher tableaux, local truncation error estimation, and generic vector-state traits. | std only | [template](../templates/alg/alg_35_adaptive_runge_kutta_rk45_dormand.rs) · [tests](../tests/alg/alg_35_adaptive_runge_kutta_rk45_dormand.rs) · [solution](../solutions/alg/alg_35_adaptive_runge_kutta_rk45_dormand.rs) |
| `ALG-36` | [Hungarian Algorithm & Edmonds' Blossom](#alg-36-hungarian-algorithm-edmonds) | Dual potential updates, alternating augmenting-path trees, and odd-cycle blossom contraction/expansion. | std only | [template](../templates/alg/alg_36_hungarian_algorithm_edmonds.rs) · [tests](../tests/alg/alg_36_hungarian_algorithm_edmonds.rs) · [solution](../solutions/alg/alg_36_hungarian_algorithm_edmonds.rs) |
| `ALG-37` | [Knuth's Algorithm X & Dancing Links (DLX)](#alg-37-knuth-s-algorithm-x-dancing-links) | Flat index-based toroidal doubly-linked matrices, MRV (minimum remaining values) column heuristic, and zero-alloc backtracking. | std only | [template](../templates/alg/alg_37_knuth_s_algorithm_x_dancing_links.rs) · [tests](../tests/alg/alg_37_knuth_s_algorithm_x_dancing_links.rs) · [solution](../solutions/alg/alg_37_knuth_s_algorithm_x_dancing_links.rs) |
| `ALG-38` | [Earley & CYK General Context-Free Parsers](#alg-38-earley-cyk-general-context-free) | Earley state-set prediction/scanning/completion, Chomsky Normal Form conversion, and packed shared parse forests (SPPF). | std only | [template](../templates/alg/alg_38_earley_cyk_general_context_free.rs) · [tests](../tests/alg/alg_38_earley_cyk_general_context_free.rs) · [solution](../solutions/alg/alg_38_earley_cyk_general_context_free.rs) |
| `ALG-39` | [Hindley-Milner Type Inference (Algorithm W)](#alg-39-hindley-milner-type-inference) | Union-find type-variable unification, occurs-check cycle prevention, and let-generalization / instantiation. | std only | [template](../templates/alg/alg_39_hindley_milner_type_inference.rs) · [tests](../tests/alg/alg_39_hindley_milner_type_inference.rs) · [solution](../solutions/alg/alg_39_hindley_milner_type_inference.rs) |
| `ALG-40` | [Robin Hood Hashing & SwissTable (hashbrown)](#alg-40-robin-hood-hashing-swisstable) | H1/H2 hash splitting, SIMD group matching (movemask), tombstone-free deletion, and cache-line alignment. | std, wide | [template](../templates/alg/alg_40_robin_hood_hashing_swisstable.rs) · [tests](../tests/alg/alg_40_robin_hood_hashing_swisstable.rs) · [solution](../solutions/alg/alg_40_robin_hood_hashing_swisstable.rs) |

<a id="alg-01-dijkstra-bidirectional-dijkstra-a"></a>

## ALG-01 — Dijkstra, Bidirectional Dijkstra & A* Search

**ID:** `alg_01_dijkstra_bidirectional_dijkstra_a` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Implement classic single-source shortest paths, bidirectional meet-in-the-middle search, and A* with admissible heuristics on road-network graphs.

- **Core Concepts:** BinaryHeap<Reverse<State>>, lazy stale-entry skipping, and CSR graph storage.
- **Stretch:** add Contraction Hierarchies for sub-millisecond continental routing.
- **Architecture:** Store directed weighted edges in forward and reverse Compressed Sparse Row (CSR) arrays (`row_offsets`, `targets`, `weights`) for cache-friendly adjacency scans. Drive Dijkstra, bidirectional meet-in-the-middle Dijkstra, and A* with `BinaryHeap<Reverse<...>>` and lazy stale-entry skipping rather than decrease-key. Reconstruct shortest paths via a `prev: Vec<Option<usize>>` parent array.
- **Starter / Tests / Reference:** [`templates/alg/alg_01_dijkstra_bidirectional_dijkstra_a.rs`](../templates/alg/alg_01_dijkstra_bidirectional_dijkstra_a.rs) · [`tests/alg/alg_01_dijkstra_bidirectional_dijkstra_a.rs`](../tests/alg/alg_01_dijkstra_bidirectional_dijkstra_a.rs) · [`solutions/alg/alg_01_dijkstra_bidirectional_dijkstra_a.rs`](../solutions/alg/alg_01_dijkstra_bidirectional_dijkstra_a.rs)

### Exercises

1. Verify A* explores strictly fewer settled nodes than Dijkstra on a large 2D grid with Manhattan heuristic.
2. Add path reconstruction to `bidirectional_dijkstra` by tracking the meeting vertex and stitching forward and reverse parent chains.
3. Compare `BinaryHeap` runtime against a 4-ary heap (d-ary heap) on dense synthetic graphs.
4. Detect unreachable pairs and zero-weight cycles cleanly using `checked_add` and an explicit test suite.

### Progressive Hints

<details><summary>Hint 1</summary>

Build CSR arrays in two passes: count out-degrees to compute prefix-sum `row_offsets`, then copy a cursor slice to scatter targets and weights.

</details>
<details><summary>Hint 2</summary>

Push duplicate entries into `BinaryHeap<Reverse<(dist, node)>>` on relaxation and immediately `continue` when a popped distance exceeds the recorded best distance.

</details>
<details><summary>Hint 3</summary>

For bidirectional Dijkstra, alternate expanding the smaller frontier minimum and stop once `top_forward + top_backward >= best_meet_distance`.

</details>

### References

- E. W. Dijkstra, 'A Note on Two Problems in Connexion with Graphs' (Numerische Mathematik, 1959)
- P. E. Hart, N. J. Nilsson, B. Raphael, 'A Formal Basis for the Heuristic Determination of Minimum Cost Paths' (IEEE TSSC, 1968)
- A. V. Goldberg & C. Harrelson, 'Computing the Shortest Path: A* Search Meets Graph Theory' (SODA, 2005)

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-01 && ./catalogue/project_grader/pgrade grade --project ALG-01`

---

<a id="alg-02-quicksort-timsort-pattern"></a>

## ALG-02 — Quicksort, Timsort & Pattern-Defeating Quicksort (pdqsort)

**ID:** `alg_02_quicksort_timsort_pattern` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Build adaptive, worst-case-O(n log n) sorting engines combining natural run detection, galloping merges, and branchless Lomuto/Hoare partitioning.

- **Core Concepts:** Generic &mut [T] slicing, panic-safe element moves, and insertion-sort base cases.
- **Stretch:** benchmark against slice::sort and slice::sort_unstable on adversarial inputs.
- **Architecture:** Pair two complementary comparison-sort strategies over generic `&mut [T]` slices. `quicksort_3way` combines median-of-three pivot selection, Dutch National Flag 3-way partitioning (linear time on duplicate-heavy inputs), and an insertion-sort base case for small slices. `natural_mergesort` detects existing ascending and strictly descending runs (reversing descending runs stably) and merges them bottom-up using a single reusable scratch buffer.
- **Starter / Tests / Reference:** [`templates/alg/alg_02_quicksort_timsort_pattern.rs`](../templates/alg/alg_02_quicksort_timsort_pattern.rs) · [`tests/alg/alg_02_quicksort_timsort_pattern.rs`](../tests/alg/alg_02_quicksort_timsort_pattern.rs) · [`solutions/alg/alg_02_quicksort_timsort_pattern.rs`](../solutions/alg/alg_02_quicksort_timsort_pattern.rs)

### Exercises

1. Add Timsort's `minrun` insertion-sort extension so short runs are grown to at least 32–64 elements before merging.
2. Implement Timsort's merge-collapse stack invariants (`len(A) > len(B) + len(C)` and `len(B) > len(C)`) and galloping mode.
3. Add a deterministic heapsort fallback inside `quicksort_3way` (introsort) when recursion depth exceeds `2 * log2(n)`.
4. Benchmark both algorithms against `slice::sort` and `slice::sort_unstable` on organ-pipe, nearly-sorted, and all-equal inputs.

### Progressive Hints

<details><summary>Hint 1</summary>

Maintain the 3-way partition invariants `[0..lt) < pivot`, `[lt..i) == pivot`, `[i..=gt]` unexamined, and `(gt..len) > pivot` while guarding `gt == 0` against underflow.

</details>
<details><summary>Hint 2</summary>

Use strict inequality (`<`) when scanning descending runs before calling `reverse()` so equal elements never swap relative order.

</details>
<details><summary>Hint 3</summary>

Only copy the left half `[left..mid]` into the reusable `scratch` buffer during merge; elements remaining in `[mid..right]` are already in place.

</details>

### References

- J. L. Bentley & M. D. McIlroy, 'Engineering a Sort Function' (Software: Practice and Experience, 1993)
- Tim Peters, CPython `listsort.txt` (Timsort design notes)
- O. R. L. Peters, 'Pattern-defeating Quicksort (pdqsort)' (2015)

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-02 && ./catalogue/project_grader/pgrade grade --project ALG-02`

---

<a id="alg-03-red-black-tree-avl-self-balancing"></a>

## ALG-03 — Red-Black Tree & AVL Self-Balancing Maps

**ID:** `alg_03_red_black_tree_avl_self_balancing` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Implement self-balancing binary search trees supporting O(log n) insert, delete, predecessor/successor, and ordered range iteration.

- **Core Concepts:** Arena-indexed tree rotations without raw pointers, strict black-height/balance-factor invariant checks.
- **Stretch:** fuzz 500,000 random insert/delete ops verifying invariants after every mutation.
- **Architecture:** Model the AVL map as a safe, pointer-free arena (`Vec<Node<K, V>>`) referencing children via `Option<usize>` indices. Every insert recurses down the search path, allocates new leaves at the end of the arena, updates cached heights on unwind, and applies LL, RR, LR, or RL rotations whenever `|height(left) - height(right)| > 1`. A built-in invariant checker validates strict BST ordering, balance factors, and exact node heights.
- **Starter / Tests / Reference:** [`templates/alg/alg_03_red_black_tree_avl_self_balancing.rs`](../templates/alg/alg_03_red_black_tree_avl_self_balancing.rs) · [`tests/alg/alg_03_red_black_tree_avl_self_balancing.rs`](../tests/alg/alg_03_red_black_tree_avl_self_balancing.rs) · [`solutions/alg/alg_03_red_black_tree_avl_self_balancing.rs`](../solutions/alg/alg_03_red_black_tree_avl_self_balancing.rs)

### Exercises

1. Implement `remove(&mut self, key: &K) -> Option<V>` with in-order successor replacement, arena free-list reuse, and rebalancing up the path.
2. Add `predecessor(&self, key: &K)` and `successor(&self, key: &K)` queries returning `Option<(&K, &V)>` in O(log n) time.
3. Implement an ordered range iterator `range(&self, lo: &K, hi: &K)` that skips subtrees outside `[lo, hi]`.
4. Compare worst-case tree height and rotation counts between AVL and a Red-Black tree over 100,000 sequential and random inserts.

### Progressive Hints

<details><summary>Hint 1</summary>

Represent empty child links as `Option<usize>` with height `0`, and compute `update_height(idx) = 1 + max(h(left), h(right))` after every rotation.

</details>
<details><summary>Hint 2</summary>

Check the child's balance factor sign before rotating: if `bf(idx) > 1` and `bf(left) < 0`, rotate left on `left` first (LR case), then rotate right on `idx`.

</details>
<details><summary>Hint 3</summary>

Pass `(min, max)` optional key bounds through `check_subtree` to verify the global BST invariant, not just local parent-child order.

</details>

### References

- G. M. Adelson-Velsky & E. M. Landis, 'An Algorithm for the Organization of Information' (1962)
- D. E. Knuth, 'The Art of Computer Programming, Vol. 3: Sorting and Searching', Section 6.2.3 (Balanced Trees)
- T. H. Cormen et al., 'Introduction to Algorithms' (CLRS), Chapters 12–13

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-03 && ./catalogue/project_grader/pgrade grade --project ALG-03`

---

<a id="alg-04-pagerank-hits-link-analysis-engine"></a>

## ALG-04 — PageRank & HITS Link-Analysis Engine

**ID:** `alg_04_pagerank_hits_link_analysis_engine` | **Primary Stack:** `std, rayon` | **Time Budget:** `1500 ms`

Compute stationary eigenvector centrality across million-edge directed web graphs using power iteration with teleportation damping.

- **Core Concepts:** Compressed Sparse Row (CSR) matrices, dangling-node mass redistribution, and L1 convergence criteria.
- **Stretch:** implement Personalized PageRank (PPR) for real-time recommendations.
- **Architecture:** Store directed links in a Compressed Sparse Row `LinkGraph` alongside precomputed `out_degrees`. PageRank power iteration accumulates probability mass from dangling nodes (out-degree 0) every step and redistributes it uniformly along with teleportation damping `(1 - d)/N`, checking L1 convergence between double-buffered rank vectors. HITS runs alternating authority and hub matrix-vector products with L2 normalization.
- **Starter / Tests / Reference:** [`templates/alg/alg_04_pagerank_hits_link_analysis_engine.rs`](../templates/alg/alg_04_pagerank_hits_link_analysis_engine.rs) · [`tests/alg/alg_04_pagerank_hits_link_analysis_engine.rs`](../tests/alg/alg_04_pagerank_hits_link_analysis_engine.rs) · [`solutions/alg/alg_04_pagerank_hits_link_analysis_engine.rs`](../solutions/alg/alg_04_pagerank_hits_link_analysis_engine.rs)

### Exercises

1. Extend `pagerank` into Personalized PageRank (PPR) by accepting a non-uniform teleportation vector `personalization: &[f64]`.
2. Switch from row-push to column-pull (CSC) layout so multi-threaded updates avoid atomic adds on target ranks.
3. Test convergence rate as damping factor `d` moves from `0.5` to `0.99` and verify spectral-gap behavior.
4. Implement top-k ranking extraction and compare PageRank vs. HITS scores on a small citation graph.

### Progressive Hints

<details><summary>Hint 1</summary>

Separate dangling-node mass collection from outgoing edge scattering so every iteration preserves total probability mass `sum(rank) == 1.0`.

</details>
<details><summary>Hint 2</summary>

Reuse two `Vec<f64>` buffers (`rank` and `next`) with `std::mem::swap` to avoid per-iteration heap allocations.

</details>
<details><summary>Hint 3</summary>

For HITS, always L2-normalize `auth` after accumulating from `hubs`, and normalize `next_hubs` after accumulating from `auth` to prevent floating-point overflow.

</details>

### References

- L. Page, S. Brin, R. Motwani, T. Winograd, 'The PageRank Citation Ranking: Bringing Order to the Web' (1999)
- J. M. Kleinberg, 'Authoritative Sources in a Hyperlinked Environment' (JACM, 1999)
- A. N. Langville & C. D. Meyer, 'Google's PageRank and Beyond' (Princeton University Press, 2006)

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-04 && ./catalogue/project_grader/pgrade grade --project ALG-04`

---

<a id="alg-05-cooley-tukey-fast-fourier"></a>

## ALG-05 — Cooley-Tukey Fast Fourier Transform (FFT)

**ID:** `alg_05_cooley_tukey_fast_fourier` | **Primary Stack:** `std, wide` | **Time Budget:** `1500 ms`

Transform time-domain signals into frequency spectra in O(n log n) using iterative radix-2/radix-4 Cooley-Tukey butterflies.

- **Core Concepts:** Bit-reversal permutations, precomputed twiddle factors, and SIMD complex multiply-add loops.
- **Stretch:** add Bluestein's chirp-z transform to handle arbitrary non-power-of- two lengths.
- **Architecture:** Implement an iterative, in-place radix-2 Cooley-Tukey FFT over a `Complex { re: f64, im: f64 }` struct. First permute inputs into bit-reversed index order, then execute `log2(N)` butterfly stages doubling sub-transform length from `2` to `N` with twiddle factor `e^(±2πi/len)`. Inverse FFT flips the angle sign and scales outputs by `1/N`.
- **Starter / Tests / Reference:** [`templates/alg/alg_05_cooley_tukey_fast_fourier.rs`](../templates/alg/alg_05_cooley_tukey_fast_fourier.rs) · [`tests/alg/alg_05_cooley_tukey_fast_fourier.rs`](../tests/alg/alg_05_cooley_tukey_fast_fourier.rs) · [`solutions/alg/alg_05_cooley_tukey_fast_fourier.rs`](../solutions/alg/alg_05_cooley_tukey_fast_fourier.rs)

### Exercises

1. Precompute twiddle factor tables once per stage to eliminate repeated complex multiplies and reduce cumulative floating-point drift.
2. Implement fast polynomial multiplication / linear convolution via zero-padded `fft -> pointwise mul -> ifft`.
3. Add a radix-4 butterfly pass for power-of-four lengths and benchmark against radix-2.
4. Implement Bluestein's chirp-z transform to support arbitrary non-power-of-two input lengths.

### Progressive Hints

<details><summary>Hint 1</summary>

Validate `n.is_power_of_two()` upfront (returning `Err(FftError::NotPowerOfTwo(n))`) and treat lengths `0` and `1` as no-ops.

</details>
<details><summary>Hint 2</summary>

Swap only when `i < j` during the bit-reversal loop so each pair is swapped once instead of twice.

</details>
<details><summary>Hint 3</summary>

Keep a single `sign` variable (`-1.0` forward, `+1.0` inverse) so both transforms share the exact same butterfly routine.

</details>

### References

- J. W. Cooley & J. W. Tukey, 'An Algorithm for the Machine Calculation of Complex Fourier Series' (Math. Comp., 1965)
- T. H. Cormen et al., 'Introduction to Algorithms' (CLRS), Chapter 30 (Polynomials and the FFT)
- M. Frigo & S. G. Johnson, 'The Design and Implementation of FFTW3' (Proc. IEEE, 2005)

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-05 && ./catalogue/project_grader/pgrade grade --project ALG-05`

---

<a id="alg-06-zstandard-zstd-finite-state"></a>

## ALG-06 — Zstandard (Zstd) & Finite State Entropy (tANS)

**ID:** `alg_06_zstandard_zstd_finite_state` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Implement Yann Collet's Zstd compression pipeline: LZ77 sequence generation, repeat-offset encoding, and Asymmetric Numeral Systems (FSE/tANS) entropy coding. Unlike Huffman (which wastes fractional bits per symbol), tANS achieves near-arithmetic compression ratios at table-lookup speed.

- **Core Concepts:** Bit-exact reverse bitstreams, normalized frequency tables, state-transition decoding tables, and RFC 8878 framing.
- **Stretch:** decode real.zst files produced by the official zstd CLI.
- **Architecture:** Implement a 32-bit byte-renormalized range Asymmetric Numeral Systems (rANS) codec using a 12-bit (`M = 4096`) normalized frequency table. Encoding processes input symbols in reverse, renormalizing `x` by emitting low bytes whenever `x >= ((RANS_L >> 12) << 8) * freq[s]` and applying `x = (x / f) * M + (x % f) + start[s]`. Decoding builds a 4096-entry `slot_to_sym` lookup table and consumes emitted bytes LIFO to recover the exact original sequence.
- **Starter / Tests / Reference:** [`templates/alg/alg_06_zstandard_zstd_finite_state.rs`](../templates/alg/alg_06_zstandard_zstd_finite_state.rs) · [`tests/alg/alg_06_zstandard_zstd_finite_state.rs`](../tests/alg/alg_06_zstandard_zstd_finite_state.rs) · [`solutions/alg/alg_06_zstandard_zstd_finite_state.rs`](../solutions/alg/alg_06_zstandard_zstd_finite_state.rs)

### Exercises

1. Replace the single-stream rANS encoder with 2-way or 4-way interleaved rANS states to expose instruction-level parallelism.
2. Add a compact binary header serializer for the normalized frequency table and measure end-to-end compression ratio including overhead.
3. Build a table-based tANS (FSE) decoder state table mapping `(state, nb_bits)` directly to `(symbol, next_state)` without division.
4. Combine this rANS entropy coder with an LZ77 frontend matching Zstd's sequence-plus-entropy architecture.

### Progressive Hints

<details><summary>Hint 1</summary>

Normalize counts so every present symbol gets frequency at least `1`, then adjust the highest-frequency symbol(s) until the sum equals exactly `4096`.

</details>
<details><summary>Hint 2</summary>

Encode symbols in reverse order (`.iter().rev()`) and emit bytes into a `Vec<u8>`, then pop from the back while decoding forward.

</details>
<details><summary>Hint 3</summary>

Cast `x` and `x_max` to `u64` during the renormalization threshold check to stay safe when a single symbol has frequency `4096`.

</details>

### References

- J. Duda, 'Asymmetric Numeral Systems' (arXiv:0902.0271, 2009)
- F. Giesen, 'Interleaved Entropy Coders' (arXiv:1402.3392, 2014)
- Y. Collet & M. Kucherawy, 'Zstandard Compression and the application/zstd Media Type' (RFC 8878, 2021)

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-06 && ./catalogue/project_grader/pgrade grade --project ALG-06`

---

<a id="alg-07-lz4-snappy-ultra-fast-compressors"></a>

## ALG-07 — LZ4 & Snappy Ultra-Fast Compressors

**ID:** `alg_07_lz4_snappy_ultra_fast_compressors` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Build memory-bandwidth-speed block compressors designed for gigabytes-per-second decompression in databases and kernels.

- **Core Concepts:** 4-byte hash-table match finding, overlapping 8-byte copy loops, and minimal branch misprediction.
- **Stretch:** verify bit-exact compatibility with the standard LZ4 frame format.
- **Architecture:** Implement an LZ4-inspired block compressor and bounded decoder. Compression scans input using a 4096-entry multiplicative hash table keyed on 4-byte little-endian sequences, emitting `[token][ext_lit_len][literals][offset_u16][ext_match_len]` sequences with a minimum match length of 4 and a max offset of 65535. Decompression validates bounds against `max_output_len` and copies matches byte-by-byte so overlapping matches (`offset < match_len`) act correctly as run-length expansion.
- **Starter / Tests / Reference:** [`templates/alg/alg_07_lz4_snappy_ultra_fast_compressors.rs`](../templates/alg/alg_07_lz4_snappy_ultra_fast_compressors.rs) · [`tests/alg/alg_07_lz4_snappy_ultra_fast_compressors.rs`](../tests/alg/alg_07_lz4_snappy_ultra_fast_compressors.rs) · [`solutions/alg/alg_07_lz4_snappy_ultra_fast_compressors.rs`](../solutions/alg/alg_07_lz4_snappy_ultra_fast_compressors.rs)

### Exercises

1. Implement 8-byte wide copies in the non-overlapping fast path (`offset >= 8`) and benchmark decompression throughput in GB/s.
2. Add the standard LZ4 frame header, block checksum (xxHash32), and end-mark to interoperate with the `lz4` CLI.
3. Experiment with a 2-way associative hash table or lazy matching (checking `pos + 1`) to measure ratio vs. speed trade-offs.
4. Write a fuzz harness feeding mutated byte slices to `lz4_decompress` to verify zero panics and bounded memory usage.

### Progressive Hints

<details><summary>Hint 1</summary>

Guard the main loop with `while pos + MIN_MATCH <= input.len()` so inputs shorter than 4 bytes emit cleanly as a literal-only tail sequence.

</details>
<details><summary>Hint 2</summary>

Remember that the final sequence in an LZ4 block has literals only—stop immediately after copying literals if `pos == compressed.len()`.

</details>
<details><summary>Hint 3</summary>

Do not use `copy_from_slice` for match copies when `offset < match_len`; overlapping copies must read previously written output bytes.

</details>

### References

- Y. Collet, 'LZ4 Block Format Description' (lz4/lz4 GitHub repository)
- Y. Collet, 'LZ4 Frame Format Description' (lz4/lz4 GitHub repository)
- Google, 'Snappy: A Fast Compressor/Decompressor' format specification

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-07 && ./catalogue/project_grader/pgrade grade --project ALG-07`

---

<a id="alg-08-deflate-zlib-gzip-brotli"></a>

## ALG-08 — Deflate (zlib/gzip) & Brotli Compressor

**ID:** `alg_08_deflate_zlib_gzip_brotli` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Implement RFC 1951 Deflate (LZ77 + dynamic canonical Huffman) and explore Brotli's context modeling and static dictionary transforms.

- **Core Concepts:** Canonical Huffman code-length reconstruction, fast lookup tables, and Adler-32/CRC-32 checksums.
- **Stretch:** verify your gzip output decompresses cleanly with standard gunzip.
- **Architecture:** Combine two core building blocks of zlib/Deflate: the RFC 1950 Adler-32 checksum (`a = (a + byte) mod 65521`, `b = (b + a) mod 65521`) and RFC 1951 canonical Huffman code generation. Frequencies are merged via a min-heap (`BinaryHeap<Reverse<...>>`) to produce optimal bit lengths, and canonical MSB-first codes are reconstructed purely from per-length histogram counts (`bl_count`).
- **Starter / Tests / Reference:** [`templates/alg/alg_08_deflate_zlib_gzip_brotli.rs`](../templates/alg/alg_08_deflate_zlib_gzip_brotli.rs) · [`tests/alg/alg_08_deflate_zlib_gzip_brotli.rs`](../tests/alg/alg_08_deflate_zlib_gzip_brotli.rs) · [`solutions/alg/alg_08_deflate_zlib_gzip_brotli.rs`](../solutions/alg/alg_08_deflate_zlib_gzip_brotli.rs)

### Exercises

1. Enforce Deflate's 15-bit maximum code length limit using length-limiting (package-merge or heuristic tree clamping).
2. Implement a bit-packed MSB/LSB writer and Huffman decoder lookup table (`2^max_bits` entries) to round-trip arbitrary byte streams.
3. Add RFC 1951 run-length encoding for code-length tables (symbols 16, 17, 18) used in dynamic Huffman blocks.
4. Wrap an uncompressed stored block with zlib header (`0x78 0x01`) + Adler-32 trailer and verify decompression with Python's `zlib.decompress`.

### Progressive Hints

<details><summary>Hint 1</summary>

Handle the degenerate 0-symbol and 1-symbol Huffman cases explicitly: empty inputs yield all zeros, and a single non-zero symbol receives bit-length `1`.

</details>
<details><summary>Hint 2</summary>

In `canonical_huffman_codes`, compute `code = (code + bl_count[bits - 1]) << 1` for `bits = 1..=max_bits`, then assign incrementing codes per symbol length.

</details>
<details><summary>Hint 3</summary>

Keep `a` initialized to `1` and `b` initialized to `0` in `adler32`, packing the final checksum as `(b << 16) | a`.

</details>

### References

- P. Deutsch & J-L. Gailly, 'ZLIB Compressed Data Format Specification version 3.3' (RFC 1950, 1996)
- P. Deutsch, 'DEFLATE Compressed Data Format Specification version 1.3' (RFC 1951, 1996)
- D. A. Huffman, 'A Method for the Construction of Minimum-Redundancy Codes' (Proc. IRE, 1952)

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-08 && ./catalogue/project_grader/pgrade grade --project ALG-08`

---

<a id="alg-09-burrows-wheeler-transform-bzip2"></a>

## ALG-09 — Burrows-Wheeler Transform (bzip2 Pipeline)

**ID:** `alg_09_burrows_wheeler_transform_bzip2` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Implement reversible block-sorting compression: Suffix-Array BWT, Move-To-Front (MTF) coding, Zero-Run-Length Encoding, and Huffman.

- **Core Concepts:** SA-IS linear-time suffix array construction and O(n) LF-mapping inverse BWT reconstruction.
- **Stretch:** benchmark compression ratios on English text against Deflate.
- **Architecture:** Implement the reversible core of the bzip2 pipeline: forward BWT builds the sorted cyclic-rotation matrix to emit `(last_column, primary_index)`, inverse BWT reconstructs the original block in O(n) time via the LF-mapping computed from byte frequency prefix sums and per-row occurrence ranks, and Move-To-Front (MTF) maps clustered bytes into small indices rich in zeros.
- **Starter / Tests / Reference:** [`templates/alg/alg_09_burrows_wheeler_transform_bzip2.rs`](../templates/alg/alg_09_burrows_wheeler_transform_bzip2.rs) · [`tests/alg/alg_09_burrows_wheeler_transform_bzip2.rs`](../tests/alg/alg_09_burrows_wheeler_transform_bzip2.rs) · [`solutions/alg/alg_09_burrows_wheeler_transform_bzip2.rs`](../solutions/alg/alg_09_burrows_wheeler_transform_bzip2.rs)

### Exercises

1. Replace the O(n^2 log n) rotation comparator with a prefix-doubling suffix array builder for O(n log n) BWT on large blocks.
2. Add zero-run-length encoding (RUNA/RUNB bijective base-2 encoding) as used in bzip2 after MTF.
3. Connect `bwt_encode -> mtf_encode -> rANS/Huffman` and compare compression ratios against LZ4 on English prose.
4. Verify `bwt_decode` rejects out-of-range `primary_idx` values cleanly with a `Result`.

### Progressive Hints

<details><summary>Hint 1</summary>

Compute `last_col[row] = input[(start + n - 1) % n]` and record `primary_idx = row` where `start == 0`.

</details>
<details><summary>Hint 2</summary>

Build `lf[i] = starts[b] + seen[b]` where `starts` is the cumulative histogram of `last_col`, then walk backward from `primary_idx` filling `out[n-1]` down to `out[0]`.

</details>
<details><summary>Hint 3</summary>

In MTF encode and decode, `alphabet[..=pos].rotate_right(1)` cleanly shifts the accessed byte to index `0` in one slice operation.

</details>

### References

- M. Burrows & D. J. Wheeler, 'A Block-Sorting Lossless Data Compression Algorithm' (DEC SRC RR-124, 1994)
- J. Seward, 'bzip2 and libbzip2' technical documentation
- G. Manzini, 'An Analysis of the Burrows-Wheeler Transform' (JACM, 2001)

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-09 && ./catalogue/project_grader/pgrade grade --project ALG-09`

---

<a id="alg-10-aes-gcm-chacha20-poly1305-aead"></a>

## ALG-10 — AES-GCM & ChaCha20-Poly1305 AEAD

**ID:** `alg_10_aes_gcm_chacha20_poly1305_aead` | **Primary Stack:** `std, subtle` | **Time Budget:** `1500 ms`

Implement the world's two dominant symmetric authenticated ciphers with constant-time execution and NIST/RFC test vector compliance.

- **Core Concepts:** Bitsliced/constant-time AES SubBytes & MixColumns, GF(2128) GHASH, and ChaCha20 quarter-rounds.
- **Stretch:** pass the Wycheproof cryptographic edge-case test vectors.
- **Architecture:** Implement the RFC 8439 ChaCha20 stream cipher core: the ARX `quarter_round` (add-rotate-XOR with rotation constants 16, 12, 8, 7), the 16-word initial matrix (`constants || key || counter || nonce`), 10 double-rounds (4 column + 4 diagonal quarter-rounds), feedforward addition, little-endian serialization, and multi-block XOR encryption.
- **Starter / Tests / Reference:** [`templates/alg/alg_10_aes_gcm_chacha20_poly1305_aead.rs`](../templates/alg/alg_10_aes_gcm_chacha20_poly1305_aead.rs) · [`tests/alg/alg_10_aes_gcm_chacha20_poly1305_aead.rs`](../tests/alg/alg_10_aes_gcm_chacha20_poly1305_aead.rs) · [`solutions/alg/alg_10_aes_gcm_chacha20_poly1305_aead.rs`](../solutions/alg/alg_10_aes_gcm_chacha20_poly1305_aead.rs)

### Exercises

1. Implement the RFC 8439 Poly1305 one-time MAC modulo `2^130 - 5` using 5 radix-`2^26` limbs or `u128` arithmetic.
2. Combine ChaCha20 and Poly1305 into the full AEAD construction and verify the RFC 8439 Section 2.8.2 test vector.
3. Add XChaCha20 (HChaCha20 subkey derivation) to support random 192-bit nonces safely.
4. Verify ciphertext integrity by checking tag comparison in constant time and rejecting any single-bit flip in AAD or ciphertext.

### Progressive Hints

<details><summary>Hint 1</summary>

Use `wrapping_add` and `rotate_left` on `u32` everywhere so arithmetic matches the 32-bit modular spec in both debug and release builds.

</details>
<details><summary>Hint 2</summary>

Always save the initial 16-word matrix before the 20 rounds and add it back word-for-word afterward; omitting the feedforward breaks invertibility resistance and test vectors.

</details>
<details><summary>Hint 3</summary>

Parse key and nonce bytes with `u32::from_le_bytes` and serialize the final block with `to_le_bytes`.

</details>

### References

- Y. Nir & A. Langley, 'ChaCha20 and Poly1305 for IETF Protocols' (RFC 8439, 2018)
- D. J. Bernstein, 'ChaCha, a variant of Salsa20' (2008)
- Google, 'Wycheproof Cryptographic Test Vectors'

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-10 && ./catalogue/project_grader/pgrade grade --project ALG-10`

---

<a id="alg-11-rsa-cryptosystem-miller-rabin"></a>

## ALG-11 — RSA Cryptosystem & Miller-Rabin Primality

**ID:** `alg_11_rsa_cryptosystem_miller_rabin` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Build an arbitrary-precision unsigned big-integer engine to generate 2048-bit probable primes and perform RSA-OAEP / RSA-PSS.

- **Core Concepts:** Limb-based bigint arithmetic, Montgomery modular exponentiation, Extended Euclidean GCD, and CRT speedup.
- **Stretch:** implement Karatsuba multiplication to accelerate 4096-bit key generation.
- **Architecture:** Provide overflow-free 64-bit modular arithmetic (`mod_mul`, `mod_pow`, `mod_inv`) using `u128`/`i128` intermediates, paired with deterministic Miller-Rabin primality testing using the 12 prime witness bases `[2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37]`, mathematically proven exact for every integer `n < 2^64`.
- **Starter / Tests / Reference:** [`templates/alg/alg_11_rsa_cryptosystem_miller_rabin.rs`](../templates/alg/alg_11_rsa_cryptosystem_miller_rabin.rs) · [`tests/alg/alg_11_rsa_cryptosystem_miller_rabin.rs`](../tests/alg/alg_11_rsa_cryptosystem_miller_rabin.rs) · [`solutions/alg/alg_11_rsa_cryptosystem_miller_rabin.rs`](../solutions/alg/alg_11_rsa_cryptosystem_miller_rabin.rs)

### Exercises

1. Verify `is_prime_u64` against a Sieve of Eratosthenes over `[0, 1_000_000]` to confirm zero false positives or negatives.
2. Extend `mod_pow` with a small fixed-size `U256` or `U512` bigint type so you can test 256-bit RSA key generation.
3. Implement Pollard's rho factorization using `mod_mul` and GCD to factor arbitrary 64-bit semiprimes.
4. Add CRT-accelerated RSA decryption (`m_p`, `m_q`, Garner's recombination) and measure the speedup.

### Progressive Hints

<details><summary>Hint 1</summary>

Handle `modulus == 1` returning `0` in `mod_pow`, and reduce `base %= modulus` before entering the binary exponentiation loop.

</details>
<details><summary>Hint 2</summary>

In `mod_inv`, run the Extended Euclidean Algorithm in `i128` so subtraction cannot underflow, and normalize the result with `rem_euclid(modulus as i128)`.

</details>
<details><summary>Hint 3</summary>

Factor `n - 1 = d * 2^s` with `n - 1`'s `trailing_zeros()`, then check `x == 1 || x == n - 1` before squaring up to `s - 1` times.

</details>

### References

- G. L. Miller, 'Riemann's Hypothesis and Tests for Primality' (JCSS, 1976)
- M. O. Rabin, 'Probabilistic Algorithm for Testing Primality' (J. Number Theory, 1980)
- J. Sorenson & J. Webster, 'Strong Pseudoprimes to Twelve Prime Bases' (Math. Comp., 2017)

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-11 && ./catalogue/project_grader/pgrade grade --project ALG-11`

---

<a id="alg-12-elliptic-curve-diffie-hellman"></a>

## ALG-12 — Elliptic Curve Diffie-Hellman (X25519 / Ed25519)

**ID:** `alg_12_elliptic_curve_diffie_hellman` | **Primary Stack:** `std, subtle` | **Time Budget:** `1500 ms`

Implement Curve25519 scalar multiplication and Ed25519 digital signatures over the prime field 2255 − 19.

- **Core Concepts:** Radix-251 field-element limbs, constant-time Montgomery ladder with conditional swaps, and point compression.
- **Stretch:** verify interoperability with ring or OpenSSL keys.
- **Architecture:** Implement prime-field arithmetic modulo `p = 2^255 - 19` using 16 signed `i64` limbs in radix `2^16` (TweetNaCl representation). Reduction folds multiples of `2^256` using `2^256 ≡ 38 (mod p)`, avoiding heap allocation and overflow. Scalar multiplication implements the RFC 7748 constant-time X25519 Montgomery ladder with branchless bitwise conditional swaps (`sel25519`) and Fermat inversion `a^(p - 2) mod p`.
- **Starter / Tests / Reference:** [`templates/alg/alg_12_elliptic_curve_diffie_hellman.rs`](../templates/alg/alg_12_elliptic_curve_diffie_hellman.rs) · [`tests/alg/alg_12_elliptic_curve_diffie_hellman.rs`](../tests/alg/alg_12_elliptic_curve_diffie_hellman.rs) · [`solutions/alg/alg_12_elliptic_curve_diffie_hellman.rs`](../solutions/alg/alg_12_elliptic_curve_diffie_hellman.rs)

### Exercises

1. Verify the 1,000-iteration and 1,000,000-iteration iterated X25519 test vectors from RFC 7748 Section 5.2.
2. Replace the naive Fermat inversion loop with the optimized 254-squaring, 11-multiplication addition chain for Curve25519.
3. Add low-order point rejection by checking whether the computed shared secret is all zeros in constant time.
4. Explore converting limbs to radix-`2^51` (`[u64; 5]`) using `u128` intermediates and benchmark scalar multiplication latency.

### Progressive Hints

<details><summary>Hint 1</summary>

Clamp the scalar per RFC 7748 (`k[0] &= 248; k[31] &= 127; k[31] |= 64`) and mask off bit 255 of the incoming `u`-coordinate (`o[15] &= 0x7FFF`).

</details>
<details><summary>Hint 2</summary>

Run carry propagation (`car25519`) twice after multiplication and three times before canonical serialization; subtract `p` conditionally twice to map `[0, 2p)` into `[0, p)`.

</details>
<details><summary>Hint 3</summary>

In the Montgomery ladder, keep `swap ^= kt` before calling `sel25519` and finish with a final unswap using `swap` before computing `x2 * z2^-1`.

</details>

### References

- A. Langley, M. Hamburg, S. Turner, 'Elliptic Curves for Security' (RFC 7748, 2016)
- D. J. Bernstein, 'Curve25519: New Diffie-Hellman Speed Records' (PKC, 2006)
- D. J. Bernstein et al., 'TweetNaCl: A Crypto Library in 100 Tweets' (2014)

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-12 && ./catalogue/project_grader/pgrade grade --project ALG-12`

---

<a id="alg-13-sha-256-keccak-sha-3-blake3"></a>

## ALG-13 — SHA-256, Keccak (SHA-3) & BLAKE3

**ID:** `alg_13_sha_256_keccak_sha_3_blake3` | **Primary Stack:** `std, wide` | **Time Budget:** `1500 ms`

Implement classic Merkle-Damgård (SHA-256), sponge-construction (Keccak), and modern SIMD Merkle-tree hashing (BLAKE3).

- **Core Concepts:** Bitwise message schedules, sponge absorb/squeeze phases, and parallel 4-way/8-way SIMD chunk hashing.
- **Stretch:** match official BLAKE3 test vectors and benchmark multi-GB/s throughput.
- **Architecture:** Implement streaming FIPS 180-4 SHA-256 over the Merkle-Damgård construction. `Sha256` buffers incoming data into 64-byte blocks, expands each block into a 64-word message schedule with `σ0`/`σ1` rotations and shifts, runs 64 rounds using `Σ0`, `Σ1`, `Ch`, `Maj`, and round constants `K[0..64]`, and adds the working registers back into the running 8-word digest. `finalize` appends `0x80`, zero-padding, and the 64-bit big-endian bit length.
- **Starter / Tests / Reference:** [`templates/alg/alg_13_sha_256_keccak_sha_3_blake3.rs`](../templates/alg/alg_13_sha_256_keccak_sha_3_blake3.rs) · [`tests/alg/alg_13_sha_256_keccak_sha_3_blake3.rs`](../tests/alg/alg_13_sha_256_keccak_sha_3_blake3.rs) · [`solutions/alg/alg_13_sha_256_keccak_sha_3_blake3.rs`](../solutions/alg/alg_13_sha_256_keccak_sha_3_blake3.rs)

### Exercises

1. Implement the 1-million-`'a'` NIST test vector and verify streaming with 1-byte and 63-byte chunk sizes.
2. Build RFC 2104 HMAC-SHA-256 on top of your `Sha256` struct and validate against RFC 4231 test vectors.
3. Implement SHA-512 (64-bit words, 128-byte blocks, 80 rounds) and compare throughput on 64-bit CPUs.
4. Add a Keccak-f[1600] permutation sponge to implement SHA3-256 and compare its padding rules (`0x06..0x80`) against SHA-256.

### Progressive Hints

<details><summary>Hint 1</summary>

Check `if self.buf_len > 56` *after* appending `0x80`: when true, zero-pad and compress the current block first, then write the 64-bit length into a fresh block.

</details>
<details><summary>Hint 2</summary>

Double-check the difference between message-schedule lowercase `σ0` (rotr 7, rotr 18, shr 3) / `σ1` (rotr 17, rotr 19, shr 10) and compression uppercase `Σ0` (rotr 2, rotr 13, rotr 22) / `Σ1` (rotr 6, rotr 11, rotr 25).

</details>
<details><summary>Hint 3</summary>

Use `u32::wrapping_add` throughout and serialize the final 8 words with `to_be_bytes()`.

</details>

### References

- NIST, 'Secure Hash Standard (SHS)' (FIPS PUB 180-4, 2015)
- NIST, 'SHA-3 Standard: Permutation-Based Hash and Extendable-Output Functions' (FIPS PUB 202, 2015)
- J. O'Connor et al., 'BLAKE3: One Function, Fast Everywhere' (2020)

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-13 && ./catalogue/project_grader/pgrade grade --project ALG-13`

---

<a id="alg-14-reed-solomon-ldpc-error-correcting"></a>

## ALG-14 — Reed-Solomon & LDPC Error-Correcting Codes

**ID:** `alg_14_reed_solomon_ldpc_error_correcting` | **Primary Stack:** `std, wide` | **Time Budget:** `1500 ms`

Encode and recover corrupted data across noisy channels using polynomial syndromes (Reed- Solomon) and sparse belief propagation (LDPC).

- **Core Concepts:** GF(28) log/antilog tables, Berlekamp-Massey / Chien search error locators, and log- likelihood ratio updates.
- **Stretch:** build a QR-code error-correction decoder that repairs damaged symbols.
- **Architecture:** Implement `GF(2^8)` arithmetic modulo the QR/AES-style primitive polynomial `0x11d` (`x^8 + x^4 + x^3 + x^2 + 1`), where addition is XOR, multiplication is shift-and-reduce, and multiplicative inversion uses Fermat's theorem `a^254`. Build the monic generator polynomial `G(x) = prod(x - 2^i)`, compute systematic parity bytes via polynomial long division, and expose `rs_syndromes` to evaluate codewords at the generator roots.
- **Starter / Tests / Reference:** [`templates/alg/alg_14_reed_solomon_ldpc_error_correcting.rs`](../templates/alg/alg_14_reed_solomon_ldpc_error_correcting.rs) · [`tests/alg/alg_14_reed_solomon_ldpc_error_correcting.rs`](../tests/alg/alg_14_reed_solomon_ldpc_error_correcting.rs) · [`solutions/alg/alg_14_reed_solomon_ldpc_error_correcting.rs`](../solutions/alg/alg_14_reed_solomon_ldpc_error_correcting.rs)

### Exercises

1. Precompute 256-entry `exp`/`log` lookup tables for `GF(2^8)` to turn `gf_mul` and `gf_inv` into O(1) table lookups.
2. Implement Berlekamp-Massey to find the error-locator polynomial `Λ(x)` from non-zero syndromes.
3. Add Chien search and Forney's algorithm to locate and repair up to `nsym / 2` corrupted bytes anywhere in the codeword.
4. Test encoding and error recovery against a real QR code version 1-L block (19 data + 7 ECC bytes).

### Progressive Hints

<details><summary>Hint 1</summary>

In `gf_mul`, capture `let carry = a & 0x80 != 0` *before* shifting `a <<= 1`, then XOR with `0x1d` when `carry` is set.

</details>
<details><summary>Hint 2</summary>

Remember that in characteristic 2, subtraction equals addition (XOR), so `(x - root)` is represented as `[1, root]`.

</details>
<details><summary>Hint 3</summary>

Evaluating syndromes at `2^0, 2^1, ..., 2^(nsym-1)` via Horner's method must produce all zeros for every uncorrupted codeword.

</details>

### References

- I. S. Reed & G. Solomon, 'Polynomial Codes over Certain Finite Fields' (J. SIAM, 1960)
- J. L. Massey, 'Shift-Register Synthesis and BCH Decoding' (IEEE Trans. Info. Theory, 1969)
- ISO/IEC 18004, 'QR Code Bar Code Symbology Specification'

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-14 && ./catalogue/project_grader/pgrade grade --project ALG-14`

---

<a id="alg-15-viterbi-baum-welch-hidden-markov"></a>

## ALG-15 — Viterbi & Baum-Welch (Hidden Markov Models)

**ID:** `alg_15_viterbi_baum_welch_hidden_markov` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Infer the most likely hidden state sequence (Viterbi) and train HMM transition/emission probabilities from unlabeled sequences (Baum-Welch).

- **Core Concepts:** Log-space probability arithmetic (log-sum-exp) to prevent floating-point underflow, and forward-backward DP tables.
- **Stretch:** apply your HMM to part-of-speech tagging or noisy Morse-code decoding.
- **Architecture:** Parameterize Hidden Markov Models directly in natural-log probability space (`start_log`, `trans_log`, `emit_log`) so products become additions and probabilities never underflow to `0.0` on long sequences. `viterbi` tracks the maximizing predecessor index at each `(time, state)` pair and backtracks the optimal hidden path; `forward_log_prob` aggregates all paths using a shift-stabilized `log_sum_exp`.
- **Starter / Tests / Reference:** [`templates/alg/alg_15_viterbi_baum_welch_hidden_markov.rs`](../templates/alg/alg_15_viterbi_baum_welch_hidden_markov.rs) · [`tests/alg/alg_15_viterbi_baum_welch_hidden_markov.rs`](../tests/alg/alg_15_viterbi_baum_welch_hidden_markov.rs) · [`solutions/alg/alg_15_viterbi_baum_welch_hidden_markov.rs`](../solutions/alg/alg_15_viterbi_baum_welch_hidden_markov.rs)

### Exercises

1. Implement the log-space Backward algorithm (`beta`) and verify `log_sum_exp(alpha[t] + beta[t])` equals `forward_log_prob` at every time step `t`.
2. Add the Baum-Welch (EM) training loop to re-estimate `start_log`, `trans_log`, and `emit_log` from unlabeled sequences.
3. Extend the model to reject invalid observation indices or unnormalized transition rows with a typed error.
4. Apply your Viterbi decoder to recover hidden states from a noisy synthetic binary Gilbert-Elliott channel.

### Progressive Hints

<details><summary>Hint 1</summary>

In `log_sum_exp`, subtract the maximum finite element before calling `.exp()` and guard against all-`-inf` slices so you never compute `inf - inf = NaN`.

</details>
<details><summary>Hint 2</summary>

Swap two 1D score buffers (`prev_dp`, `curr_dp`) across time steps; only the integer `backptr` table needs `O(T * S)` storage.

</details>
<details><summary>Hint 3</summary>

Sanity-check that `forward_log_prob(obs) >= viterbi(obs).1` always holds, since the sum of all path probabilities bounds the single best path.

</details>

### References

- A. J. Viterbi, 'Error Bounds for Convolutional Codes and an Asymptotically Optimum Decoding Algorithm' (IEEE TIT, 1967)
- L. R. Rabiner, 'A Tutorial on Hidden Markov Models and Selected Applications in Speech Recognition' (Proc. IEEE, 1989)
- L. E. Baum et al., 'A Maximization Technique Occurring in the Statistical Analysis of Probabilistic Functions of Markov Chains' (1970)

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-15 && ./catalogue/project_grader/pgrade grade --project ALG-15`

---

<a id="alg-16-kalman-filter-ekf-particle-filter"></a>

## ALG-16 — Kalman Filter, EKF & Particle Filter

**ID:** `alg_16_kalman_filter_ekf_particle_filter` | **Primary Stack:** `std or nalgebra` | **Time Budget:** `1500 ms`

Estimate hidden physical states (position, velocity, orientation) from noisy sensor measurements using optimal Bayesian filtering.

- **Core Concepts:** Fixed-size const-generic matrix math, covariance prediction/update steps, Jacobian linearization, and systematic resampling.
- **Stretch:** fuse noisy GPS + IMU tracks into a smooth 2D/3D trajectory.
- **Architecture:** Represent the scalar Gaussian belief state as `Kalman1D { mean, variance }`. `predict` propagates the mean by the control delta and adds process noise variance; `update` computes the optimal Kalman gain `K = P / (P + R)` minimizing posterior variance, shifts the mean toward the innovation `(z - mean)`, and contracts variance via `P *= (1 - K)`.
- **Starter / Tests / Reference:** [`templates/alg/alg_16_kalman_filter_ekf_particle_filter.rs`](../templates/alg/alg_16_kalman_filter_ekf_particle_filter.rs) · [`tests/alg/alg_16_kalman_filter_ekf_particle_filter.rs`](../tests/alg/alg_16_kalman_filter_ekf_particle_filter.rs) · [`solutions/alg/alg_16_kalman_filter_ekf_particle_filter.rs`](../solutions/alg/alg_16_kalman_filter_ekf_particle_filter.rs)

### Exercises

1. Generalize to a 2D constant-velocity Kalman filter tracking `[position, velocity]` with a `2x2` covariance matrix.
2. Implement the Joseph stabilized covariance update `P = (I - KH) P (I - KH)^T + K R K^T` to preserve symmetry and positive definiteness.
3. Add an Extended Kalman Filter (EKF) update step for a nonlinear range/bearing sensor using analytical Jacobians.
4. Implement a 1D bootstrap Particle Filter with systematic resampling and compare it against `Kalman1D` on non-Gaussian noise.

### Progressive Hints

<details><summary>Hint 1</summary>

Guard the degenerate case `self.variance + measurement_var == 0.0` so a zero-uncertainty state plus exact measurement never divides by zero.

</details>
<details><summary>Hint 2</summary>

Check the limiting behavior: `measurement_var == 0` yields `K = 1` (trust sensor completely), while `measurement_var -> ∞` yields `K -> 0` (trust prediction).

</details>
<details><summary>Hint 3</summary>

Notice that the posterior variance strictly decreases on every update with positive finite `measurement_var`.

</details>

### References

- R. E. Kalman, 'A New Approach to Linear Filtering and Prediction Problems' (J. Basic Eng., 1960)
- G. Welch & G. Bishop, 'An Introduction to the Kalman Filter' (UNC TR 95-041)
- S. Thrun, W. Burgard, D. Fox, 'Probabilistic Robotics' (MIT Press, 2005)

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-16 && ./catalogue/project_grader/pgrade grade --project ALG-16`

---

<a id="alg-17-simplex-interior-point-linear"></a>

## ALG-17 — Simplex & Interior-Point Linear Programming

**ID:** `alg_17_simplex_interior_point_linear` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Solve constrained linear optimization problems (resource allocation, network flow, scheduling) using the Revised Simplex method.

- **Core Concepts:** Two-phase feasibility tableaux, Bland's anti-cycling pivot rule, and primal-dual optimality certificates.
- **Stretch:** add Branch-and-Bound to solve Mixed-Integer Linear Programs (MILP).
- **Architecture:** Encode standard-form maximization LPs (`max c^T x`, `Ax <= b`, `x >= 0`, `b >= 0`) into a dense `(m + 1) x (n + m + 1)` tableau with initial slack basis `[n..n+m]`. Each pivot selects the entering variable and leaving row using Bland's anti-cycling rule (smallest variable index on both entering column and ratio-test tie breaks), performs Gauss-Jordan elimination, and terminates at `Optimal` or `Unbounded`.
- **Starter / Tests / Reference:** [`templates/alg/alg_17_simplex_interior_point_linear.rs`](../templates/alg/alg_17_simplex_interior_point_linear.rs) · [`tests/alg/alg_17_simplex_interior_point_linear.rs`](../tests/alg/alg_17_simplex_interior_point_linear.rs) · [`solutions/alg/alg_17_simplex_interior_point_linear.rs`](../solutions/alg/alg_17_simplex_interior_point_linear.rs)

### Exercises

1. Implement Phase I Simplex with artificial variables so arbitrary `b[i] < 0` and equality (`=`) constraints are handled cleanly.
2. Verify strong duality by reading the dual shadow prices from the slack columns of the optimal objective row and checking `b^T y == c^T x`.
3. Test your solver on Klee-Minty cubes and Beale's classic cycling example to confirm Bland's rule always terminates.
4. Build a minimal Branch-and-Bound wrapper to solve small 0-1 knapsack Mixed-Integer Linear Programs.

### Progressive Hints

<details><summary>Hint 1</summary>

Put `-c[j]` in the bottom objective row so improving directions are strictly negative (`tab[m][j] < -EPS`) and the RHS bottom corner holds the current objective value directly.

</details>
<details><summary>Hint 2</summary>

Apply a small tolerance `EPS = 1e-9` on reduced costs, positive pivot denominators, and ratio tie-breaking to avoid floating-point cycling.

</details>
<details><summary>Hint 3</summary>

When reading out the optimal primal vector, only basic variables with index `< n` contribute; non-basic decision variables remain `0.0`.

</details>

### References

- G. B. Dantzig, 'Linear Programming and Extensions' (Princeton University Press, 1963)
- R. G. Bland, 'New Finite Pivoting Rules for the Simplex Method' (Mathematics of Operations Research, 1977)
- R. J. Vanderbei, 'Linear Programming: Foundations and Extensions' (Springer)

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-17 && ./catalogue/project_grader/pgrade grade --project ALG-17`

---

<a id="alg-18-backpropagation-sgd-adamw"></a>

## ALG-18 — Backpropagation, SGD & AdamW Optimizer

**ID:** `alg_18_backpropagation_sgd_adamw` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Implement reverse-mode automatic differentiation over a computation graph with momentum, RMSProp, and decoupled weight-decay AdamW.

- **Core Concepts:** Topological gradient accumulation, numerical finite-difference gradient checking, and cosine learning-rate schedules.
- **Stretch:** train a small neural network to 98%+ accuracy on MNIST from scratch.
- **Architecture:** Use an append-only arena `Tape` of scalar `Node { value, op }` entries indexed by `Var(usize)`—eliminating `Rc<RefCell<...>>` overhead and guaranteeing topological order. `backward` initializes `grads[root] = 1.0` and sweeps backward from `root` to `0`, accumulating local partial derivatives via `+=` so shared fan-out nodes sum cleanly. `AdamW` keeps first/second moment vectors `m`, `v` and applies decoupled weight decay before the bias-corrected Adam step.
- **Starter / Tests / Reference:** [`templates/alg/alg_18_backpropagation_sgd_adamw.rs`](../templates/alg/alg_18_backpropagation_sgd_adamw.rs) · [`tests/alg/alg_18_backpropagation_sgd_adamw.rs`](../tests/alg/alg_18_backpropagation_sgd_adamw.rs) · [`solutions/alg/alg_18_backpropagation_sgd_adamw.rs`](../solutions/alg/alg_18_backpropagation_sgd_adamw.rs)

### Exercises

1. Add `exp`, `ln`, and `div` ops to `Tape` and validate every gradient against central finite differences.
2. Add a cosine annealing learning-rate schedule with linear warmup and test convergence on a small XOR MLP.
3. Compare L2-regularized Adam vs. decoupled AdamW on an ill-conditioned quadratic with high weight decay.
4. Zero or reuse a tape between training steps and measure allocation overhead for 10,000 steps.

### Progressive Hints

<details><summary>Hint 1</summary>

Because every node is appended after its inputs, iterating `(0..=root.0).rev()` visits every node strictly after all nodes that depend on it.

</details>
<details><summary>Hint 2</summary>

Always *add* (`+=`) into parent gradients instead of overwriting (`=`), or expressions like `x * x + x` will lose gradient paths.

</details>
<details><summary>Hint 3</summary>

In `AdamW::step`, decay `params[i]` directly by `lr * weight_decay * params[i]` without mixing weight decay into the gradient `g` fed to `m` and `v`.

</details>

### References

- D. E. Rumelhart, G. E. Hinton, R. J. Williams, 'Learning Representations by Back-Propagating Errors' (Nature, 1986)
- D. P. Kingma & J. Ba, 'Adam: A Method for Stochastic Optimization' (ICLR, 2015)
- I. Loshchilov & F. Hutter, 'Decoupled Weight Decay Regularization' (ICLR, 2019)

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-18 && ./catalogue/project_grader/pgrade grade --project ALG-18`

---

<a id="alg-19-flashattention-io-aware-exact"></a>

## ALG-19 — FlashAttention (IO-Aware Exact Attention)

**ID:** `alg_19_flashattention_io_aware_exact` | **Primary Stack:** `wide / wgpu` | **Time Budget:** `1500 ms`

Re-implement exact scaled dot-product attention in O(N) memory by tiling Q/K/V blocks and maintaining running online-softmax statistics. Standard Transformer attention bottlenecks on GPU memory bandwidth; FlashAttention fuses the entire operation into fast on-chip SRAM tiles.

- **Core Concepts:** Online safe-softmax rescaling, L1/SRAM cache-blocked matrix tiles, and causal masking without materializing N × N matrices.
- **Stretch:** verify bit-close numerical equivalence against naive O(N2) attention.
- **Architecture:** Contrast standard `O(N^2)` scaled dot-product attention (`naive_attention`) with IO-aware tiled `flash_attention_tiled`. The tiled version loops over outer `Q` blocks and inner `K`/`V` blocks without ever allocating an `N x N` score matrix, maintaining per-row running max `m`, running softmax denominator `l`, and unnormalized output accumulator `o_acc`. Each new tile rescales old stats by `exp(m_old - m_new)` and divides by `l` once after all tiles finish.
- **Starter / Tests / Reference:** [`templates/alg/alg_19_flashattention_io_aware_exact.rs`](../templates/alg/alg_19_flashattention_io_aware_exact.rs) · [`tests/alg/alg_19_flashattention_io_aware_exact.rs`](../tests/alg/alg_19_flashattention_io_aware_exact.rs) · [`solutions/alg/alg_19_flashattention_io_aware_exact.rs`](../solutions/alg/alg_19_flashattention_io_aware_exact.rs)

### Exercises

1. Implement FlashAttention-2's loop-order change (outer `Q`, inner `K`/`V` with deferred output scaling) and verify equivalence.
2. Track peak auxiliary memory allocation across increasing `seq_len` (64 to 4096) to verify O(N) vs O(N^2) scaling.
3. Extend the function to accept a batch/multi-head shape `[B, H, N, D]` and an optional additive attention bias mask.
4. Implement the FlashAttention backward pass by storing only the log-sum-exp vector `L = m + ln(l)` and recomputing tiles on the fly.

### Progressive Hints

<details><summary>Hint 1</summary>

Handle the first unmasked tile cleanly by setting `alpha = 0.0` when `m_run[r]` is still `-inf`, avoiding `(-inf) - (-inf) = NaN`.

</details>
<details><summary>Hint 2</summary>

When `causal` is true, skip any `K`/`V` tile where `kv_start > q_end - 1` and mask individual entries where `j > i` before updating `m_tile`.

</details>
<details><summary>Hint 3</summary>

Normalize `o_acc[r]` by `1.0 / l_run[r]` only once after the inner `K`/`V` tile loop completes for that `Q` block.

</details>

### References

- T. Dao, D. Y. Fu, S. Ermon, A. Rudra, C. Ré, 'FlashAttention: Fast and Memory-Efficient Exact Attention with IO-Awareness' (NeurIPS, 2022)
- T. Dao, 'FlashAttention-2: Faster Attention with Better Parallelism and Work Partitioning' (ICLR, 2024)
- M. Milakov & N. Gimelshein, 'Online Normalizer Calculation for Softmax' (arXiv:1805.02867, 2018)

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-19 && ./catalogue/project_grader/pgrade grade --project ALG-19`

---

<a id="alg-20-k-means-dbscan-kd-tree-clustering"></a>

## ALG-20 — K-Means++, DBSCAN & KD-Tree Clustering

**ID:** `alg_20_k_means_dbscan_kd_tree_clustering` | **Primary Stack:** `std, rayon` | **Time Budget:** `1500 ms`

Partition high-dimensional datasets into clusters using D2-weighted K-Means++ initialization and density-based DBSCAN backed by a KD-Tree.

- **Core Concepts:** Spatial KD-Tree radius queries, Lloyd's parallel assignment/update steps, and outlier noise classification.
- **Stretch:** implement color-palette quantization for images using your K- Means++ engine.
- **Architecture:** Combine a self-contained `xorshift64*` PRNG for deterministic `D^2`-weighted K-Means++ centroid seeding with Lloyd's alternating assignment and centroid-update loop. `kmeans_plus_plus_init` caches each point's minimum squared distance to the nearest chosen centroid and samples the next seed proportionally; `kmeans` tracks cluster labels, recomputes arithmetic means, sums total squared error as `inertia`, and stops early once assignments stabilize.
- **Starter / Tests / Reference:** [`templates/alg/alg_20_k_means_dbscan_kd_tree_clustering.rs`](../templates/alg/alg_20_k_means_dbscan_kd_tree_clustering.rs) · [`tests/alg/alg_20_k_means_dbscan_kd_tree_clustering.rs`](../tests/alg/alg_20_k_means_dbscan_kd_tree_clustering.rs) · [`solutions/alg/alg_20_k_means_dbscan_kd_tree_clustering.rs`](../solutions/alg/alg_20_k_means_dbscan_kd_tree_clustering.rs)

### Exercises

1. Implement a KD-Tree supporting radius queries `range_query(point, eps)` and use it to accelerate DBSCAN clustering.
2. Re-seed any empty cluster during Lloyd iterations to the point currently farthest from its assigned centroid.
3. Add Silhouette score evaluation to automatically choose the best `k` across a range of candidates.
4. Use `kmeans` to quantize an RGB image (vec of `[r, g, b]` pixels) into a 16-color palette and inspect the reconstruction error.

### Progressive Hints

<details><summary>Hint 1</summary>

Seed `xorshift64*` with a non-zero fallback if `seed == 0`, because xorshift gets stuck in the all-zero fixed point.

</details>
<details><summary>Hint 2</summary>

Handle the `total == 0.0` edge case in K-Means++ (e.g. duplicate points) by falling back to a uniform pick so sampling never stalls.

</details>
<details><summary>Hint 3</summary>

Guard centroid updates with `if counts[ci] > 0` so an empty cluster does not produce `NaN` from division by zero.

</details>

### References

- D. Arthur & S. Vassilvitskii, 'k-means++: The Advantages of Careful Seeding' (SODA, 2007)
- S. P. Lloyd, 'Least Squares Quantization in PCM' (IEEE Trans. Info. Theory, 1982)
- M. Ester et al., 'A Density-Based Algorithm for Discovering Clusters in Large Spatial Databases with Noise' (KDD, 1996)

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-20 && ./catalogue/project_grader/pgrade grade --project ALG-20`

---

<a id="alg-21-gradient-boosted-decision-trees"></a>

## ALG-21 — Gradient Boosted Decision Trees (XGBoost / LightGBM)

**ID:** `alg_21_gradient_boosted_decision_trees` | **Primary Stack:** `std, rayon` | **Time Budget:** `1500 ms`

Train an ensemble of regularized regression trees using second-order gradient/Hessian split gains and quantile histogram binning.

- **Core Concepts:** Column-wise feature histograms, exact split-gain scoring with L1/L2 penalties, and parallel feature evaluation.
- **Stretch:** evaluate ROC-AUC on a real tabular dataset against standard baselines.
- **Architecture:** Models per-node and per-bin gradient statistics in a compact `GradHess` accumulator with additive/subtractive helpers. `leaf_weight` and `node_score` apply L1 soft-thresholding (`alpha`) and L2 damping (`lambda`), `split_gain` enforces `min_child_hess` and subtracts complexity penalty `gamma`, and `build_histogram` / `find_best_split` / `find_best_split_all` scan prefix-summed feature histograms in linear time.
- **Starter / Tests / Reference:** [`templates/alg/alg_21_gradient_boosted_decision_trees.rs`](../templates/alg/alg_21_gradient_boosted_decision_trees.rs) · [`tests/alg/alg_21_gradient_boosted_decision_trees.rs`](../tests/alg/alg_21_gradient_boosted_decision_trees.rs) · [`solutions/alg/alg_21_gradient_boosted_decision_trees.rs`](../solutions/alg/alg_21_gradient_boosted_decision_trees.rs)

### Exercises

1. Replace equal-width binning in `build_histogram` with weighted quantile sketching using sample Hessians as weights.
2. Build a recursive `TreeNode` builder up to `max_depth` and fit a small ensemble of regression trees with a shrinkage learning rate `eta`.
3. Add missing-value default-direction learning by testing NaN gradients in both the left and right child during the split scan.
4. Evaluate the ensemble on a binary classification dataset using logistic loss gradients (`p - y`) and Hessians (`p * (1 - p)`).

### Progressive Hints

<details><summary>Hint 1</summary>

Apply L1 soft-thresholding symmetrically: subtract `alpha` when `g > alpha`, add `alpha` when `g < -alpha`, and clamp to `0.0` inside `[-alpha, alpha]`.

</details>
<details><summary>Hint 2</summary>

Compute `right = total.sub(left)` in O(1) during the left-to-right histogram scan instead of re-summing the right partition.

</details>
<details><summary>Hint 3</summary>

Only accept a split candidate when both children satisfy `hess >= min_child_hess` and net gain after subtracting `gamma` is strictly positive.

</details>

### References

- Tianqi Chen & Carlos Guestrin, XGBoost: A Scalable Tree Boosting System (KDD 2016)
- Ke et al., LightGBM: A Highly Efficient Gradient Boosting Decision Tree (NeurIPS 2017)
- XGBoost Documentation — Mathematics of Tree Boosting

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-21 && ./catalogue/project_grader/pgrade grade --project ALG-21`

---

<a id="alg-22-monte-carlo-tree-search-mcts-ucb1"></a>

## ALG-22 — Monte Carlo Tree Search (MCTS & UCB1)

**ID:** `alg_22_monte_carlo_tree_search_mcts_ucb1` | **Primary Stack:** `std, rayon` | **Time Budget:** `1500 ms`

Build a game-playing AI engine using Selection (UCB1/PUCT), Expansion, Simulation, and Backpropagation over an arena-allocated search tree.

- **Core Concepts:** Arena node pools, virtual loss for parallel tree search, and generic GameState traits.
- **Stretch:** train a Connect-4 or Hex agent that beats human players cleanly.
- **Architecture:** Stores the search tree in a flat `Vec<Node<M>>` arena referenced by integer indices, eliminating pointer chasing and borrow-checker friction. `mcts_search` runs the four canonical phases (Selection via `ucb1`, single-move Expansion, uniform random Simulation playout, and Backpropagation flipping rewards relative to `player_who_moved`) over any type implementing `GameState`, demonstrated on `TicTacToe`.
- **Starter / Tests / Reference:** [`templates/alg/alg_22_monte_carlo_tree_search_mcts_ucb1.rs`](../templates/alg/alg_22_monte_carlo_tree_search_mcts_ucb1.rs) · [`tests/alg/alg_22_monte_carlo_tree_search_mcts_ucb1.rs`](../tests/alg/alg_22_monte_carlo_tree_search_mcts_ucb1.rs) · [`solutions/alg/alg_22_monte_carlo_tree_search_mcts_ucb1.rs`](../solutions/alg/alg_22_monte_carlo_tree_search_mcts_ucb1.rs)

### Exercises

1. Implement a `Connect4` state implementing `GameState` and benchmark win rate at 500 vs 2,000 iterations.
2. Add RAVE / AMAF (All-Moves-As-First) statistics to accelerate convergence in games with high branching factors.
3. Replace uniform random playouts with a heuristic rollout policy that immediately takes winning moves and blocks threats.
4. Add virtual loss support so multiple worker threads can traverse the arena concurrently.

### Progressive Hints

<details><summary>Hint 1</summary>

Always return `f64::INFINITY` from `ucb1` when `visits == 0` so every expanded child is sampled at least once before exploiting.

</details>
<details><summary>Hint 2</summary>

Record `player_who_moved` on each node at expansion time so backpropagation credits `1.0` to wins by the player who entered that node, `0.5` to draws, and `0.0` to losses.

</details>
<details><summary>Hint 3</summary>

Pick the final root move by highest visit count (robust child) rather than highest average value to avoid noise-inflated rare branches.

</details>

### References

- Browne et al., A Survey of Monte Carlo Tree Search Methods (IEEE TCIAIG 2012)
- Kocsis & Szepesvári, Bandit based Monte-Carlo Planning (ECML 2006)
- Silver et al., Mastering the Game of Go without Human Knowledge (Nature 2017)

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-22 && ./catalogue/project_grader/pgrade grade --project ALG-22`

---

<a id="alg-23-paxos-multi-paxos-distributed"></a>

## ALG-23 — Paxos & Multi-Paxos Distributed Consensus

**ID:** `alg_23_paxos_multi_paxos_distributed` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Implement Leslie Lamport's foundational consensus protocol (Prepare/Promise/Accept/Accepted) as a pure Sans-I/O state machine. Paxos proves that intersecting majority quorums can safely agree on a single value even when messages are delayed, duplicated, or lost.

- **Core Concepts:** Monotonic ballot numbers, majority quorum intersections, leader lease optimization, and deterministic fault simulation.
- **Stretch:** prove safety across 10,000 randomized packet-drop and dueling- proposer schedules.
- **Architecture:** Separates protocol logic cleanly from networking as pure Sans-I/O `Acceptor<V>` and `Proposer<V>` state machines communicating via `PaxosMsg<V>`. Totally ordered `Ballot { round, node_id }` values drive Phase 1 (`Prepare`/`Promise`) and Phase 2 (`Accept`/`Accepted`) over majority quorums (`cluster_size / 2 + 1`), enforcing value adoption from the highest-ballot prior acceptance.
- **Starter / Tests / Reference:** [`templates/alg/alg_23_paxos_multi_paxos_distributed.rs`](../templates/alg/alg_23_paxos_multi_paxos_distributed.rs) · [`tests/alg/alg_23_paxos_multi_paxos_distributed.rs`](../tests/alg/alg_23_paxos_multi_paxos_distributed.rs) · [`solutions/alg/alg_23_paxos_multi_paxos_distributed.rs`](../solutions/alg/alg_23_paxos_multi_paxos_distributed.rs)

### Exercises

1. Write a deterministic network simulator that drops, duplicates, and reorders messages across 5 acceptors and 3 dueling proposers, asserting agreement.
2. Extend single-decree Paxos to Multi-Paxos by indexing acceptor/proposer state per log slot and skipping Phase 1 for a stable leader.
3. Add explicit `Nack { highest_ballot }` messages so preempted proposers immediately retry with a higher round number.
4. Implement log compaction and snapshot transfer for lagging replicas.

### Progressive Hints

<details><summary>Hint 1</summary>

In `Acceptor::handle`, promise strictly greater ballots (`ballot > p`) on `Prepare`, and accept greater-or-equal ballots (`ballot >= p`) on `Accept`.

</details>
<details><summary>Hint 2</summary>

Deduplicate `Promise` and `Accepted` sender IDs inside `Proposer` so replayed or duplicated network packets cannot fabricate a quorum.

</details>
<details><summary>Hint 3</summary>

Once a quorum of `Promise` messages arrives, adopt the value associated with the highest `accepted` ballot across those promises; fall back to the proposer's own value only if all promises returned `None`.

</details>

### References

- Leslie Lamport, Paxos Made Simple (ACM SIGACT News, 2001)
- Leslie Lamport, The Part-Time Parliament (ACM TOCS, 1998)
- Tushar Chandra et al., Paxos Made Live — An Engineering Perspective (PODC 2007)

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-23 && ./catalogue/project_grader/pgrade grade --project ALG-23`

---

<a id="alg-24-consistent-hashing-jump-hash"></a>

## ALG-24 — Consistent Hashing, Jump Hash & Maglev

**ID:** `alg_24_consistent_hashing_jump_hash` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Implement minimal-disruption key-to-node routing: Karger's virtual-node ring, Google's O(ln n) Jump Consistent Hash, and Maglev lookup tables.

- **Core Concepts:** Sorted BTreeMap rings, permutation-table filling, and statistical load-balance variance testing.
- **Stretch:** measure exact key-movement percentages when adding or removing 10% of cluster nodes.
- **Architecture:** Pairs two minimal-disruption routing structures: Google's stateless `jump_consistent_hash` (computing a bucket in `0..num_buckets` in O(ln n) time and O(1) memory via an LCG) and Karger's `HashRing` backed by a sorted `BTreeMap<u64, String>` with configurable virtual nodes per physical host and clockwise wrap-around lookup.
- **Starter / Tests / Reference:** [`templates/alg/alg_24_consistent_hashing_jump_hash.rs`](../templates/alg/alg_24_consistent_hashing_jump_hash.rs) · [`tests/alg/alg_24_consistent_hashing_jump_hash.rs`](../tests/alg/alg_24_consistent_hashing_jump_hash.rs) · [`solutions/alg/alg_24_consistent_hashing_jump_hash.rs`](../solutions/alg/alg_24_consistent_hashing_jump_hash.rs)

### Exercises

1. Implement Google's Maglev consistent hashing lookup table using two independent hashes to generate preference permutations.
2. Add weighted virtual nodes so hosts with higher capacity receive proportionally more ring positions.
3. Measure key-distribution standard deviation across 10,000 keys for 1, 16, 64, and 256 virtual nodes per server.
4. Implement replica selection returning `k` distinct physical nodes walking clockwise around the ring.

### Progressive Hints

<details><summary>Hint 1</summary>

In `jump_consistent_hash`, use wrapping 64-bit multiplication (`2_862_933_555_777_941_757`) and addition of `1`, then compute `j = ((b + 1) as f64 * (f64::from(1u32 << 31) / (((key >> 33) + 1) as f64))) as i64`.

</details>
<details><summary>Hint 2</summary>

Mix FNV-1a with a SplitMix64 finalizer when placing virtual nodes so sequentially named servers (`node-a`, `node-b`) scatter uniformly around the `u64` circle.

</details>
<details><summary>Hint 3</summary>

Use `ring.range(pos..).next().or_else(|| ring.iter().next())` to wrap cleanly from the end of the `BTreeMap` back to the lowest hash slot.

</details>

### References

- John Lamping & Eric Veach, A Fast, Minimal Memory, Consistent Hash Algorithm (arXiv:1406.2294, 2014)
- David Karger et al., Consistent Hashing and Random Trees (STOC 1997)
- Daniel E. Eisenbud et al., Maglev: A Fast and Reliable Software Network Load Balancer (NSDI 2016)

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-24 && ./catalogue/project_grader/pgrade grade --project ALG-24`

---

<a id="alg-25-mapreduce-multi-way-external-merge"></a>

## ALG-25 — MapReduce & Multi-Way External Merge Sort

**ID:** `alg_25_mapreduce_multi_way_external_merge` | **Primary Stack:** `std, rayon` | **Time Budget:** `1500 ms`

Sort and aggregate datasets larger than RAM by partitioning into sorted disk runs, running parallel map/combine phases, and K-way merging.

- **Core Concepts:** Buffered file-run iterators, loser-tree / min-heap K-way merge, and deterministic hash partitioning.
- **Stretch:** sort a 10 GB file using a strict 64 MB memory budget.
- **Architecture:** Uses `std::collections::BinaryHeap` wrapped in `cmp::Reverse` to drive an O(N log K) K-way min-heap merge across pre-sorted iterators. `external_merge_sort` partitions input into bounded sorted runs before calling `k_way_merge`, and `merge_and_reduce` folds adjacent identical keys on the fly to mirror MapReduce's shuffle-and-combine stage.
- **Starter / Tests / Reference:** [`templates/alg/alg_25_mapreduce_multi_way_external_merge.rs`](../templates/alg/alg_25_mapreduce_multi_way_external_merge.rs) · [`tests/alg/alg_25_mapreduce_multi_way_external_merge.rs`](../tests/alg/alg_25_mapreduce_multi_way_external_merge.rs) · [`solutions/alg/alg_25_mapreduce_multi_way_external_merge.rs`](../solutions/alg/alg_25_mapreduce_multi_way_external_merge.rs)

### Exercises

1. Replace the binary min-heap with a tournament loser tree and compare comparison counts for large `K`.
2. Back each run with a `BufReader<File>` writing temporary run files to disk to sort datasets larger than RAM.
3. Add a hash-based partitioner that routes mapped `(K, V)` pairs into `R` independent reducer buckets.
4. Add a combiner pass inside each map run before spilling sorted segments.

### Progressive Hints

<details><summary>Hint 1</summary>

Include `run_idx` as a deterministic tie-breaker in your heap wrapper so equal elements are ordered stably without requiring `V: Ord` in `merge_and_reduce`.

</details>
<details><summary>Hint 2</summary>

Hold the active `(key, acc_value)` outside `out` during `merge_and_reduce` and emit it only when the popped key changes, avoiding awkward in-place value swaps.

</details>
<details><summary>Hint 3</summary>

Pre-allocate the output vector with the sum of run lengths in `k_way_merge` to avoid repeated reallocations.

</details>

### References

- Jeffrey Dean & Sanjay Ghemawat, MapReduce: Simplified Data Processing on Large Clusters (OSDI 2004)
- Donald E. Knuth, The Art of Computer Programming Vol. 3: Sorting and Searching (Section 5.4.1 — Multiway Merging)
- Rust std::collections::BinaryHeap documentation

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-25 && ./catalogue/project_grader/pgrade grade --project ALG-25`

---

<a id="alg-26-myers-diff-patience-diff-engine"></a>

## ALG-26 — Myers Diff & Patience Diff Engine

**ID:** `alg_26_myers_diff_patience_diff_engine` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Compute minimal line-by-line edit scripts (the exact algorithm inside git diff) using Eugene Myers' O(ND) greedy diagonal search.

- **Core Concepts:** Negative-index diagonal arrays, linear-space Hirschberg divide-and-conquer, and unified diff hunk formatting.
- **Stretch:** add Patience Diff anchoring for cleaner human-readable code diffs.
- **Architecture:** Implements Eugene Myers' O(ND) greedy edit-graph search over diagonal indices `k = x - y` stored in an offset vector (`max = n + m`). Snapshots each frontier `V` vector into `trace`, then backtracks from `(n, m)` to `(0, 0)` emitting `Equal`, `Insert`, and `Delete` edits. `diff_lines` adapts the generic slice engine to UTF-8 line diffs.
- **Starter / Tests / Reference:** [`templates/alg/alg_26_myers_diff_patience_diff_engine.rs`](../templates/alg/alg_26_myers_diff_patience_diff_engine.rs) · [`tests/alg/alg_26_myers_diff_patience_diff_engine.rs`](../tests/alg/alg_26_myers_diff_patience_diff_engine.rs) · [`solutions/alg/alg_26_myers_diff_patience_diff_engine.rs`](../solutions/alg/alg_26_myers_diff_patience_diff_engine.rs)

### Exercises

1. Upgrade backtracking to Hirschberg's linear-space divide-and-conquer Myers variant so large files use O(N + M) memory.
2. Format the emitted edit script as standard unified diff hunks (`@@ -l,s +l,s @@`) with configurable context lines.
3. Implement Patience Diff anchoring on unique lines before running Myers on the gaps.
4. Add a post-pass that compacts/shifts diff hunks onto blank-line boundaries like `git diff --indent-heuristic`.

### Progressive Hints

<details><summary>Hint 1</summary>

Shift diagonal index `k` by `offset = n + m` so negative diagonals `-d..=d` index safely into a contiguous `Vec<isize>` of length `2 * max + 1`.

</details>
<details><summary>Hint 2</summary>

Choose moving down (`x = v[k + 1]`, insertion) when `k == -d`, or when `k != d && v[k - 1] < v[k + 1]`; otherwise move right (`x = v[k - 1] + 1`, deletion).

</details>
<details><summary>Hint 3</summary>

During backtracking, record diagonal snake moves (`Equal`) while `x > prev_x && y > prev_y`, then emit the single edit step when `d > 0`, and reverse the collected edits at the end.

</details>

### References

- Eugene W. Myers, An O(ND) Difference Algorithm and Its Variations (Algorithmica, 1986)
- James Coglan, The Myers Diff Algorithm: Part 1–3
- Bram Cohen, Patience Diff Advantages (2007)

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-26 && ./catalogue/project_grader/pgrade grade --project ALG-26`

---

<a id="alg-27-aho-corasick-boyer-moore-horspool"></a>

## ALG-27 — Aho-Corasick & Boyer-Moore-Horspool

**ID:** `alg_27_aho_corasick_boyer_moore_horspool` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Implement multi-pattern dictionary scanning in a single O(n + z) pass (Aho-Corasick) alongside sub- linear single-pattern skipping (Boyer-Moore).

- **Core Concepts:** BFS failure-link construction, output-link chains, and 256-entry bad-character shift tables.
- **Stretch:** scan a 100 MB corpus against 10,000 patterns and benchmark throughput.
- **Architecture:** Constructs a byte-indexed flat trie (`Vec<AcNode>`) storing 256-entry transition arrays, BFS failure links, and inherited output lists per state. Root transitions loop back to state 0 for missing bytes so scanning in `find_all` transitions in a single linear pass while emitting all overlapping pattern matches with exact `(pattern_id, start, end)` spans.
- **Starter / Tests / Reference:** [`templates/alg/alg_27_aho_corasick_boyer_moore_horspool.rs`](../templates/alg/alg_27_aho_corasick_boyer_moore_horspool.rs) · [`tests/alg/alg_27_aho_corasick_boyer_moore_horspool.rs`](../tests/alg/alg_27_aho_corasick_boyer_moore_horspool.rs) · [`solutions/alg/alg_27_aho_corasick_boyer_moore_horspool.rs`](../solutions/alg/alg_27_aho_corasick_boyer_moore_horspool.rs)

### Exercises

1. Replace `outputs: Vec<usize>` copying with a linked dictionary-suffix (output link) pointer to keep automaton construction linear in total pattern length.
2. Precompute a full DFA transition table (`goto[state][byte]`) to eliminate the `while next.is_none()` loop during scanning.
3. Add a Boyer-Moore-Horspool single-pattern scanner using a 256-byte bad-character shift table and benchmark it against Aho-Corasick for 1 pattern.
4. Support leftmost-longest and leftmost-first non-overlapping match semantics.

### Progressive Hints

<details><summary>Hint 1</summary>

Set every absent root transition `nodes[0].next[c]` to `Some(0)` before starting the BFS so the failure-link walk always terminates cleanly.

</details>
<details><summary>Hint 2</summary>

When computing `nodes[v].fail`, start at `nodes[u].fail` and follow failure links until a transition on byte `c` exists, then inherit that target's `outputs` vector.

</details>
<details><summary>Hint 3</summary>

Track each pattern's byte length in `patterns_len` so `start = end - patterns_len[pid]` recovers overlapping match offsets immediately.

</details>

### References

- Alfred V. Aho & Margaret J. Corasick, Efficient String Matching: An Aid to Bibliographic Search (CACM, 1975)
- Andrew Gallant, aho-corasick crate design notes (docs.rs/aho-corasick)
- R. Nigel Horspool, Practical Fast Searching in Strings (Software: Practice and Experience, 1980)

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-27 && ./catalogue/project_grader/pgrade grade --project ALG-27`

---

<a id="alg-28-smith-waterman-fm-index-sequence"></a>

## ALG-28 — Smith-Waterman & FM-Index Sequence Aligner

**ID:** `alg_28_smith_waterman_fm_index_sequence` | **Primary Stack:** `std, wide` | **Time Budget:** `1500 ms`

Perform local biological sequence alignment with affine gap penalties (Smith-Waterman) and O(m) exact substring search via an FM-Index.

- **Core Concepts:** Striped SIMD Farrar alignment, wavelet-tree / rank-select bitvectors, and BWT backward search.
- **Stretch:** index a real bacterial genome FASTA file and align 100,000 simulated reads.
- **Architecture:** Flattens the `(n + 1) × (m + 1)` Smith-Waterman dynamic-programming score matrix and backpointer table (`Stop`, `Diag`, `Up`, `Left`) into contiguous `Vec` buffers. Clamps every cell at zero to isolate local similarities, tracks the global maximum `(best_i, best_j)`, and traces back until score zero to reconstruct gapped aligned strings and half-open coordinates.
- **Starter / Tests / Reference:** [`templates/alg/alg_28_smith_waterman_fm_index_sequence.rs`](../templates/alg/alg_28_smith_waterman_fm_index_sequence.rs) · [`tests/alg/alg_28_smith_waterman_fm_index_sequence.rs`](../tests/alg/alg_28_smith_waterman_fm_index_sequence.rs) · [`solutions/alg/alg_28_smith_waterman_fm_index_sequence.rs`](../solutions/alg/alg_28_smith_waterman_fm_index_sequence.rs)

### Exercises

1. Upgrade linear gap scoring to affine gap penalties (Gotoh's three-matrix recurrence with separate gap-open and gap-extend penalties).
2. Add a BLOSUM62 substitution matrix lookup for protein sequence alignment.
3. Implement a BWT + FM-Index exact substring locator using `C` counts and checkpointed `Occ` rank tables.
4. Return the top-K non-overlapping local alignments by masking previously aligned spans.

### Progressive Hints

<details><summary>Hint 1</summary>

Clamp every cell's score to `0` (`Dir::Stop`); that single rule turns global Needleman-Wunsch into local Smith-Waterman.

</details>
<details><summary>Hint 2</summary>

Record `(best_i, best_j)` whenever a cell strictly exceeds `best_score`, and stop traceback as soon as `dp[i][j] == 0`.

</details>
<details><summary>Hint 3</summary>

Push characters onto `rev_a`/`rev_b` during traceback (using `b'-'` for gaps) and reverse both vectors once before returning `LocalAlignment`.

</details>

### References

- Temple F. Smith & Michael S. Waterman, Identification of Common Molecular Subsequences (JMB, 1981)
- Osamu Gotoh, An Improved Algorithm for Matching Biological Sequences (JMB, 1982)
- Paolo Ferragina & Giovanni Manzini, Opportunistic Data Structures with Applications (FOCS 2000)

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-28 && ./catalogue/project_grader/pgrade grade --project ALG-28`

---

<a id="alg-29-baseline-jpeg-encoder-decoder-2d"></a>

## ALG-29 — Baseline JPEG Encoder & Decoder (2D DCT)

**ID:** `alg_29_baseline_jpeg_encoder_decoder_2d` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Encode raw RGB images into valid.jpg files (and decode them back) using YCbCr conversion, 8 × 8 2D DCT, quantization, and Huffman coding.

- **Core Concepts:** Fast separable AAN DCT, zigzag coefficient ordering, DC delta coding, and JFIF marker framing.
- **Stretch:** open your generated.jpg files in any standard browser or image viewer.
- **Architecture:** Implements the orthonormal 8×8 2D Type-II Discrete Cosine Transform (`dct2_8x8`), its exact inverse Type-III transform (`idct2_8x8`), and JPEG's canonical `ZIGZAG_ORDER` permutation (`zigzag_scan` / `zigzag_unscan`) over flat `[f64; 64]` row-major blocks.
- **Starter / Tests / Reference:** [`templates/alg/alg_29_baseline_jpeg_encoder_decoder_2d.rs`](../templates/alg/alg_29_baseline_jpeg_encoder_decoder_2d.rs) · [`tests/alg/alg_29_baseline_jpeg_encoder_decoder_2d.rs`](../tests/alg/alg_29_baseline_jpeg_encoder_decoder_2d.rs) · [`solutions/alg/alg_29_baseline_jpeg_encoder_decoder_2d.rs`](../solutions/alg/alg_29_baseline_jpeg_encoder_decoder_2d.rs)

### Exercises

1. Exploit separability by factoring the 2D DCT into eight 1D row DCTs followed by eight 1D column DCTs (reducing operations from O(N^4) to O(N^3)).
2. Implement JPEG luminance/chrominance quantization tables and measure PSNR vs zeroed AC coefficient ratio.
3. Add run-length encoding for zero AC coefficients and differential coding for DC terms after zigzag scanning.
4. Emit a minimal valid JFIF/JPEG byte stream with `SOI`, `DQT`, `SOF0`, `DHT`, `SOS`, and `EOI` markers.

### Progressive Hints

<details><summary>Hint 1</summary>

Use scaling factor `alpha(0) = FRAC_1_SQRT_2` and `alpha(k) = 1.0` for `k > 0`, multiplied by `0.25` in both DCT and IDCT to make the transform strictly orthonormal (preserving Parseval energy).

</details>
<details><summary>Hint 2</summary>

In `dct2_8x8`, sum over spatial `(x, y)` weighted by `cos((2x+1)u*PI/16) * cos((2y+1)v*PI/16)`; in `idct2_8x8`, move `alpha(u) * alpha(v)` inside the frequency sum.

</details>
<details><summary>Hint 3</summary>

Make `zigzag_scan` read `block[ZIGZAG_ORDER[dst]]` and `zigzag_unscan` write `out[ZIGZAG_ORDER[src]] = scanned[src]`.

</details>

### References

- ITU-T T.81 / ISO/IEC 10918-1, Digital Compression and Coding of Continuous-Tone Still Images (JPEG)
- N. Ahmed, T. Natarajan & K. R. Rao, Discrete Cosine Transform (IEEE Trans. Computers, 1974)
- Y. Arai, T. Agui & M. Nakajima, A Fast DCT-SQ Scheme for Images (1988)

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-29 && ./catalogue/project_grader/pgrade grade --project ALG-29`

---

<a id="alg-30-bresenham-xiaolin-wu-scanline"></a>

## ALG-30 — Bresenham, Xiaolin Wu & Scanline Rasterizer

**ID:** `alg_30_bresenham_xiaolin_wu_scanline` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Draw crisp integer lines, circles, anti-aliased segments, and perspective-correct barycentric triangles directly into a raw pixel buffer.

- **Core Concepts:** Fixed-point integer error accumulators, edge-function half-space tests, and Z-buffer depth interpolation.
- **Stretch:** render a textured 3D.obj mesh in pure software with zero GPU calls.
- **Architecture:** Provides pure integer rasterization primitives using zero floating-point arithmetic: `bresenham_line` generalizes Bresenham's error accumulator across all 8 octants with unified signed step directions `(sx, sy)`, and `midpoint_circle` generates the first octant with decision variable `d = 1 - r` and mirrors points across all 8 symmetries into a deduplicated `BTreeSet`.
- **Starter / Tests / Reference:** [`templates/alg/alg_30_bresenham_xiaolin_wu_scanline.rs`](../templates/alg/alg_30_bresenham_xiaolin_wu_scanline.rs) · [`tests/alg/alg_30_bresenham_xiaolin_wu_scanline.rs`](../tests/alg/alg_30_bresenham_xiaolin_wu_scanline.rs) · [`solutions/alg/alg_30_bresenham_xiaolin_wu_scanline.rs`](../solutions/alg/alg_30_bresenham_xiaolin_wu_scanline.rs)

### Exercises

1. Implement Xiaolin Wu's anti-aliased line algorithm returning `(x, y, coverage)` tuples for smooth edges.
2. Add a scanline barycentric triangle rasterizer with perspective-correct attribute interpolation and a Z-buffer.
3. Write a PPM (`P6`) image exporter to visually inspect rasterized lines, circles, and triangles.
4. Implement Cohen-Sutherland or Liang-Barsky viewport clipping before rasterization.

### Progressive Hints

<details><summary>Hint 1</summary>

For all-octant Bresenham, store `dx = (x1 - x0).abs()`, `dy = -(y1 - y0).abs()`, and `err = dx + dy`, then compare `e2 = 2 * err` against both `dy` and `dx` independently.

</details>
<details><summary>Hint 2</summary>

Stop the loop after pushing `(x0, y0)` when `x0 == x1 && y0 == y1` so degenerate single-point segments emit exactly one pixel.

</details>
<details><summary>Hint 3</summary>

In `midpoint_circle`, increment `y` every step, add `2 * y + 1` when `d < 0`, or decrement `x` and add `2 * (y - x) + 1` otherwise, while `x >= y`.

</details>

### References

- Jack E. Bresenham, Algorithm for Computer Control of a Digital Plotter (IBM Systems Journal, 1965)
- Jack E. Bresenham, A Linear Algorithm for Incremental Digital Display of Circular Arcs (CACM, 1977)
- Xiaolin Wu, An Efficient Antialiasing Technique (SIGGRAPH 1991)

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-30 && ./catalogue/project_grader/pgrade grade --project ALG-30`

---

<a id="alg-31-marching-cubes-dual-contouring"></a>

## ALG-31 — Marching Cubes & Dual Contouring

**ID:** `alg_31_marching_cubes_dual_contouring` | **Primary Stack:** `glam, rayon` | **Time Budget:** `1500 ms`

Extract watertight 3D triangle meshes from volumetric Signed Distance Fields (SDFs) while preserving sharp geometric creases via Dual Contouring.

- **Core Concepts:** 256-case edge lookup tables, linear edge interpolation, and Quadratic Error Function (QEF) vertex placement.
- **Stretch:** export extracted meshes to binary STL/PLY files.
- **Architecture:** Implements 2D Marching Squares over a row-major scalar grid: `interpolate_edge` computes clamped linear zero-crossings along cell edges, and `marching_squares` classifies each 4-corner cell into a 4-bit mask covering all 16 configurations, emitting oriented `Segment2` contour edges with center-average saddle disambiguation for ambiguous cases 5 and 10.
- **Starter / Tests / Reference:** [`templates/alg/alg_31_marching_cubes_dual_contouring.rs`](../templates/alg/alg_31_marching_cubes_dual_contouring.rs) · [`tests/alg/alg_31_marching_cubes_dual_contouring.rs`](../tests/alg/alg_31_marching_cubes_dual_contouring.rs) · [`solutions/alg/alg_31_marching_cubes_dual_contouring.rs`](../solutions/alg/alg_31_marching_cubes_dual_contouring.rs)

### Exercises

1. Chain the unordered `Segment2` outputs into closed polyline loops by matching shared edge endpoints.
2. Upgrade saddle disambiguation from center-average to the exact asymptotic decider (hyperbolic bilinear test).
3. Extend the 2D 16-case table to full 3D 256-case Marching Cubes extracting triangle meshes from 3D SDFs.
4. Implement Dual Contouring using Hermite edge normals and a 3×3 QEF solver to preserve sharp corners.

### Progressive Hints

<details><summary>Hint 1</summary>

Guard against flat edges in `interpolate_edge` where `(v1 - v0).abs() < 1e-12` by returning the midpoint `t = 0.5` instead of dividing by zero.

</details>
<details><summary>Hint 2</summary>

Skip cells with mask `0` (all below `iso`) or `15` (all above `iso`) immediately, and compute the four edge crossings once per active cell.

</details>
<details><summary>Hint 3</summary>

Resolve diagonal saddle cases (`mask == 5` and `mask == 10`) using the cell center average `0.25 * (v0 + v1 + v2 + v3)` compared against `iso`.

</details>

### References

- William E. Lorensen & Harvey E. Cline, Marching Cubes: A High Resolution 3D Surface Construction Algorithm (SIGGRAPH 1987)
- Tao Ju et al., Dual Contouring of Hermite Data (SIGGRAPH 2002)
- Paul Bourke, Polygonising a Scalar Field

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-31 && ./catalogue/project_grader/pgrade grade --project ALG-31`

---

<a id="alg-32-bowyer-watson-delaunay"></a>

## ALG-32 — Bowyer-Watson Delaunay Triangulation

**ID:** `alg_32_bowyer_watson_delaunay` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Triangulate arbitrary 2D point clouds incrementally so no point lies inside any triangle's circumcircle, then extract the dual Voronoi diagram.

- **Core Concepts:** Robust exact orientation/incircle predicates, cavity polygon boundary extraction, and super-triangle cleanup.
- **Stretch:** extend to Constrained Delaunay Triangulation (CDT) with fixed obstacle edges.
- **Architecture:** Provides exact integer computational geometry predicates using `i128` intermediates to eliminate floating-point rounding failures: `orient2d` evaluates the 2×2 signed area determinant, `incircle` evaluates the lifted 3×3 paraboloid determinant (auto-flipped for clockwise triangles), and `circumcircle` computes `((cx, cy), r^2)` in `f64` returning `None` for collinear triples.
- **Starter / Tests / Reference:** [`templates/alg/alg_32_bowyer_watson_delaunay.rs`](../templates/alg/alg_32_bowyer_watson_delaunay.rs) · [`tests/alg/alg_32_bowyer_watson_delaunay.rs`](../tests/alg/alg_32_bowyer_watson_delaunay.rs) · [`solutions/alg/alg_32_bowyer_watson_delaunay.rs`](../solutions/alg/alg_32_bowyer_watson_delaunay.rs)

### Exercises

1. Implement the full incremental Bowyer-Watson Delaunay triangulation loop with super-triangle creation, cavity boundary extraction, and cleanup.
2. Extract the dual Voronoi diagram by connecting circumcenters of adjacent Delaunay triangles.
3. Add overflow checks or BigInt fallback so `incircle` remains exact for arbitrary full-range `i64` coordinates.
4. Extend the triangulator to support fixed constraint segments (Constrained Delaunay Triangulation).

### Progressive Hints

<details><summary>Hint 1</summary>

Translate all coordinates relative to `c` in `orient2d` and relative to `d` in `incircle` before multiplying in `i128` to reduce intermediate magnitude and simplify determinants.

</details>
<details><summary>Hint 2</summary>

In `incircle`, check `orient2d(a, b, c)` first: return `0` for degenerate collinear triangles, and negate the determinant if `orient < 0` so strictly-inside tests are always `> 0`.

</details>
<details><summary>Hint 3</summary>

Return squared radius `r2` from `circumcircle` to avoid an unnecessary `sqrt` during Bowyer-Watson bad-triangle checks.

</details>

### References

- Adrian Bowyer, Computing Dirichlet Tessellations (The Computer Journal, 1981)
- David F. Watson, Computing the n-dimensional Delaunay Tessellation with Application to Voronoi Polytopes (The Computer Journal, 1981)
- Jonathan Richard Shewchuk, Adaptive Precision Floating-Point Arithmetic and Fast Robust Geometric Predicates (1997)

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-32 && ./catalogue/project_grader/pgrade grade --project ALG-32`

---

<a id="alg-33-strassen-matrix-multiply-karatsuba"></a>

## ALG-33 — Strassen Matrix Multiply & Karatsuba BigInt

**ID:** `alg_33_strassen_matrix_multiply_karatsuba` | **Primary Stack:** `std, rayon` | **Time Budget:** `1500 ms`

Break the O(n3) and O(n2) classical barriers using recursive divide-and-conquer algebraic identities with cache-friendly base thresholds.

- **Core Concepts:** Sub-matrix strided views, scratchpad arena reuse to avoid recursive allocations, and parallel fork-join tasks.
- **Stretch:** find the exact crossover size where Strassen beats cache-blocked GEMM.
- **Architecture:** Represents arbitrary-precision non-negative integers as little-endian base-`10^9` `u64` limb vectors so pairwise limb products fit comfortably inside `u128`. `karatsuba_mul` splits operands at half-length `m`, computes three recursive products (`z0`, `z2`, `z1 = (a_lo+a_hi)(b_lo+b_hi) - z0 - z2`), falls back to schoolbook multiplication at small thresholds, and exposes decimal parsing/formatting helpers.
- **Starter / Tests / Reference:** [`templates/alg/alg_33_strassen_matrix_multiply_karatsuba.rs`](../templates/alg/alg_33_strassen_matrix_multiply_karatsuba.rs) · [`tests/alg/alg_33_strassen_matrix_multiply_karatsuba.rs`](../tests/alg/alg_33_strassen_matrix_multiply_karatsuba.rs) · [`solutions/alg/alg_33_strassen_matrix_multiply_karatsuba.rs`](../solutions/alg/alg_33_strassen_matrix_multiply_karatsuba.rs)

### Exercises

1. Reuse a single scratch buffer across recursive Karatsuba calls to reduce heap allocation overhead.
2. Implement Strassen's 7-product recursive matrix multiplication with padding and a cache-blocked base threshold.
3. Add division with remainder (Knuth Algorithm D) on top of the base-`10^9` limb representation.
4. Benchmark Karatsuba vs schoolbook multiplication to find the exact crossover limb count on your CPU.

### Progressive Hints

<details><summary>Hint 1</summary>

Use base `1_000_000_000` (9 decimal digits per limb): `BASE * BASE` is `10^18`, which leaves ample headroom inside `u128` during schoolbook accumulation.

</details>
<details><summary>Hint 2</summary>

Always trim trailing zero limbs after subtraction and carry propagation so canonical representation holds and zero is the empty slice.

</details>
<details><summary>Hint 3</summary>

Handle uneven operand lengths gracefully by slicing `..m.min(len)` for the low half and `&[]` when `len <= m` for the high half.

</details>

### References

- Anatoly Karatsuba & Yuri Ofman, Multiplication of Many-Digital Numbers by Automatic Computers (1962)
- Volker Strassen, Gaussian Elimination is not Optimal (Numerische Mathematik, 1969)
- Donald E. Knuth, The Art of Computer Programming Vol. 2: Seminumerical Algorithms (Section 4.3.3)

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-33 && ./catalogue/project_grader/pgrade grade --project ALG-33`

---

<a id="alg-34-lu-qr-singular-value-decomposition"></a>

## ALG-34 — LU, QR & Singular Value Decomposition (SVD)

**ID:** `alg_34_lu_qr_singular_value_decomposition` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Implement the core numerical linear-algebra factorizations powering scientific computing, least- squares fitting, and PCA.

- **Core Concepts:** Partial-pivoting LU, Householder QR reflections, Golub-Kahan bidiagonalization, and numerical condition-number checks.
- **Stretch:** build an image-compression demo using low-rank SVD truncation.
- **Architecture:** Packs both `L` (unit lower triangle) and `U` (upper triangle) in-place inside a single row-major `Vec<f64>` buffer alongside row permutation vector `perm` and parity `sign`. `lu_decompose` performs partial pivoting for numerical stability and rejects near-singular pivots (`< 1e-12`); `lu_solve` chains forward and back substitution, and `lu_det` multiplies `sign` by the diagonal of `U`.
- **Starter / Tests / Reference:** [`templates/alg/alg_34_lu_qr_singular_value_decomposition.rs`](../templates/alg/alg_34_lu_qr_singular_value_decomposition.rs) · [`tests/alg/alg_34_lu_qr_singular_value_decomposition.rs`](../tests/alg/alg_34_lu_qr_singular_value_decomposition.rs) · [`solutions/alg/alg_34_lu_qr_singular_value_decomposition.rs`](../solutions/alg/alg_34_lu_qr_singular_value_decomposition.rs)

### Exercises

1. Implement matrix inversion by solving `A x_j = e_j` for each standard basis vector using a single `LuFactor`.
2. Add Householder QR factorization for solving overdetermined linear least-squares problems.
3. Estimate the matrix condition number using iterative 1-norm estimation.
4. Add iterative refinement (`r = b - Ax`, solve `Ae = r`, `x += e`) to recover digits lost on ill-conditioned systems.

### Progressive Hints

<details><summary>Hint 1</summary>

When swapping rows during partial pivoting, swap the entire row (including already-computed `L` multipliers in columns `0..k`) so `PA = LU` remains exact.

</details>
<details><summary>Hint 2</summary>

Apply `perm` during forward substitution by reading `b[factor.perm[i]]` as the right-hand side instead of permuting `b` into an extra buffer.

</details>
<details><summary>Hint 3</summary>

Track `sign = -sign` on every actual row swap (`pivot_row != k`) so `lu_det` produces the true signed determinant.

</details>

### References

- Gene H. Golub & Charles F. Van Loan, Matrix Computations (4th ed., Chapter 3 — General Linear Systems)
- Lloyd N. Trefethen & David Bau, Numerical Linear Algebra (Lectures 20–21)
- William H. Press et al., Numerical Recipes (Section 2.3 — LU Decomposition)

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-34 && ./catalogue/project_grader/pgrade grade --project ALG-34`

---

<a id="alg-35-adaptive-runge-kutta-rk45-dormand"></a>

## ALG-35 — Adaptive Runge-Kutta (RK45 / Dormand-Prince)

**ID:** `alg_35_adaptive_runge_kutta_rk45_dormand` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Integrate stiff and non-stiff ordinary differential equations (orbital mechanics, double pendulums, Lorenz attractors) with automatic step-size control.

- **Core Concepts:** Embedded 4th/5th-order Butcher tableaux, local truncation error estimation, and generic vector-state traits.
- **Stretch:** add symplectic Velocity Verlet integration and compare long-term energy drift.
- **Architecture:** Implements classical 4th-order Runge-Kutta (`rk4_step`) over generic vector states `&[f64]` and layers adaptive step-size control via step-doubling (comparing one step of size `h` against two half-steps of size `h/2`). Local truncation error `|y_two - y_big| / 15` drives automatic step rejection/growth, and Richardson extrapolation promotes accepted steps to 5th-order accuracy.
- **Starter / Tests / Reference:** [`templates/alg/alg_35_adaptive_runge_kutta_rk45_dormand.rs`](../templates/alg/alg_35_adaptive_runge_kutta_rk45_dormand.rs) · [`tests/alg/alg_35_adaptive_runge_kutta_rk45_dormand.rs`](../tests/alg/alg_35_adaptive_runge_kutta_rk45_dormand.rs) · [`solutions/alg/alg_35_adaptive_runge_kutta_rk45_dormand.rs`](../solutions/alg/alg_35_adaptive_runge_kutta_rk45_dormand.rs)

### Exercises

1. Replace step-doubling with the 7-stage Dormand-Prince RK45 Butcher tableau using FSAL (First Same As Last) to reduce function evaluations per step.
2. Simulate the Lorenz attractor and double pendulum, logging adaptive step counts vs fixed-step RK4 at equal accuracy.
3. Add dense output (cubic Hermite interpolation) to sample trajectories at uniform output times.
4. Implement a symplectic Velocity Verlet integrator and compare long-term Hamiltonian energy drift on Kepler orbits.

### Progressive Hints

<details><summary>Hint 1</summary>

Divide the difference `|y_two - y_big|` by `2^4 - 1 = 15` to estimate the local error of the two half-steps, and add `(y_two - y_big) / 15` for Richardson extrapolation.

</details>
<details><summary>Hint 2</summary>

Clamp step-size adjustment factors (e.g., `[0.2, 4.0]` on accept, `[0.1, 0.5]` on reject) to prevent wild oscillations on stiff transients.

</details>
<details><summary>Hint 3</summary>

Always clamp the final step `h = t_end - t` when `t + h > t_end` so integration lands on the exact target time.

</details>

### References

- J. R. Dormand & P. J. Prince, A Family of Embedded Runge-Kutta Formulae (JCAM, 1980)
- Ernst Hairer, Syvert P. Nørsett & Gerhard Wanner, Solving Ordinary Differential Equations I
- William H. Press et al., Numerical Recipes (Section 17.2 — Adaptive Stepsize Control)

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-35 && ./catalogue/project_grader/pgrade grade --project ALG-35`

---

<a id="alg-36-hungarian-algorithm-edmonds"></a>

## ALG-36 — Hungarian Algorithm & Edmonds' Blossom

**ID:** `alg_36_hungarian_algorithm_edmonds` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Solve minimum-weight bipartite assignment in O(n3) (Kuhn-Munkres) and maximum-cardinality matching in general non-bipartite graphs (Blossom).

- **Core Concepts:** Dual potential updates, alternating augmenting-path trees, and odd-cycle blossom contraction/expansion.
- **Stretch:** verify your Blossom solver against brute-force matchings on 10,000 random graphs.
- **Architecture:** Implements the classic 1-indexed O(n^3) Kuhn-Munkres dual-potential algorithm over rectangular (`rows <= cols`) signed `i64` cost matrices. Maintains row potentials `u`, column potentials `v`, current matching `p`, and slack minima `minv` with predecessor pointers `way` to augment each row cleanly without rebuilding alternating trees from scratch.
- **Starter / Tests / Reference:** [`templates/alg/alg_36_hungarian_algorithm_edmonds.rs`](../templates/alg/alg_36_hungarian_algorithm_edmonds.rs) · [`tests/alg/alg_36_hungarian_algorithm_edmonds.rs`](../tests/alg/alg_36_hungarian_algorithm_edmonds.rs) · [`solutions/alg/alg_36_hungarian_algorithm_edmonds.rs`](../solutions/alg/alg_36_hungarian_algorithm_edmonds.rs)

### Exercises

1. Support `rows > cols` transparently by transposing the cost matrix before solving and inverting the assignment map afterward.
2. Convert maximization problems into minimization by negating the cost matrix and verify against brute force.
3. Implement Edmonds' Blossom algorithm for maximum-cardinality matching in general non-bipartite graphs.
4. Randomly fuzz `hungarian` against an exhaustive permutation solver on thousands of small matrices.

### Progressive Hints

<details><summary>Hint 1</summary>

Initialize `minv` to a large safe sentinel like `i64::MAX / 4` instead of `i64::MAX` so subtracting potentials never overflows.

</details>
<details><summary>Hint 2</summary>

Use column `0` as a virtual root sentinel (`p[0] = i`) so the augmenting-path loop terminates cleanly when reaching an unmatched column (`p[j0] == 0`).

</details>
<details><summary>Hint 3</summary>

Recompute the final total cost directly from `costs[r][assignment[r]]` after extracting `assignment` so negative and shifted costs always yield the exact sum.

</details>

### References

- Harold W. Kuhn, The Hungarian Method for the Assignment Problem (Naval Research Logistics Quarterly, 1955)
- James Munkres, Algorithms for the Assignment and Transportation Problems (SIAM, 1957)
- Jack Edmonds, Paths, Trees, and Flowers (Canadian Journal of Mathematics, 1965)

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-36 && ./catalogue/project_grader/pgrade grade --project ALG-36`

---

<a id="alg-37-knuth-s-algorithm-x-dancing-links"></a>

## ALG-37 — Knuth's Algorithm X & Dancing Links (DLX)

**ID:** `alg_37_knuth_s_algorithm_x_dancing_links` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Solve exact-cover combinatorial puzzles (Sudoku, N-Queens, Pentominoes) at blinding speed by covering/uncovering columns in O(1).

- **Core Concepts:** Flat index-based toroidal doubly-linked matrices, MRV (minimum remaining values) column heuristic, and zero-alloc backtracking.
- **Stretch:** solve the hardest 17-clue Sudoku benchmarks in microseconds.
- **Architecture:** Encodes the sparse binary exact-cover matrix in flat Structure-of-Arrays (`left`, `right`, `up`, `down`, `col`, `row_id`, `size`) with node `0` as the root header and nodes `1..=num_cols` as column headers. `cover` and `uncover` unlink and restore nodes in O(1) per pointer update, and `search` applies Knuth's MRV (smallest column size) heuristic to prune branching dramatically.
- **Starter / Tests / Reference:** [`templates/alg/alg_37_knuth_s_algorithm_x_dancing_links.rs`](../templates/alg/alg_37_knuth_s_algorithm_x_dancing_links.rs) · [`tests/alg/alg_37_knuth_s_algorithm_x_dancing_links.rs`](../tests/alg/alg_37_knuth_s_algorithm_x_dancing_links.rs) · [`solutions/alg/alg_37_knuth_s_algorithm_x_dancing_links.rs`](../solutions/alg/alg_37_knuth_s_algorithm_x_dancing_links.rs)

### Exercises

1. Add secondary (at-most-once) columns so N-Queens diagonal constraints integrate directly into the DLX matrix.
2. Build a full 9×9 Sudoku solver (324 constraints, 729 candidate rows) and benchmark on 17-clue puzzles.
3. Extend `solve_one` to `solve_all(limit)` to count unique solutions or verify puzzle uniqueness.
4. Add Knuth's color-item extension (Algorithm C) for generalized exact cover.

### Progressive Hints

<details><summary>Hint 1</summary>

Always traverse `uncover` in the exact reverse order of `cover` (up instead of down, left instead of right) so restored links match the exact pre-cover topology.

</details>
<details><summary>Hint 2</summary>

When removing a candidate column in `search`, check `self.size[best_c] == 0` immediately to backtrack before allocating or looping.

</details>
<details><summary>Hint 3</summary>

Keep column header indices 1-based internally (`c = c_zero + 1`) so node `0` unambiguously marks the sentinel root.

</details>

### References

- Donald E. Knuth, Dancing Links (arXiv:cs/0011047, 2000)
- Donald E. Knuth, The Art of Computer Programming Vol. 4B: Combinatorial Algorithms (Section 7.2.2.1)
- Ali Assaf, Algorithm X in 30 Lines

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-37 && ./catalogue/project_grader/pgrade grade --project ALG-37`

---

<a id="alg-38-earley-cyk-general-context-free"></a>

## ALG-38 — Earley & CYK General Context-Free Parsers

**ID:** `alg_38_earley_cyk_general_context_free` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Parse any arbitrary context-free grammar—including ambiguous and left-recursive grammars— without requiring LL(k) or LR(k) restrictions.

- **Core Concepts:** Earley state-set prediction/scanning/completion, Chomsky Normal Form conversion, and packed shared parse forests (SPPF).
- **Stretch:** handle nullable (epsilon) rules cleanly and visualize ambiguous parse trees.
- **Architecture:** Implements the bottom-up O(n^3 |G|) Cocke-Younger-Kasami dynamic programming recognizer over grammars in Chomsky Normal Form (`CnfRule::Terminal` and `CnfRule::Binary`). Uses a triangular span table `table[len - 1][start]` of `HashSet<&str>` non-terminals, filling length-1 spans from terminals and combining splits `1..len` up to `table[n - 1][0]`.
- **Starter / Tests / Reference:** [`templates/alg/alg_38_earley_cyk_general_context_free.rs`](../templates/alg/alg_38_earley_cyk_general_context_free.rs) · [`tests/alg/alg_38_earley_cyk_general_context_free.rs`](../tests/alg/alg_38_earley_cyk_general_context_free.rs) · [`solutions/alg/alg_38_earley_cyk_general_context_free.rs`](../solutions/alg/alg_38_earley_cyk_general_context_free.rs)

### Exercises

1. Store backpointers `(split, left_nt, right_nt)` in each table cell to reconstruct one or all syntax parse trees.
2. Implement an automatic CFG-to-CNF converter handling epsilon removal, unit-rule elimination, and binarization.
3. Implement Earley's chart parser supporting arbitrary unnormalized, left-recursive, and nullable grammars.
4. Measure parsing time across ambiguous grammars (`E -> E + E`) to observe cubic scaling.

### Progressive Hints

<details><summary>Hint 1</summary>

Index the table as `table[span_len - 1][start]` so the final acceptance check is simply `table[n - 1][0].contains(grammar.start.as_str())`.

</details>
<details><summary>Hint 2</summary>

Borrow rule LHS strings (`&str`) inside the DP table instead of cloning `String`s on every matched split to keep allocations minimal.

</details>
<details><summary>Hint 3</summary>

Remember that strict CNF without an `S -> ε` rule rejects empty token slices immediately.

</details>

### References

- John Cocke & Jacob T. Schwartz, Programming Languages and Their Compilers (1970)
- Tadao Kasami, An Efficient Recognition and Syntax-Analysis Algorithm for Context-Free Languages (1965)
- Jay Earley, An Efficient Context-Free Parsing Algorithm (CACM, 1970)

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-38 && ./catalogue/project_grader/pgrade grade --project ALG-38`

---

<a id="alg-39-hindley-milner-type-inference"></a>

## ALG-39 — Hindley-Milner Type Inference (Algorithm W)

**ID:** `alg_39_hindley_milner_type_inference` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Implement complete parametric-polymorphic type inference for an ML-style functional language with zero type annotations required.

- **Core Concepts:** Union-find type-variable unification, occurs-check cycle prevention, and let-generalization / instantiation.
- **Stretch:** add row polymorphism for extensible records or basic typeclasses.
- **Architecture:** Models ML monotypes (`Var`, `Int`, `Bool`, `Arrow`) backed by an arena-based union-find `Unifier` (`parents: Vec<Option<Type>>`). `find` performs path compression for amortized near-constant lookups, `occurs` guards against cyclic infinite types (`a = a -> Int`), `unify` structurally equates arrows and binds variables, and `resolve` recursively materializes the final ground or polymorphic type.
- **Starter / Tests / Reference:** [`templates/alg/alg_39_hindley_milner_type_inference.rs`](../templates/alg/alg_39_hindley_milner_type_inference.rs) · [`tests/alg/alg_39_hindley_milner_type_inference.rs`](../tests/alg/alg_39_hindley_milner_type_inference.rs) · [`solutions/alg/alg_39_hindley_milner_type_inference.rs`](../solutions/alg/alg_39_hindley_milner_type_inference.rs)

### Exercises

1. Add AST expressions (`Var`, `Lam`, `App`, `Let`, `Int`, `Bool`) and implement full Algorithm W type inference.
2. Implement let-generalization (`Scheme { vars, ty }`) and fresh instantiation so `let id = \x. x in (id 1, id true)` type-checks cleanly.
3. Add tuple and list constructors (`Tuple(Vec<Type>)`, `List(Box<Type>)`) to `Type` and `unify`.
4. Improve `UnifyError` diagnostics by reporting original expected/actual contexts alongside the failing sub-unification.

### Progressive Hints

<details><summary>Hint 1</summary>

Always call `self.find` on both operands at the top of `unify`, and check `(Var(x), Var(y)) if x == y` before running the occurs check.

</details>
<details><summary>Hint 2</summary>

Call `self.find` inside `occurs` as well so indirect variable chains (`a -> b -> (a -> Int)`) are caught before binding.

</details>
<details><summary>Hint 3</summary>

Update `self.parents[x] = Some(root)` during `find` for path compression, keeping deep substitution chains flat.

</details>

### References

- Robin Milner, A Theory of Type Polymorphism in Programming (JCSS, 1978)
- Luis Damas & Robin Milner, Principal Type-Schemes for Functional Programs (POPL 1982)
- Benjamin C. Pierce, Types and Programming Languages (Chapter 22 — Type Reconstruction)

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-39 && ./catalogue/project_grader/pgrade grade --project ALG-39`

---

<a id="alg-40-robin-hood-hashing-swisstable"></a>

## ALG-40 — Robin Hood Hashing & SwissTable (hashbrown)

**ID:** `alg_40_robin_hood_hashing_swisstable` | **Primary Stack:** `std, wide` | **Time Budget:** `1500 ms`

Build a production-grade open-addressing hash map using 16-byte SIMD control-byte metadata probing (the exact design behind Rust's HashMap). Checking 16 hash-tag bytes in a single SIMD instruction eliminates pointer chasing and keeps probe sequences cache-hot.

- **Core Concepts:** H1/H2 hash splitting, SIMD group matching (movemask), tombstone-free deletion, and cache-line alignment.
- **Stretch:** benchmark lookup and insertion throughput against std::collections::HashMap.
- **Architecture:** Implements an open-addressing hash map (`RobinHoodMap<K, V>`) with power-of-two capacity, 75% load-factor resizing, and per-entry probe distance (`dist`). On insert, rich entries (`existing.dist < entry.dist`) are swapped out so probe-sequence variance stays tightly bounded; `get` terminates early whenever `e.dist < dist`; and `remove` performs tombstone-free backward-shift deletion.
- **Starter / Tests / Reference:** [`templates/alg/alg_40_robin_hood_hashing_swisstable.rs`](../templates/alg/alg_40_robin_hood_hashing_swisstable.rs) · [`tests/alg/alg_40_robin_hood_hashing_swisstable.rs`](../tests/alg/alg_40_robin_hood_hashing_swisstable.rs) · [`solutions/alg/alg_40_robin_hood_hashing_swisstable.rs`](../solutions/alg/alg_40_robin_hood_hashing_swisstable.rs)

### Exercises

1. Add SwissTable-style 16-byte control-byte groups with `H1`/`H2` hash splitting (7-bit tag matching) alongside Robin Hood probing.
2. Accept a generic `BuildHasher` parameter so callers can swap in FxHash or SipHash.
3. Track and assert maximum and average probe sequence length across 100,000 random inserts and deletes at 85% load.
4. Implement the `Entry` API (`or_insert`, `or_insert_with`, `and_modify`) avoiding double lookups.

### Progressive Hints

<details><summary>Hint 1</summary>

Use `DefaultHasher` and store the 64-bit `hash` inside each `Entry` so resizing avoids rehashing keys and comparisons short-circuit before calling `Eq`.

</details>
<details><summary>Hint 2</summary>

Early termination in `get` and `remove` (`e.dist < dist => return None`) depends strictly on maintaining the Robin Hood invariant on every insert and backward shift.

</details>
<details><summary>Hint 3</summary>

During backward-shift delete, shift entries backward only while `next.dist > 0` and decrement each moved entry's `dist` by `1`; stop at `None` or `dist == 0`.

</details>

### References

- Pedro Celis, Per-Åke Larson & J. Ian Munro, Robin Hood Hashing (FOCS 1985)
- Matt Kulukundis, Designing a Fast, Efficient, Cache-friendly Hash Table, Step by Step (CppCon 2017 — SwissTable)
- Rust hashbrown crate documentation (docs.rs/hashbrown)

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-40 && ./catalogue/project_grader/pgrade grade --project ALG-40`

---
