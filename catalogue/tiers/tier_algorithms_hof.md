# Algorithms Hall of Fame — 140 Landmark Algorithms

Re-implement the 140 most influential algorithms in computing—from Dijkstra, Timsort, Zstd and ChaCha20 to SwissTable, Raft, Black-Scholes, Barnes-Hut, quantum simulation, scrypt, SAH BVH and job-shop optimization, spanning core CS, systems, finance, physics, numerical math, ML, bioinformatics and operations research.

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
| `ALG-41` | [HyperLogLog & Flajolet-Martin Cardinality Sketches](#alg-41-hyperloglog-flajolet-martin-cardinality-sketches) | HyperLogLog registers, harmonic-mean estimator, linear counting, mergeability. | std only | [template](../templates/alg/alg_41_hyperloglog_flajolet_martin_cardinality.rs) · [tests](../tests/alg/alg_41_hyperloglog_flajolet_martin_cardinality.rs) · [solution](../solutions/alg/alg_41_hyperloglog_flajolet_martin_cardinality.rs) |
| `ALG-42` | [Count-Min Sketch & Misra-Gries Heavy Hitters](#alg-42-count-min-sketch-misra-gries-heavy-hitters) | Count-Min Sketch, Misra-Gries, heavy hitters, turnstile/stream updates. | std only | [template](../templates/alg/alg_42_count_min_sketch_misra_gries_heavy_hitters.rs) · [tests](../tests/alg/alg_42_count_min_sketch_misra_gries_heavy_hitters.rs) · [solution](../solutions/alg/alg_42_count_min_sketch_misra_gries_heavy_hitters.rs) |
| `ALG-43` | [Cuckoo Hashing & Hopscotch Hashing](#alg-43-cuckoo-hashing-hopscotch-hashing) | Two-hash cuckoo tables, eviction chains, rehash, hopscotch neighborhoods, displacement. | std only | [template](../templates/alg/alg_43_cuckoo_hashing_hopscotch_hashing.rs) · [tests](../tests/alg/alg_43_cuckoo_hashing_hopscotch_hashing.rs) · [solution](../solutions/alg/alg_43_cuckoo_hashing_hopscotch_hashing.rs) |
| `ALG-44` | [Wavelet Tree & Range Quantile Index](#alg-44-wavelet-tree-range-quantile-index) | Wavelet matrix, rank/select, range quantile, stable partitioning. | std only | [template](../templates/alg/alg_44_wavelet_tree_range_quantile_index.rs) · [tests](../tests/alg/alg_44_wavelet_tree_range_quantile_index.rs) · [solution](../solutions/alg/alg_44_wavelet_tree_range_quantile_index.rs) |
| `ALG-45` | [MinHash & SimHash Near-Duplicate Detection](#alg-45-minhash-simhash-near-duplicate-detection) | MinHash, Jaccard estimation, SimHash, Hamming distance, LSH bands. | std only | [template](../templates/alg/alg_45_minhash_simhash_near_duplicate.rs) · [tests](../tests/alg/alg_45_minhash_simhash_near_duplicate.rs) · [solution](../solutions/alg/alg_45_minhash_simhash_near_duplicate.rs) |
| `ALG-46` | [t-digest & Reservoir Sampling Quantile Sketches](#alg-46-t-digest-reservoir-sampling-quantile-sketches) | Reservoir sampling, LCG, centroid merging, quantile estimation, mergeable sketches. | std only | [template](../templates/alg/alg_46_t_digest_reservoir_quantile_sketches.rs) · [tests](../tests/alg/alg_46_t_digest_reservoir_quantile_sketches.rs) · [solution](../solutions/alg/alg_46_t_digest_reservoir_quantile_sketches.rs) |
| `ALG-47` | [Dinic & Push-Relabel Max Flow](#alg-47-dinic-push-relabel-max-flow) | Residual networks, BFS level graph, blocking flow, push-relabel, min-cut. | std only | [template](../templates/alg/alg_47_dinic_push_relabel_max_flow.rs) · [tests](../tests/alg/alg_47_dinic_push_relabel_max_flow.rs) · [solution](../solutions/alg/alg_47_dinic_push_relabel_max_flow.rs) |
| `ALG-48` | [Min-Cost Max-Flow (Successive Shortest Paths)](#alg-48-min-cost-max-flow-successive-shortest-paths) | Residual costs, shortest augmenting paths, negative edges, flow decomposition. | std only | [template](../templates/alg/alg_48_min_cost_max_flow_successive_shortest_path.rs) · [tests](../tests/alg/alg_48_min_cost_max_flow_successive_shortest_path.rs) · [solution](../solutions/alg/alg_48_min_cost_max_flow_successive_shortest_path.rs) |
| `ALG-49` | [Link-Cut Tree & Heavy-Light Decomposition](#alg-49-link-cut-tree-heavy-light-decomposition) | Heavy-light decomposition, LCA, splay trees, link-cut trees, dynamic forests. | std only | [template](../templates/alg/alg_49_link_cut_tree_heavy_light_decomposition.rs) · [tests](../tests/alg/alg_49_link_cut_tree_heavy_light_decomposition.rs) · [solution](../solutions/alg/alg_49_link_cut_tree_heavy_light_decomposition.rs) |
| `ALG-50` | [Dominator Tree & Lengauer-Tarjan](#alg-50-dominator-tree-lengauer-tarjan) | Dominators, reverse postorder, idom intersection, dominance frontiers, CFG analysis. | std only | [template](../templates/alg/alg_50_dominator_tree_lengauer_tarjan.rs) · [tests](../tests/alg/alg_50_dominator_tree_lengauer_tarjan.rs) · [solution](../solutions/alg/alg_50_dominator_tree_lengauer_tarjan.rs) |
| `ALG-51` | [Gale-Shapley Stable Matching & Deferred Acceptance](#alg-51-gale-shapley-stable-matching-deferred-acceptance) | Stable marriage, deferred acceptance, blocking pairs, lattice structure. | std only | [template](../templates/alg/alg_51_gale_shapley_stable_matching_deferred_acceptance.rs) · [tests](../tests/alg/alg_51_gale_shapley_stable_matching_deferred_acceptance.rs) · [solution](../solutions/alg/alg_51_gale_shapley_stable_matching_deferred_acceptance.rs) |
| `ALG-52` | [Simulated Annealing & Genetic Algorithm Metaheuristics](#alg-52-simulated-annealing-genetic-algorithm-metaheuristics) | Metropolis acceptance, cooling schedules, tournament selection, crossover, mutation, elitism. | std only | [template](../templates/alg/alg_52_simulated_annealing_genetic_algorithm.rs) · [tests](../tests/alg/alg_52_simulated_annealing_genetic_algorithm.rs) · [solution](../solutions/alg/alg_52_simulated_annealing_genetic_algorithm.rs) |
| `ALG-53` | [Suffix Automaton & Eertree Palindromic Tree](#alg-53-suffix-automaton-eertree-palindromic-tree) | Suffix automaton, occurrence propagation, longest common substring, palindromic tree, suffix links. | std only | [template](../templates/alg/alg_53_suffix_automaton_eertree_palindromic_tree.rs) · [tests](../tests/alg/alg_53_suffix_automaton_eertree_palindromic_tree.rs) · [solution](../solutions/alg/alg_53_suffix_automaton_eertree_palindromic_tree.rs) |
| `ALG-54` | [Rope, Piece Table & Gap Buffer Text Editors](#alg-54-rope-piece-table-gap-buffer-text-editors) | Rope concatenation/split, piece tables, gap buffers, text editing operations. | std only | [template](../templates/alg/alg_54_rope_piece_table_gap_buffer.rs) · [tests](../tests/alg/alg_54_rope_piece_table_gap_buffer.rs) · [solution](../solutions/alg/alg_54_rope_piece_table_gap_buffer.rs) |
| `ALG-55` | [Graph-Coloring Register Allocator](#alg-55-graph-coloring-register-allocator) | Interference graphs, live ranges, K-coloring, simplify/select, spill heuristics. | std only | [template](../templates/alg/alg_55_graph_coloring_register_allocation.rs) · [tests](../tests/alg/alg_55_graph_coloring_register_allocation.rs) · [solution](../solutions/alg/alg_55_graph_coloring_register_allocation.rs) |
| `ALG-56` | [Arithmetic Coder & rANS Entropy Coding](#alg-56-arithmetic-coder-rans-entropy-coding) | Arithmetic coding, E1/E2/E3 renormalization, pending bits, rANS state, frequency normalization. | std only | [template](../templates/alg/alg_56_arithmetic_coder_rans_entropy_coding.rs) · [tests](../tests/alg/alg_56_arithmetic_coder_rans_entropy_coding.rs) · [solution](../solutions/alg/alg_56_arithmetic_coder_rans_entropy_coding.rs) |
| `ALG-57` | [Merkle DAG & Content-Addressed Storage](#alg-57-merkle-dag-content-addressed-storage) | SHA-256, content addressing, Merkle DAG, chunking, deduplication, tamper detection. | std only | [template](../templates/alg/alg_57_merkle_dag_content_addressed_storage.rs) · [tests](../tests/alg/alg_57_merkle_dag_content_addressed_storage.rs) · [solution](../solutions/alg/alg_57_merkle_dag_content_addressed_storage.rs) |
| `ALG-58` | [Raft Leader Election & Log Replication](#alg-58-raft-leader-election-log-replication) | Terms, leader election, log matching property, commit index, failover, deterministic simulation. | std only | [template](../templates/alg/alg_58_raft_leader_election_log_replication.rs) · [tests](../tests/alg/alg_58_raft_leader_election_log_replication.rs) · [solution](../solutions/alg/alg_58_raft_leader_election_log_replication.rs) |
| `ALG-59` | [Black-Scholes-Merton Pricing & Greeks](#alg-59-black-scholes-merton-pricing-greeks) | Normal CDF/PDF, continuous dividend yield, put-call parity, option Greeks, edge cases. | std only | [template](../templates/alg/alg_59_black_scholes_merton_greeks.rs) · [tests](../tests/alg/alg_59_black_scholes_merton_greeks.rs) · [solution](../solutions/alg/alg_59_black_scholes_merton_greeks.rs) |
| `ALG-60` | [Binomial & Trinomial American Option Pricing](#alg-60-binomial-trinomial-american-option-pricing) | CRR tree, trinomial lattice, early exercise, risk-neutral probabilities, implied volatility. | std only | [template](../templates/alg/alg_60_binomial_trinomial_american_options.rs) · [tests](../tests/alg/alg_60_binomial_trinomial_american_options.rs) · [solution](../solutions/alg/alg_60_binomial_trinomial_american_options.rs) |
| `ALG-61` | [Yield Curve Bootstrapping & Nelson-Siegel-Svensson](#alg-61-yield-curve-bootstrapping-nelson-siegel-svensson) | Bootstrapping, log-linear discount interpolation, par swap repricing, NSS curve fitting. | std only | [template](../templates/alg/alg_61_yield_curve_bootstrapping_nelson_siegel.rs) · [tests](../tests/alg/alg_61_yield_curve_bootstrapping_nelson_siegel.rs) · [solution](../solutions/alg/alg_61_yield_curve_bootstrapping_nelson_siegel.rs) |
| `ALG-62` | [Markowitz Mean-Variance Optimization & Risk Parity](#alg-62-markowitz-mean-variance-optimization-risk-parity) | Covariance estimation, simplex projection, minimum variance, tangency portfolio, risk parity. | std only | [template](../templates/alg/alg_62_markowitz_mean_variance_risk_parity.rs) · [tests](../tests/alg/alg_62_markowitz_mean_variance_risk_parity.rs) · [solution](../solutions/alg/alg_62_markowitz_mean_variance_risk_parity.rs) |
| `ALG-63` | [Value-at-Risk, Expected Shortfall & GARCH Volatility](#alg-63-value-at-risk-expected-shortfall-garch-volatility) | VaR, Expected Shortfall, coherence, EWMA, GARCH(1,1), maximum likelihood, volatility clustering. | std only | [template](../templates/alg/alg_63_value_at_risk_expected_shortfall_garch.rs) · [tests](../tests/alg/alg_63_value_at_risk_expected_shortfall_garch.rs) · [solution](../solutions/alg/alg_63_value_at_risk_expected_shortfall_garch.rs) |
| `ALG-64` | [Almgren-Chriss Optimal Execution](#alg-64-almgren-chriss-optimal-execution) | Market impact, inventory trajectory, hyperbolic-sine solution, TWAP limit, efficient frontier. | std only | [template](../templates/alg/alg_64_almgren_chriss_optimal_execution.rs) · [tests](../tests/alg/alg_64_almgren_chriss_optimal_execution.rs) · [solution](../solutions/alg/alg_64_almgren_chriss_optimal_execution.rs) |
| `ALG-65` | [Barnes-Hut N-Body & Velocity Verlet](#alg-65-barnes-hut-n-body-velocity-verlet) | Velocity Verlet, octree quadrupole approximation, center of mass, energy/momentum diagnostics. | std only | [template](../templates/alg/alg_65_barnes_hut_n_body_verlet.rs) · [tests](../tests/alg/alg_65_barnes_hut_n_body_verlet.rs) · [solution](../solutions/alg/alg_65_barnes_hut_n_body_verlet.rs) |
| `ALG-66` | [Lennard-Jones Molecular Dynamics & Thermostats](#alg-66-lennard-jones-molecular-dynamics-thermostats) | Lennard-Jones potential/force, minimum image convention, Velocity Verlet, Berendsen thermostat, temperature. | std only | [template](../templates/alg/alg_66_lennard_jones_molecular_dynamics.rs) · [tests](../tests/alg/alg_66_lennard_jones_molecular_dynamics.rs) · [solution](../solutions/alg/alg_66_lennard_jones_molecular_dynamics.rs) |
| `ALG-67` | [Ising Model Metropolis & Wolff Cluster Monte Carlo](#alg-67-ising-model-metropolis-wolff-cluster-monte-carlo) | Ising Hamiltonian, detailed balance, Metropolis acceptance, Wolff cluster, phase transition. | std only | [template](../templates/alg/alg_67_ising_model_metropolis_wolff.rs) · [tests](../tests/alg/alg_67_ising_model_metropolis_wolff.rs) · [solution](../solutions/alg/alg_67_ising_model_metropolis_wolff.rs) |
| `ALG-68` | [Lattice Boltzmann D2Q9 Fluid Solver](#alg-68-lattice-boltzmann-d2q9-fluid-solver) | D2Q9 lattice, BGK collision, equilibrium distributions, streaming, viscous decay, mass/momentum conservation. | std only | [template](../templates/alg/alg_68_lattice_boltzmann_d2q9_fluid_solver.rs) · [tests](../tests/alg/alg_68_lattice_boltzmann_d2q9_fluid_solver.rs) · [solution](../solutions/alg/alg_68_lattice_boltzmann_d2q9_fluid_solver.rs) |
| `ALG-69` | [Split-Step Fourier Schrödinger & Spectral Solvers](#alg-69-split-step-fourier-schrdinger-spectral-solvers) | FFT, spectral differentiation, split-step operator splitting, norm conservation, wavepacket spreading. | std only | [template](../templates/alg/alg_69_split_step_fourier_schrodinger.rs) · [tests](../tests/alg/alg_69_split_step_fourier_schrodinger.rs) · [solution](../solutions/alg/alg_69_split_step_fourier_schrodinger.rs) |
| `ALG-70` | [Quantum Statevector Circuit Simulator](#alg-70-quantum-statevector-circuit-simulator) | Qubits, statevector amplitudes, unitary gates, controlled gates, Born rule measurement, collapse. | std only | [template](../templates/alg/alg_70_quantum_statevector_circuit_simulator.rs) · [tests](../tests/alg/alg_70_quantum_statevector_circuit_simulator.rs) · [solution](../solutions/alg/alg_70_quantum_statevector_circuit_simulator.rs) |
| `ALG-71` | [Conjugate Gradient & GMRES Krylov Solvers](#alg-71-conjugate-gradient-gmres-krylov-solvers) | Sparse matrix-vector products, preconditioned CG, Krylov subspace, Arnoldi, GMRES, Givens rotations. | std only | [template](../templates/alg/alg_71_conjugate_gradient_krylov_solvers.rs) · [tests](../tests/alg/alg_71_conjugate_gradient_krylov_solvers.rs) · [solution](../solutions/alg/alg_71_conjugate_gradient_krylov_solvers.rs) |
| `ALG-72` | [QR Algorithm & Jacobi Eigensolver](#alg-72-qr-algorithm-jacobi-eigensolver) | Jacobi rotations, orthogonal similarity, shifted QR, Hessenberg/QR iteration, power iteration, inverse iteration. | std only | [template](../templates/alg/alg_72_eigenvalue_qr_jacobi_eigensolver.rs) · [tests](../tests/alg/alg_72_eigenvalue_qr_jacobi_eigensolver.rs) · [solution](../solutions/alg/alg_72_eigenvalue_qr_jacobi_eigensolver.rs) |
| `ALG-73` | [Number-Theoretic Transform & Polynomial Arithmetic](#alg-73-number-theoretic-transform-polynomial-arithmetic) | Number-theoretic transform, primitive roots, convolution, polynomial division, Newton series inverse. | std only | [template](../templates/alg/alg_73_number_theoretic_transform_polynomials.rs) · [tests](../tests/alg/alg_73_number_theoretic_transform_polynomials.rs) · [solution](../solutions/alg/alg_73_number_theoretic_transform_polynomials.rs) |
| `ALG-74` | [Pollard's Rho & Pollard's p-1 Factorization](#alg-74-pollards-rho-pollards-p-1-factorization) | Miller-Rabin bases, modular multiplication with u128, cycle detection, Brent rho, p-1 smoothness, trial division. | std only | [template](../templates/alg/alg_74_pollard_rho_p_minus_one_factorization.rs) · [tests](../tests/alg/alg_74_pollard_rho_p_minus_one_factorization.rs) · [solution](../solutions/alg/alg_74_pollard_rho_p_minus_one_factorization.rs) |
| `ALG-75` | [Convex Hull, Rotating Calipers & Polygon Clipping](#alg-75-convex-hull-rotating-calipers-polygon-clipping) | Cross products, monotone chain, rotating calipers, diameter/width, polygon clipping, point-in-polygon. | std only | [template](../templates/alg/alg_75_convex_hull_rotating_calipers_clipping.rs) · [tests](../tests/alg/alg_75_convex_hull_rotating_calipers_clipping.rs) · [solution](../solutions/alg/alg_75_convex_hull_rotating_calipers_clipping.rs) |
| `ALG-76` | [Aberth-Ehrlich Polynomial Root Finder](#alg-76-aberth-ehrlich-polynomial-root-finder) | Complex arithmetic, Horner scheme, Cauchy root bound, Aberth correction, simultaneous iteration. | std only | [template](../templates/alg/alg_76_aberth_polynomial_root_finder.rs) · [tests](../tests/alg/alg_76_aberth_polynomial_root_finder.rs) · [solution](../solutions/alg/alg_76_aberth_polynomial_root_finder.rs) |
| `ALG-77` | [BPE, Unigram & WordPiece Tokenizers](#alg-77-bpe-unigram-wordpiece-tokenizers) | Subword tokenization, BPE merges, WordPiece continuation prefixes, Unigram language model, Viterbi. | std only | [template](../templates/alg/alg_77_bpe_unigram_wordpiece_tokenizers.rs) · [tests](../tests/alg/alg_77_bpe_unigram_wordpiece_tokenizers.rs) · [solution](../solutions/alg/alg_77_bpe_unigram_wordpiece_tokenizers.rs) |
| `ALG-78` | [Word2Vec Skip-Gram & Negative Sampling](#alg-78-word2vec-skip-gram-negative-sampling) | Skip-gram, negative sampling, sigmoid/logistic gradients, subsampling, noise distribution, cosine similarity. | std only | [template](../templates/alg/alg_78_word2vec_skip_gram_negative_sampling.rs) · [tests](../tests/alg/alg_78_word2vec_skip_gram_negative_sampling.rs) · [solution](../solutions/alg/alg_78_word2vec_skip_gram_negative_sampling.rs) |
| `ALG-79` | [Gaussian Process Regression & Kernel Ridge](#alg-79-gaussian-process-regression-kernel-ridge) | Kernels, positive-definite matrices, Cholesky decomposition, kernel ridge, GP posterior, marginal likelihood. | std only | [template](../templates/alg/alg_79_gaussian_process_kernel_ridge.rs) · [tests](../tests/alg/alg_79_gaussian_process_kernel_ridge.rs) · [solution](../solutions/alg/alg_79_gaussian_process_kernel_ridge.rs) |
| `ALG-80` | [Apriori & FP-Growth Frequent Itemsets](#alg-80-apriori-fp-growth-frequent-itemsets) | Frequent itemsets, support/confidence/lift, Apriori pruning, FP-tree, conditional pattern base. | std only | [template](../templates/alg/alg_80_apriori_fp_growth_itemsets.rs) · [tests](../tests/alg/alg_80_apriori_fp_growth_itemsets.rs) · [solution](../solutions/alg/alg_80_apriori_fp_growth_itemsets.rs) |
| `ALG-81` | [R-Tree & Hilbert Curve Spatial Indexing](#alg-81-r-tree-hilbert-curve-spatial-indexing) | Hilbert space-filling curve, bounding boxes, R-tree splitting, rectangle intersection, branch-and-bound nearest neighbor. | std only | [template](../templates/alg/alg_81_r_tree_hilbert_spatial_index.rs) · [tests](../tests/alg/alg_81_r_tree_hilbert_spatial_index.rs) · [solution](../solutions/alg/alg_81_r_tree_hilbert_spatial_index.rs) |
| `ALG-82` | [Spectral Clustering & Laplacian Eigenmaps](#alg-82-spectral-clustering-laplacian-eigenmaps) | Affinity graphs, normalized Laplacian, spectral embedding, Jacobi eigen-decomposition, k-means. | std only | [template](../templates/alg/alg_82_spectral_clustering_laplacian_eigenmaps.rs) · [tests](../tests/alg/alg_82_spectral_clustering_laplacian_eigenmaps.rs) · [solution](../solutions/alg/alg_82_spectral_clustering_laplacian_eigenmaps.rs) |
| `ALG-83` | [scrypt Memory-Hard KDF & PBKDF2-HMAC](#alg-83-scrypt-memory-hard-kdf-pbkdf2-hmac) | SHA-256, HMAC, PBKDF2, scrypt, Salsa20/8, ROMix, BlockMix, memory-hard KDF. | std only | [template](../templates/alg/alg_83_scrypt_pbkdf2_hmac_kdf.rs) · [tests](../tests/alg/alg_83_scrypt_pbkdf2_hmac_kdf.rs) · [solution](../solutions/alg/alg_83_scrypt_pbkdf2_hmac_kdf.rs) |
| `ALG-84` | [Pedersen Commitments & Schnorr Proofs](#alg-84-pedersen-commitments-schnorr-proofs) | Pedersen commitments, blinding, hiding/binding, Schnorr identification, Fiat-Shamir, modular arithmetic. | std only | [template](../templates/alg/alg_84_pedersen_commitments_schnorr_proofs.rs) · [tests](../tests/alg/alg_84_pedersen_commitments_schnorr_proofs.rs) · [solution](../solutions/alg/alg_84_pedersen_commitments_schnorr_proofs.rs) |
| `ALG-85` | [Fountain Codes (LT) & Erasure Coding](#alg-85-fountain-codes-lt-erasure-coding) | LT codes, robust soliton distribution, XOR encoding, belief propagation, peeling decoder, overhead. | std only | [template](../templates/alg/alg_85_fountain_codes_lt_erasure_coding.rs) · [tests](../tests/alg/alg_85_fountain_codes_lt_erasure_coding.rs) · [solution](../solutions/alg/alg_85_fountain_codes_lt_erasure_coding.rs) |
| `ALG-86` | [CUBIC Congestion Control & CoDel AQM](#alg-86-cubic-congestion-control-codel-aqm) | Cubic window function, loss reduction, TCP-friendly region, CoDel sojourn, drop schedule. | std only | [template](../templates/alg/alg_86_cubic_congestion_control_codel.rs) · [tests](../tests/alg/alg_86_cubic_congestion_control_codel.rs) · [solution](../solutions/alg/alg_86_cubic_congestion_control_codel.rs) |
| `ALG-87` | [Kademlia DHT Routing & RPC](#alg-87-kademlia-dht-routing-rpc) | XOR metric, k-buckets, routing table refresh, iterative lookup, DHT store/find value, replication. | std only | [template](../templates/alg/alg_87_kademlia_dht_routing_rpc.rs) · [tests](../tests/alg/alg_87_kademlia_dht_routing_rpc.rs) · [solution](../solutions/alg/alg_87_kademlia_dht_routing_rpc.rs) |
| `ALG-88` | [Sparse Merkle Tree & Membership Proofs](#alg-88-sparse-merkle-tree-membership-proofs) | Sparse Merkle tree, default zero hashes, inclusion proof, non-inclusion proof, root verification. | std only | [template](../templates/alg/alg_88_sparse_merkle_tree_membership_proofs.rs) · [tests](../tests/alg/alg_88_sparse_merkle_tree_membership_proofs.rs) · [solution](../solutions/alg/alg_88_sparse_merkle_tree_membership_proofs.rs) |
| `ALG-89` | [BVH with Surface Area Heuristic & Ray Traversal](#alg-89-bvh-with-surface-area-heuristic-ray-traversal) | AABB, ray-slab intersection, Möller-Trumbore, surface area heuristic, BVH traversal, closest hit. | std only | [template](../templates/alg/alg_89_bvh_surface_area_heuristic_ray_traversal.rs) · [tests](../tests/alg/alg_89_bvh_surface_area_heuristic_ray_traversal.rs) · [solution](../solutions/alg/alg_89_bvh_surface_area_heuristic_ray_traversal.rs) |
| `ALG-90` | [Perlin/Simplex Noise & Poisson-Disk Sampling](#alg-90-perlinsimplex-noise-poisson-disk-sampling) | Gradient noise, permutation tables, fade curves, fBm, simplex skewing, Bridson sampling, spatial grid. | std only | [template](../templates/alg/alg_90_perlin_simplex_noise_poisson_disk.rs) · [tests](../tests/alg/alg_90_perlin_simplex_noise_poisson_disk.rs) · [solution](../solutions/alg/alg_90_perlin_simplex_noise_poisson_disk.rs) |
| `ALG-91` | [YIN Pitch Detection & Phase Vocoder](#alg-91-yin-pitch-detection-phase-vocoder) | Difference function, CMNDF, parabolic interpolation, STFT, phase unwrapping, overlap-add, time stretching. | std only | [template](../templates/alg/alg_91_yin_pitch_detection_phase_vocoder.rs) · [tests](../tests/alg/alg_91_yin_pitch_detection_phase_vocoder.rs) · [solution](../solutions/alg/alg_91_yin_pitch_detection_phase_vocoder.rs) |
| `ALG-92` | [ICP & RANSAC Point-Cloud Registration](#alg-92-icp-ransac-point-cloud-registration) | Rigid transforms, Kabsch 2D rotation, nearest neighbors, ICP convergence, RANSAC, robust fitting. | std only | [template](../templates/alg/alg_92_icp_ransac_point_cloud_registration.rs) · [tests](../tests/alg/alg_92_icp_ransac_point_cloud_registration.rs) · [solution](../solutions/alg/alg_92_icp_ransac_point_cloud_registration.rs) |
| `ALG-93` | [De Bruijn Graph Genome Assembler](#alg-93-de-bruijn-graph-genome-assembler) | K-mers, de Bruijn graph, spectrum, graph compaction, tips/bubbles, contigs. | std only | [template](../templates/alg/alg_93_de_bruijn_graph_genome_assembler.rs) · [tests](../tests/alg/alg_93_de_bruijn_graph_genome_assembler.rs) · [solution](../solutions/alg/alg_93_de_bruijn_graph_genome_assembler.rs) |
| `ALG-94` | [Neighbor-Joining & UPGMA Phylogenetics](#alg-94-neighbor-joining-upgma-phylogenetics) | Distance matrices, ultrametric clustering, additive tree recovery, branch lengths, Newick serialization. | std only | [template](../templates/alg/alg_94_neighbor_joining_upgma_phylogenetics.rs) · [tests](../tests/alg/alg_94_neighbor_joining_upgma_phylogenetics.rs) · [solution](../solutions/alg/alg_94_neighbor_joining_upgma_phylogenetics.rs) |
| `ALG-95` | [Treap, Splay Tree & Persistent Segment Tree](#alg-95-treap-splay-tree-persistent-segment-tree) | Treap priorities, split/merge, splay rotations, amortized analysis, persistence, path copying. | std only | [template](../templates/alg/alg_95_treap_splay_persistent_segment_tree.rs) · [tests](../tests/alg/alg_95_treap_splay_persistent_segment_tree.rs) · [solution](../solutions/alg/alg_95_treap_splay_persistent_segment_tree.rs) |
| `ALG-96` | [CDCL SAT Solver with Watched Literals](#alg-96-cdcl-sat-solver-with-watched-literals) | Boolean satisfiability, unit propagation, watched literals, implication graph, 1-UIP learning, backjumping. | std only | [template](../templates/alg/alg_96_cdcl_sat_solver_watched_literals.rs) · [tests](../tests/alg/alg_96_cdcl_sat_solver_watched_literals.rs) · [solution](../solutions/alg/alg_96_cdcl_sat_solver_watched_literals.rs) |
| `ALG-97` | [Buddy & Slab Memory Allocators](#alg-97-buddy-slab-memory-allocators) | Buddy system, free lists by order, coalescing, slab allocation, size classes, fragmentation metrics. | std only | [template](../templates/alg/alg_97_buddy_slab_allocators.rs) · [tests](../tests/alg/alg_97_buddy_slab_allocators.rs) · [solution](../solutions/alg/alg_97_buddy_slab_allocators.rs) |
| `ALG-98` | [LRU-K, CLOCK & ARC Cache Replacement](#alg-98-lru-k-clock-arc-cache-replacement) | LRU-K history, CLOCK reference bits, ARC T1/T2/B1/B2, adaptive target p, ghost lists. | std only | [template](../templates/alg/alg_98_lru_k_clock_arc_cache_replacement.rs) · [tests](../tests/alg/alg_98_lru_k_clock_arc_cache_replacement.rs) · [solution](../solutions/alg/alg_98_lru_k_clock_arc_cache_replacement.rs) |
| `ALG-99` | [LQR & Model Predictive Control](#alg-99-lqr-model-predictive-control) | Discrete Riccati equation, LQR gain, finite horizon MPC, receding horizon, projected gradient, input saturation. | std only | [template](../templates/alg/alg_99_lqr_model_predictive_control.rs) · [tests](../tests/alg/alg_99_lqr_model_predictive_control.rs) · [solution](../solutions/alg/alg_99_lqr_model_predictive_control.rs) |
| `ALG-100` | [Job-Shop Scheduling with Branch-and-Bound](#alg-100-job-shop-scheduling-with-branch-and-bound) | Job-shop scheduling, disjunctive constraints, Giffler-Thompson active schedules, lower bounds, branch-and-bound. | std only | [template](../templates/alg/alg_100_job_shop_scheduling_branch_bound.rs) · [tests](../tests/alg/alg_100_job_shop_scheduling_branch_bound.rs) · [solution](../solutions/alg/alg_100_job_shop_scheduling_branch_bound.rs) |
| `ALG-101` | [Tarjan SCC, Bridges & Articulation Points](#alg-101-tarjan-scc-bridges-articulation-points) | Tarjan lowlink, DFS stack, SCC condensation, bridge and articulation-point conditions, parent-edge handling. | std only | [template](../templates/alg/alg_101_tarjan_scc_bridges_articulation_points.rs) · [tests](../tests/alg/alg_101_tarjan_scc_bridges_articulation_points.rs) · [solution](../solutions/alg/alg_101_tarjan_scc_bridges_articulation_points.rs) |
| `ALG-102` | [Disjoint-Set Union, Kruskal & Prim MSTs](#alg-102-disjoint-set-union-kruskal-prim-msts) | Path compression, union by size, connected components, edge sorting, Prim priority queue, MST weight. | std only | [template](../templates/alg/alg_102_kruskal_prim_mst_dsu.rs) · [tests](../tests/alg/alg_102_kruskal_prim_mst_dsu.rs) · [solution](../solutions/alg/alg_102_kruskal_prim_mst_dsu.rs) |
| `ALG-103` | [Bellman-Ford & Floyd-Warshall Negative Cycles](#alg-103-bellman-ford-floyd-warshall-negative-cycles) | Edge relaxation, negative cycles, reachability, INF handling, all-pairs DP, path reconstruction. | std only | [template](../templates/alg/alg_103_bellman_ford_floyd_warshall_negative_cycles.rs) · [tests](../tests/alg/alg_103_bellman_ford_floyd_warshall_negative_cycles.rs) · [solution](../solutions/alg/alg_103_bellman_ford_floyd_warshall_negative_cycles.rs) |
| `ALG-104` | [2-SAT via Implication Graph & SCCs](#alg-104-2-sat-via-implication-graph-sccs) | 2-CNF clauses, implication graph, contrapositive edges, Kosaraju SCCs, topological order, assignment extraction. | std only | [template](../templates/alg/alg_104_two_sat_implication_graph_scc.rs) · [tests](../tests/alg/alg_104_two_sat_implication_graph_scc.rs) · [solution](../solutions/alg/alg_104_two_sat_implication_graph_scc.rs) |
| `ALG-105` | [KMP, Z-Algorithm & Rabin-Karp Search](#alg-105-kmp-z-algorithm-rabin-karp-search) | Prefix function, failure links, Z-box, rolling hash, collision verification, byte slicing. | std only | [template](../templates/alg/alg_105_kmp_z_rabin_karp_string_search.rs) · [tests](../tests/alg/alg_105_kmp_z_rabin_karp_string_search.rs) · [solution](../solutions/alg/alg_105_kmp_z_rabin_karp_string_search.rs) |
| `ALG-106` | [B+ Tree Page Index & Range Scans](#alg-106-b-tree-page-index-range-scans) | B+ tree leaves, separator keys, node splits, linked leaf traversal, tree height, range queries. | std only | [template](../templates/alg/alg_106_b_plus_tree_page_index.rs) · [tests](../tests/alg/alg_106_b_plus_tree_page_index.rs) · [solution](../solutions/alg/alg_106_b_plus_tree_page_index.rs) |
| `ALG-107` | [LSM-Tree Engine with WAL & Compaction](#alg-107-lsm-tree-engine-with-wal-compaction) | Memtable, SSTable, bloom filter, write-ahead log, tombstones, compaction, newest-wins reads. | std only | [template](../templates/alg/alg_107_lsm_tree_engine_wal_compaction.rs) · [tests](../tests/alg/alg_107_lsm_tree_engine_wal_compaction.rs) · [solution](../solutions/alg/alg_107_lsm_tree_engine_wal_compaction.rs) |
| `ALG-108` | [ARIES Write-Ahead-Log Crash Recovery](#alg-108-aries-write-ahead-log-crash-recovery) | Write-ahead logging, page LSN, redo, undo chains, loser transactions, compensation log records (CLRs). | std only | [template](../templates/alg/alg_108_aries_wal_recovery.rs) · [tests](../tests/alg/alg_108_aries_wal_recovery.rs) · [solution](../solutions/alg/alg_108_aries_wal_recovery.rs) |
| `ALG-109` | [MVCC Snapshot Isolation & Serializability](#alg-109-mvcc-snapshot-isolation-serializability) | Multi-version concurrency control, snapshot isolation, write-write conflicts, read sets, serializable validation, version chains. | std only | [template](../templates/alg/alg_109_mvcc_serializable_transactions.rs) · [tests](../tests/alg/alg_109_mvcc_serializable_transactions.rs) · [solution](../solutions/alg/alg_109_mvcc_serializable_transactions.rs) |
| `ALG-110` | [State-Based CRDTs: Counters, LWW & OR-Set](#alg-110-state-based-crdts-counters-lww-or-set) | Join-semilattice, per-replica counters, last-writer-wins timestamps, add-wins observed-remove set, merge laws. | std only | [template](../templates/alg/alg_110_crdts_counters_lww_orset.rs) · [tests](../tests/alg/alg_110_crdts_counters_lww_orset.rs) · [solution](../solutions/alg/alg_110_crdts_counters_lww_orset.rs) |
| `ALG-111` | [Vector Clocks & Causal Broadcast](#alg-111-vector-clocks-causal-broadcast) | Vector clocks, happens-before partial order, concurrency detection, causal ordering, pending buffers. | std only | [template](../templates/alg/alg_111_vector_clocks_causal_broadcast.rs) · [tests](../tests/alg/alg_111_vector_clocks_causal_broadcast.rs) · [solution](../solutions/alg/alg_111_vector_clocks_causal_broadcast.rs) |
| `ALG-112` | [Chandy-Lamport Distributed Snapshot](#alg-112-chandy-lamport-distributed-snapshot) | Global states, consistent cuts, marker messages, FIFO channel recording, in-transit messages, snapshot completion. | std only | [template](../templates/alg/alg_112_chandy_lamport_distributed_snapshot.rs) · [tests](../tests/alg/alg_112_chandy_lamport_distributed_snapshot.rs) · [solution](../solutions/alg/alg_112_chandy_lamport_distributed_snapshot.rs) |
| `ALG-113` | [Two-Phase Commit & Saga Coordinator](#alg-113-two-phase-commit-saga-coordinator) | 2PC prepare/commit phases, atomic commit, participant states, saga compensation, failure recovery. | std only | [template](../templates/alg/alg_113_two_phase_commit_saga_coordinator.rs) · [tests](../tests/alg/alg_113_two_phase_commit_saga_coordinator.rs) · [solution](../solutions/alg/alg_113_two_phase_commit_saga_coordinator.rs) |
| `ALG-114` | [RV32I RISC-V Instruction-Set Emulator](#alg-114-rv32i-risc-v-instruction-set-emulator) | RISC-V RV32I encoding, immediate sign extension, PC-relative branches, load/store, ECALL halt. | std only | [template](../templates/alg/alg_114_riscv_rv32i_emulator.rs) · [tests](../tests/alg/alg_114_riscv_rv32i_emulator.rs) · [solution](../solutions/alg/alg_114_riscv_rv32i_emulator.rs) |
| `ALG-115` | [ELF64 Parser & Static Relocation Linker](#alg-115-elf64-parser-static-relocation-linker) | ELF64 layout, bounds-checked parsing, program/section headers, symbol tables, relocations, linker sections. | std only | [template](../templates/alg/alg_115_elf64_parser_relocation_linker.rs) · [tests](../tests/alg/alg_115_elf64_parser_relocation_linker.rs) · [solution](../solutions/alg/alg_115_elf64_parser_relocation_linker.rs) |
| `ALG-116` | [Set-Associative Cache Hierarchy Simulator](#alg-116-set-associative-cache-hierarchy-simulator) | Set indexing, tag matching, associativity, LRU replacement, hit rate, average memory access time (AMAT). | std only | [template](../templates/alg/alg_116_cache_hierarchy_simulator.rs) · [tests](../tests/alg/alg_116_cache_hierarchy_simulator.rs) · [solution](../solutions/alg/alg_116_cache_hierarchy_simulator.rs) |
| `ALG-117` | [Bimodal & Gshare Branch Predictor Simulator](#alg-117-bimodal-gshare-branch-predictor-simulator) | Two-bit saturating counters, bimodal indexing, global branch history, XOR indexing (gshare), predictor warmup. | std only | [template](../templates/alg/alg_117_branch_predictor_simulator.rs) · [tests](../tests/alg/alg_117_branch_predictor_simulator.rs) · [solution](../solutions/alg/alg_117_branch_predictor_simulator.rs) |
| `ALG-118` | [Thompson NFA Regular Expression Engine](#alg-118-thompson-nfa-regular-expression-engine) | Thompson construction, epsilon transitions, state sets, NFA simulation, regex parsing, repetition operators. | std only | [template](../templates/alg/alg_118_thompson_nfa_regex_engine.rs) · [tests](../tests/alg/alg_118_thompson_nfa_regex_engine.rs) · [solution](../solutions/alg/alg_118_thompson_nfa_regex_engine.rs) |
| `ALG-119` | [Salsa-Style Incremental Query Engine](#alg-119-salsa-style-incremental-query-engine) | Incremental computation, query dependencies, memoization, revisions, dirty propagation, lazy recomputation. | std only | [template](../templates/alg/alg_119_salsa_incremental_query_engine.rs) · [tests](../tests/alg/alg_119_salsa_incremental_query_engine.rs) · [solution](../solutions/alg/alg_119_salsa_incremental_query_engine.rs) |
| `ALG-120` | [TSO Memory-Model Litmus Simulator](#alg-120-tso-memory-model-litmus-simulator) | Total Store Order, store buffers, memory model litmus tests, operational semantics, outcome enumeration, SC comparison. | std only | [template](../templates/alg/alg_120_tso_memory_model_litmus_simulator.rs) · [tests](../tests/alg/alg_120_tso_memory_model_litmus_simulator.rs) · [solution](../solutions/alg/alg_120_tso_memory_model_litmus_simulator.rs) |
| `ALG-121` | [Bloom & Cuckoo Filters](#alg-121-bloom-cuckoo-filters) | Bloom filter bit arrays, k hash functions, false positives, Cuckoo hashing, fingerprints, bucket relocation, mergeability. | std only | [template](../templates/alg/alg_121_bloom_cuckoo_filter.rs) · [tests](../tests/alg/alg_121_bloom_cuckoo_filter.rs) · [solution](../solutions/alg/alg_121_bloom_cuckoo_filter.rs) |
| `ALG-122` | [HPACK Header Compression (RFC 7541)](#alg-122-hpack-header-compression-rfc-7541) | Prefix integers, static table, dynamic table eviction, indexed/literal representations, header list decoding, RFC 7541. | std only | [template](../templates/alg/alg_122_hpack_header_compression.rs) · [tests](../tests/alg/alg_122_hpack_header_compression.rs) · [solution](../solutions/alg/alg_122_hpack_header_compression.rs) |
| `ALG-123` | [Token Bucket Policing & WFQ Scheduler](#alg-123-token-bucket-policing-wfq-scheduler) | Token bucket, burst, refill, policing, weighted fair queueing, virtual finish time, packet scheduling. | std only | [template](../templates/alg/alg_123_token_bucket_wfq_scheduler.rs) · [tests](../tests/alg/alg_123_token_bucket_wfq_scheduler.rs) · [solution](../solutions/alg/alg_123_token_bucket_wfq_scheduler.rs) |
| `ALG-124` | [TLS 1.3 Key Schedule over HKDF-SHA256](#alg-124-tls-13-key-schedule-over-hkdf-sha256) | SHA-256, HMAC, HKDF, HKDF-Expand-Label, transcript hash, TLS 1.3 key schedule, traffic keys and IVs. | std only | [template](../templates/alg/alg_124_tls13_key_schedule_hkdf.rs) · [tests](../tests/alg/alg_124_tls13_key_schedule_hkdf.rs) · [solution](../solutions/alg/alg_124_tls13_key_schedule_hkdf.rs) |
| `ALG-125` | [Shamir Secret Sharing & Feldman VSS](#alg-125-shamir-secret-sharing-feldman-vss) | Polynomial interpolation, Lagrange basis, finite fields, Mersenne prime 2^61-1, threshold schemes, Feldman commitments. | std only | [template](../templates/alg/alg_125_shamir_secret_sharing_feldman_vss.rs) · [tests](../tests/alg/alg_125_shamir_secret_sharing_feldman_vss.rs) · [solution](../solutions/alg/alg_125_shamir_secret_sharing_feldman_vss.rs) |
| `ALG-126` | [KD-Tree & Ball-Tree Nearest Neighbors](#alg-126-kd-tree-ball-tree-nearest-neighbors) | KD-tree construction, bounding boxes, nearest-neighbor pruning, range search, ball tree, triangle-inequality pruning. | std only | [template](../templates/alg/alg_126_kd_tree_ball_tree_nearest_neighbor.rs) · [tests](../tests/alg/alg_126_kd_tree_ball_tree_nearest_neighbor.rs) · [solution](../solutions/alg/alg_126_kd_tree_ball_tree_nearest_neighbor.rs) |
| `ALG-127` | [Sobol Quasi-Monte Carlo & Variance Reduction](#alg-127-sobol-quasi-monte-carlo-variance-reduction) | Low-discrepancy sequences, Sobol direction numbers, Gray code, quasi-Monte Carlo, antithetic variates, control variates, standard error. | std only | [template](../templates/alg/alg_127_sobol_quasi_monte_carlo_variance_reduction.rs) · [tests](../tests/alg/alg_127_sobol_quasi_monte_carlo_variance_reduction.rs) · [solution](../solutions/alg/alg_127_sobol_quasi_monte_carlo_variance_reduction.rs) |
| `ALG-128` | [Crank-Nicolson Heat Equation Solver](#alg-128-crank-nicolson-heat-equation-solver) | Heat equation, finite differences, Crank-Nicolson implicit scheme, tridiagonal solve, Thomas algorithm, Dirichlet boundaries. | std only | [template](../templates/alg/alg_128_crank_nicolson_heat_equation.rs) · [tests](../tests/alg/alg_128_crank_nicolson_heat_equation.rs) · [solution](../solutions/alg/alg_128_crank_nicolson_heat_equation.rs) |
| `ALG-129` | [Exact Rationals & Symbolic Differentiation](#alg-129-exact-rationals-symbolic-differentiation) | Exact rational arithmetic, gcd normalization, expression trees, simplification rules, symbolic differentiation, chain/product rules. | std only | [template](../templates/alg/alg_129_exact_rational_symbolic_differentiation.rs) · [tests](../tests/alg/alg_129_exact_rational_symbolic_differentiation.rs) · [solution](../solutions/alg/alg_129_exact_rational_symbolic_differentiation.rs) |
| `ALG-130` | [SMILES Parser & Morgan Fingerprints](#alg-130-smiles-parser-morgan-fingerprints) | SMILES grammar, atom/bond parsing, ring closures, branches, molecular graph, Morgan invariants, circular fingerprints. | std only | [template](../templates/alg/alg_130_smiles_parser_morgan_fingerprints.rs) · [tests](../tests/alg/alg_130_smiles_parser_morgan_fingerprints.rs) · [solution](../solutions/alg/alg_130_smiles_parser_morgan_fingerprints.rs) |
| `ALG-131` | [Fitch Parsimony & Bootstrap Phylogenetics](#alg-131-fitch-parsimony-bootstrap-phylogenetics) | Fitch algorithm, parsimony score, set intersection/union, split bipartitions, bootstrap resampling, phylogenetic trees. | std only | [template](../templates/alg/alg_131_fitch_parsimony_bootstrap_phylogenetics.rs) · [tests](../tests/alg/alg_131_fitch_parsimony_bootstrap_phylogenetics.rs) · [solution](../solutions/alg/alg_131_fitch_parsimony_bootstrap_phylogenetics.rs) |
| `ALG-132` | [Price-Time Limit Order Book Matching Engine](#alg-132-price-time-limit-order-book-matching-engine) | Limit order book, price-time priority, FIFO queues, market orders, partial fills, spread, cancellation. | std only | [template](../templates/alg/alg_132_limit_order_book_matching_engine.rs) · [tests](../tests/alg/alg_132_limit_order_book_matching_engine.rs) · [solution](../solutions/alg/alg_132_limit_order_book_matching_engine.rs) |
| `ALG-133` | [Monte Carlo Options with Antithetic & Control Variates](#alg-133-monte-carlo-options-with-antithetic-control-variates) | Geometric Brownian motion, Black-Scholes formula, Monte Carlo standard error, antithetic variates, control variates, LCG and Box-Muller normals. | std only | [template](../templates/alg/alg_133_monte_carlo_options_antithetic_control_variates.rs) · [tests](../tests/alg/alg_133_monte_carlo_options_antithetic_control_variates.rs) · [solution](../solutions/alg/alg_133_monte_carlo_options_antithetic_control_variates.rs) |
| `ALG-134` | [CART Decision Trees & Random Forests](#alg-134-cart-decision-trees-random-forests) | CART, Gini impurity, recursive partitioning, threshold search, bootstrap sampling, feature bagging, ensemble voting. | std only | [template](../templates/alg/alg_134_cart_decision_tree_random_forest.rs) · [tests](../tests/alg/alg_134_cart_decision_tree_random_forest.rs) · [solution](../solutions/alg/alg_134_cart_decision_tree_random_forest.rs) |
| `ALG-135` | [Logistic/Softmax Regression & Classification Metrics](#alg-135-logisticsoftmax-regression-classification-metrics) | Sigmoid, softmax, cross-entropy, gradient descent, L2 regularization, log loss, ROC AUC, confusion matrix. | std only | [template](../templates/alg/alg_135_softmax_logistic_regression_metrics.rs) · [tests](../tests/alg/alg_135_softmax_logistic_regression_metrics.rs) · [solution](../solutions/alg/alg_135_softmax_logistic_regression_metrics.rs) |
| `ALG-136` | [PCA & Whitening via Jacobi Eigendecomposition](#alg-136-pca-whitening-via-jacobi-eigendecomposition) | Covariance matrix, Jacobi eigenvalue algorithm, eigenvectors, explained variance, projection, reconstruction, whitening. | std only | [template](../templates/alg/alg_136_pca_whitening_eigendecomposition.rs) · [tests](../tests/alg/alg_136_pca_whitening_eigendecomposition.rs) · [solution](../solutions/alg/alg_136_pca_whitening_eigendecomposition.rs) |
| `ALG-137` | [Value Iteration, Q-Learning & SARSA](#alg-137-value-iteration-q-learning-sarsa) | Markov decision processes, Bellman optimality, value iteration, Q-learning, SARSA, epsilon-greedy exploration, greedy policy. | std only | [template](../templates/alg/alg_137_q_learning_sarsa_value_iteration.rs) · [tests](../tests/alg/alg_137_q_learning_sarsa_value_iteration.rs) · [solution](../solutions/alg/alg_137_q_learning_sarsa_value_iteration.rs) |
| `ALG-138` | [Gaussian Mixture Models with Expectation-Maximization](#alg-138-gaussian-mixture-models-with-expectation-maximization) | Mixture of Gaussians, expectation-maximization, log-sum-exp responsibilities, M-step parameter updates, likelihood monotonicity. | std only | [template](../templates/alg/alg_138_gaussian_mixture_em.rs) · [tests](../tests/alg/alg_138_gaussian_mixture_em.rs) · [solution](../solutions/alg/alg_138_gaussian_mixture_em.rs) |
| `ALG-139` | [Held-Karp TSP & 2-Opt Local Search](#alg-139-held-karp-tsp-2-opt-local-search) | Traveling salesman problem, Held-Karp bitmask DP, path reconstruction, nearest-neighbor heuristic, 2-opt local search. | std only | [template](../templates/alg/alg_139_held_karp_tsp_two_opt.rs) · [tests](../tests/alg/alg_139_held_karp_tsp_two_opt.rs) · [solution](../solutions/alg/alg_139_held_karp_tsp_two_opt.rs) |
| `ALG-140` | [Sweep-Line Segment Intersection Reporting](#alg-140-sweep-line-segment-intersection-reporting) | Computational geometry, orientation predicate, segment intersection, sweep line, event ordering, active interval queries. | std only | [template](../templates/alg/alg_140_sweep_line_segment_intersections.rs) · [tests](../tests/alg/alg_140_sweep_line_segment_intersections.rs) · [solution](../solutions/alg/alg_140_sweep_line_segment_intersections.rs) |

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

<a id="alg-41-hyperloglog-flajolet-martin-cardinality-sketches"></a>

## ALG-41 — HyperLogLog & Flajolet-Martin Cardinality Sketches

**ID:** `alg_41_hyperloglog_flajolet_martin_cardinality` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Estimate distinct stream cardinality in fixed memory with HyperLogLog registers, linear-counting small-range correction and sketch merges.

- **Core Concepts:** HyperLogLog registers, harmonic-mean estimator, linear counting, mergeability.
- **Stretch:** Implement sparse HLL plus bias correction and validate against exact cardinalities across a 100x range.
- **Architecture:** Implements HyperLogLog(p) with 2^p u8 registers, a deterministic FNV-1a hash with avalanche finalizer, leading-zero rank updates, alpha correction, linear counting for small cardinalities, and register-wise merge.
- **Starter / Tests / Reference:** [`templates/alg/alg_41_hyperloglog_flajolet_martin_cardinality.rs`](../templates/alg/alg_41_hyperloglog_flajolet_martin_cardinality.rs) · [`tests/alg/alg_41_hyperloglog_flajolet_martin_cardinality.rs`](../tests/alg/alg_41_hyperloglog_flajolet_martin_cardinality.rs) · [`solutions/alg/alg_41_hyperloglog_flajolet_martin_cardinality.rs`](../solutions/alg/alg_41_hyperloglog_flajolet_martin_cardinality.rs)

### Exercises

1. Add the Flajolet-Martin PCSA estimator as a comparison baseline and plot relative error curves.
2. Support sparse representation below a threshold and promote to dense registers on growth.
3. Add configurable hashing (seedable) and empirical bias correction for medium ranges.
4. Benchmark memory versus standard-error tradeoffs for p in 4..16 on 1M synthetic keys.

### Progressive Hints

<details><summary>Hint 1</summary>

Use the low p bits of the hash as the register index and leading zeros of the remaining bits as rank.

</details>
<details><summary>Hint 2</summary>

Switch to linear counting when the raw estimate is at most 2.5m and some registers are still zero.

</details>
<details><summary>Hint 3</summary>

Merging is a register-wise maximum; clear() resets the sketch for reuse.

</details>

### References

- Flajolet, Fusy, Gandouet & Meunier, HyperLogLog: the analysis of a near-optimal cardinality estimation algorithm (AofA 2007)
- Heule, Nunkesser & Hall, HyperLogLog in Practice (EDBT 2013)
- Redis documentation: HyperLogLog (redis.io/docs/data-types/hyperloglog/)

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-41 && ./catalogue/project_grader/pgrade grade --project ALG-41`

---

<a id="alg-42-count-min-sketch-misra-gries-heavy-hitters"></a>

## ALG-42 — Count-Min Sketch & Misra-Gries Heavy Hitters

**ID:** `alg_42_count_min_sketch_misra_gries_heavy_hitters` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Combine a Count-Min point-query sketch with Misra-Gries k-counter heavy-hitter summaries for streaming frequency estimation.

- **Core Concepts:** Count-Min Sketch, Misra-Gries, heavy hitters, turnstile/stream updates.
- **Stretch:** Add MergeableSummaries and range heavy-hitter queries.
- **Architecture:** CountMinSketch stores width x depth counters with seeded splitmix hashes for conservative point estimates; MisraGries maintains at most k-1 weighted candidates with global decrement steps and lower-bound queries.
- **Starter / Tests / Reference:** [`templates/alg/alg_42_count_min_sketch_misra_gries_heavy_hitters.rs`](../templates/alg/alg_42_count_min_sketch_misra_gries_heavy_hitters.rs) · [`tests/alg/alg_42_count_min_sketch_misra_gries_heavy_hitters.rs`](../tests/alg/alg_42_count_min_sketch_misra_gries_heavy_hitters.rs) · [`solutions/alg/alg_42_count_min_sketch_misra_gries_heavy_hitters.rs`](../solutions/alg/alg_42_count_min_sketch_misra_gries_heavy_hitters.rs)

### Exercises

1. Extend Count-Min to range queries with a dyadic interval decomposition.
2. Implement a mergeable Misra-Gries by adding counters and subtracting the overlapping mass.
3. Add weighted updates and test heavy hitters on Zipfian streams.
4. Compare error bounds experimentally against exact HashMap counts.

### Progressive Hints

<details><summary>Hint 1</summary>

Use independent hash rows for Count-Min estimates and take the minimum across rows.

</details>
<details><summary>Hint 2</summary>

In Misra-Gries, increment a counter; when the table reaches k, decrement every counter and delete zeros.

</details>
<details><summary>Hint 3</summary>

Both structures accept pre-hashed keys for deterministic composition.

</details>

### References

- Cormode & Muthukrishnan, An Improved Data Stream Summary: The Count-Min Sketch and its Applications (JCSS 2005)
- Misra & Gries, Finding repeated elements (Science of Computer Programming 1982)
- Cormode, Misra-Gries Summaries (Encyclopedia of Algorithms)

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-42 && ./catalogue/project_grader/pgrade grade --project ALG-42`

---

<a id="alg-43-cuckoo-hashing-hopscotch-hashing"></a>

## ALG-43 — Cuckoo Hashing & Hopscotch Hashing

**ID:** `alg_43_cuckoo_hashing_hopscotch_hashing` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Implement two high-load open-addressing maps: Cuckoo hashing with two choices and eviction chains, and Hopscotch hashing with bounded neighborhoods.

- **Core Concepts:** Two-hash cuckoo tables, eviction chains, rehash, hopscotch neighborhoods, displacement.
- **Stretch:** Add concurrent lock-striped cuckoo/hopscotch variants and measure throughput.
- **Architecture:** CuckooMap indexes with two splitmix-derived hash functions and a randomized eviction walk with rehash on cycles; HopscotchMap keeps entries within 32 slots of home by relocating items into free slots and growing at 70% load.
- **Starter / Tests / Reference:** [`templates/alg/alg_43_cuckoo_hashing_hopscotch_hashing.rs`](../templates/alg/alg_43_cuckoo_hashing_hopscotch_hashing.rs) · [`tests/alg/alg_43_cuckoo_hashing_hopscotch_hashing.rs`](../tests/alg/alg_43_cuckoo_hashing_hopscotch_hashing.rs) · [`solutions/alg/alg_43_cuckoo_hashing_hopscotch_hashing.rs`](../solutions/alg/alg_43_cuckoo_hashing_hopscotch_hashing.rs)

### Exercises

1. Compare average probe lengths of cuckoo and hopscotch maps at 50-90% load.
2. Add deletion support with tombstones or backward-shift cleanup to hopscotch.
3. Use a universal-family hash and test adversarial key patterns.
4. Implement an iterator yielding all live key/value pairs deterministically.

### Progressive Hints

<details><summary>Hint 1</summary>

For cuckoo hashing, keep probing when both candidate slots are occupied by evicting one entry and retrying.

</details>
<details><summary>Hint 2</summary>

Rehash by doubling capacity once an insertion chain fails or the load-factor threshold is crossed.

</details>
<details><summary>Hint 3</summary>

For hopscotch, search only the 32-slot neighborhood and move an entry into a free slot while preserving distances.

</details>

### References

- Pagh & Rodler, Cuckoo Hashing (Journal of Algorithms 2004)
- Herlihy, Shavit & Tzafrir, Hopscotch Hashing (DISC 2008)

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-43 && ./catalogue/project_grader/pgrade grade --project ALG-43`

---

<a id="alg-44-wavelet-tree-range-quantile-index"></a>

## ALG-44 — Wavelet Tree & Range Quantile Index

**ID:** `alg_44_wavelet_tree_range_quantile_index` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Build a wavelet matrix supporting O(log sigma) rank, k-th smallest in a subarray, count <= x and range quantile queries.

- **Core Concepts:** Wavelet matrix, rank/select, range quantile, stable partitioning.
- **Stretch:** Implement range predecessor/successor and dynamic updates.
- **Architecture:** WaveletMatrix::build records prefix-zero counts per bit level and zero-partition midpoints; rank, kth and count_less walk the levels using zero-prefix ranks.
- **Starter / Tests / Reference:** [`templates/alg/alg_44_wavelet_tree_range_quantile_index.rs`](../templates/alg/alg_44_wavelet_tree_range_quantile_index.rs) · [`tests/alg/alg_44_wavelet_tree_range_quantile_index.rs`](../tests/alg/alg_44_wavelet_tree_range_quantile_index.rs) · [`solutions/alg/alg_44_wavelet_tree_range_quantile_index.rs`](../solutions/alg/alg_44_wavelet_tree_range_quantile_index.rs)

### Exercises

1. Add range frequency (rank of a value in [l,r)) and range predecessor/successor queries.
2. Extend to a compressed wavelet tree over a coordinate-compressed alphabet.
3. Measure memory and query latency against a segment tree of sorted arrays.
4. Support updates via a dynamic wavelet matrix or Fenwick-of-wavelets.

### Progressive Hints

<details><summary>Hint 1</summary>

Store prefix_zeros[level][i] = number of zeros in the first i entries at that level.

</details>
<details><summary>Hint 2</summary>

To descend a level, map [l,r) to zero or one partitions using prefix zeros and the level midpoint.

</details>
<details><summary>Hint 3</summary>

For kth, decide left/right by comparing k to the number of zeros in the current range.

</details>

### References

- Grossi, Gupta & Vitter, High-order entropy-compressed text indexes (SODA 2003)
- Navarro & Mäkinen, Compressed full-text indexes (ACM Computing Surveys 2007)
- Claude, Navarro & Ordóñez, Wavelet trees for all (Journal of Discrete Algorithms 2014)

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-44 && ./catalogue/project_grader/pgrade grade --project ALG-44`

---

<a id="alg-45-minhash-simhash-near-duplicate-detection"></a>

## ALG-45 — MinHash & SimHash Near-Duplicate Detection

**ID:** `alg_45_minhash_simhash_near_duplicate` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Estimate Jaccard similarity with MinHash signatures and detect near-duplicates with 64-bit SimHash and a banded candidate index.

- **Core Concepts:** MinHash, Jaccard estimation, SimHash, Hamming distance, LSH bands.
- **Stretch:** Build a full LSH pipeline with recall/precision evaluation on generated documents.
- **Architecture:** minhash_signature computes deterministic min-hash per seed over sorted features; simhash_weighted votes bits with signed weights; SimHashIndex uses bands to return candidate IDs filtered by Hamming distance.
- **Starter / Tests / Reference:** [`templates/alg/alg_45_minhash_simhash_near_duplicate.rs`](../templates/alg/alg_45_minhash_simhash_near_duplicate.rs) · [`tests/alg/alg_45_minhash_simhash_near_duplicate.rs`](../tests/alg/alg_45_minhash_simhash_near_duplicate.rs) · [`solutions/alg/alg_45_minhash_simhash_near_duplicate.rs`](../solutions/alg/alg_45_minhash_simhash_near_duplicate.rs)

### Exercises

1. Add MinHash LSH banding and measure recall/precision tradeoffs.
2. Support weighted features in MinHash and streaming signature updates.
3. Implement a denser SimHash index using multi-index hashing.
4. Evaluate on a synthetic corpus with known near-duplicate pairs.

### Progressive Hints

<details><summary>Hint 1</summary>

MinHash signatures need independent hash functions; using a fixed seed per coordinate makes signatures mergeable and reproducible.

</details>
<details><summary>Hint 2</summary>

SimHash sets each bit from the sign of the weighted feature votes; close documents differ in few bits.

</details>
<details><summary>Hint 3</summary>

Band the 64-bit SimHash into buckets to reduce candidate comparisons.

</details>

### References

- Broder, On the resemblance and containment of documents (SEQUENCES 1997)
- Charikar, Similarity estimation techniques from rounding algorithms (STOC 2002)
- Leskovec, Rajaraman & Ullman, Mining of Massive Datasets (Chapter 3)

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-45 && ./catalogue/project_grader/pgrade grade --project ALG-45`

---

<a id="alg-46-t-digest-reservoir-sampling-quantile-sketches"></a>

## ALG-46 — t-digest & Reservoir Sampling Quantile Sketches

**ID:** `alg_46_t_digest_reservoir_quantile_sketches` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Implement deterministic reservoir sampling and a t-digest-style centroid sketch with scale-aware merging and quantile queries.

- **Core Concepts:** Reservoir sampling, LCG, centroid merging, quantile estimation, mergeable sketches.
- **Stretch:** Implement KLL quantiles and compare accuracy per byte against t-digest.
- **Architecture:** ReservoirSampler uses Algorithm R with a seeded LCG; TDigest buffers points, compresses centroids with a 4q(1-q)/compression weight limit and answers quantiles by interpolating centroid midpoints.
- **Starter / Tests / Reference:** [`templates/alg/alg_46_t_digest_reservoir_quantile_sketches.rs`](../templates/alg/alg_46_t_digest_reservoir_quantile_sketches.rs) · [`tests/alg/alg_46_t_digest_reservoir_quantile_sketches.rs`](../tests/alg/alg_46_t_digest_reservoir_quantile_sketches.rs) · [`solutions/alg/alg_46_t_digest_reservoir_quantile_sketches.rs`](../solutions/alg/alg_46_t_digest_reservoir_quantile_sketches.rs)

### Exercises

1. Add KLL or Greenwald-Khanna sketches and compare quantile error.
2. Track min/max and implement a streaming CDF query.
3. Benchmark t-digest quantiles on skewed and multimodal distributions.
4. Extend reservoir sampling to weighted items and sliding windows.

### Progressive Hints

<details><summary>Hint 1</summary>

Use Algorithm R with the number of seen items for unbiased reservoir replacement.

</details>
<details><summary>Hint 2</summary>

During t-digest compression, cap combined centroid weight by the q-dependent limit so tails stay accurate.

</details>
<details><summary>Hint 3</summary>

Merge by combining buffers and centroids, then recompress.

</details>

### References

- Vitter, Random sampling with a reservoir (ACM TOMS 1985)
- Dunning & Ertl, Computing extremely accurate quantiles using t-digests (arXiv:1902.04023)
- Greenwald & Khanna, Space-efficient online computation of quantile summaries (SIGMOD 2001)

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-46 && ./catalogue/project_grader/pgrade grade --project ALG-46`

---

<a id="alg-47-dinic-push-relabel-max-flow"></a>

## ALG-47 — Dinic & Push-Relabel Max Flow

**ID:** `alg_47_dinic_push_relabel_max_flow` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Solve maximum s-t flow with Dinic level graphs and push-relabel with height labels, excess tracking and residual min-cut extraction.

- **Core Concepts:** Residual networks, BFS level graph, blocking flow, push-relabel, min-cut.
- **Stretch:** Add capacity scaling and verify min-cut/flow duality on adversarial graphs.
- **Architecture:** FlowNetwork stores paired forward/reverse edges with flow fields; max_flow_dinic builds level graphs and runs blocking-flow DFS; max_flow_push_relabel initializes height and excess, discharges active vertices and relabels; min_cut_reachable BFSes residual edges.
- **Starter / Tests / Reference:** [`templates/alg/alg_47_dinic_push_relabel_max_flow.rs`](../templates/alg/alg_47_dinic_push_relabel_max_flow.rs) · [`tests/alg/alg_47_dinic_push_relabel_max_flow.rs`](../tests/alg/alg_47_dinic_push_relabel_max_flow.rs) · [`solutions/alg/alg_47_dinic_push_relabel_max_flow.rs`](../solutions/alg/alg_47_dinic_push_relabel_max_flow.rs)

### Exercises

1. Add capacity scaling Dinic to improve performance on large capacities.
2. Implement gap and global relabeling heuristics for push-relabel.
3. Extend to lower bounds on edges and circulation feasibility.
4. Compare both solvers on random sparse networks and verify min-cut capacity equals flow.

### Progressive Hints

<details><summary>Hint 1</summary>

Always pair each forward edge with a zero-capacity reverse edge so residual capacity updates are reversible.

</details>
<details><summary>Hint 2</summary>

In Dinic, advance the current-arc iterator when an edge cannot push so each edge is scanned once per phase.

</details>
<details><summary>Hint 3</summary>

In push-relabel, maintain valid heights h[u] <= h[v]+1 over residual edges and relabel to min neighbor height + 1.

</details>

### References

- Dinic, Algorithm for solution of a problem of maximum flow in networks with power estimation (Soviet Math Doklady 1970)
- Goldberg & Tarjan, A new approach to the maximum-flow problem (JACM 1988)
- Ahuja, Magnanti & Orlin, Network Flows: Theory, Algorithms, and Applications

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-47 && ./catalogue/project_grader/pgrade grade --project ALG-47`

---

<a id="alg-48-min-cost-max-flow-successive-shortest-paths"></a>

## ALG-48 — Min-Cost Max-Flow (Successive Shortest Paths)

**ID:** `alg_48_min_cost_max_flow_successive_shortest_path` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Send maximum flow at minimum cost using successive shortest augmenting paths with negative-cost support via SPFA.

- **Core Concepts:** Residual costs, shortest augmenting paths, negative edges, flow decomposition.
- **Stretch:** Add potentials+Dijkstra min-cost flow and test on larger house-allocation problems.
- **Architecture:** MinCostFlow keeps residual capacities and costs in paired edges; min_cost_max_flow repeatedly finds shortest s-t paths by SPFA, augments bottleneck capacity and accumulates cost until no path remains.
- **Starter / Tests / Reference:** [`templates/alg/alg_48_min_cost_max_flow_successive_shortest_path.rs`](../templates/alg/alg_48_min_cost_max_flow_successive_shortest_path.rs) · [`tests/alg/alg_48_min_cost_max_flow_successive_shortest_path.rs`](../tests/alg/alg_48_min_cost_max_flow_successive_shortest_path.rs) · [`solutions/alg/alg_48_min_cost_max_flow_successive_shortest_path.rs`](../solutions/alg/alg_48_min_cost_max_flow_successive_shortest_path.rs)

### Exercises

1. Replace SPFA with Johnson potentials and Dijkstra after an initial Bellman-Ford pass.
2. Implement min-cost circulation with negative cycles detection.
3. Add multi-source/multi-sink transportation problem helpers.
4. Compare runtime on assignment and flow shop instances.

### Progressive Hints

<details><summary>Hint 1</summary>

Shortest paths in the residual graph must use residual capacities, including reverse edges with negative cost.

</details>
<details><summary>Hint 2</summary>

Because negative costs can appear, use SPFA/Bellman-Ford rather than plain Dijkstra on the first iterations.

</details>
<details><summary>Hint 3</summary>

Augment by the minimum residual capacity along the found path to keep iterations polynomial in practice.

</details>

### References

- Busacker & Gowen, A Procedure for Determining a Family of Minimum-Cost Network Flow Patterns (ORO 1961)
- Ahuja, Magnanti & Orlin, Network Flows (successive shortest path chapter)
- Schrijver, Combinatorial Optimization: Polyhedra and Efficiency

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-48 && ./catalogue/project_grader/pgrade grade --project ALG-48`

---

<a id="alg-49-link-cut-tree-heavy-light-decomposition"></a>

## ALG-49 — Link-Cut Tree & Heavy-Light Decomposition

**ID:** `alg_49_link_cut_tree_heavy_light_decomposition` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Support tree path queries with static Heavy-Light Decomposition and dynamic forest paths with a splay-based Link-Cut Tree.

- **Core Concepts:** Heavy-light decomposition, LCA, splay trees, link-cut trees, dynamic forests.
- **Stretch:** Add subtree aggregates and test amortized link-cut complexity on long access sequences.
- **Architecture:** Hld precomputes parent/depth/subtree sizes/heavy child/chain heads/positions for O(log n) path sum/max and LCA; LinkCutTree uses access/splay/makeroot/link/cut with lazy reversal and sum aggregates.
- **Starter / Tests / Reference:** [`templates/alg/alg_49_link_cut_tree_heavy_light_decomposition.rs`](../templates/alg/alg_49_link_cut_tree_heavy_light_decomposition.rs) · [`tests/alg/alg_49_link_cut_tree_heavy_light_decomposition.rs`](../tests/alg/alg_49_link_cut_tree_heavy_light_decomposition.rs) · [`solutions/alg/alg_49_link_cut_tree_heavy_light_decomposition.rs`](../solutions/alg/alg_49_link_cut_tree_heavy_light_decomposition.rs)

### Exercises

1. Add subtree updates and queries using Euler-tour ordering plus HLD.
2. Support link-cut path maximum with lazy path assignment.
3. Compare LCT and HLD on dynamic connectivity workloads.
4. Implement edge-node expansion for edge-weight path queries.

### Progressive Hints

<details><summary>Hint 1</summary>

In HLD, assign contiguous positions along heavy chains so path queries decompose into O(log n) intervals.

</details>
<details><summary>Hint 2</summary>

In a link-cut tree, access(x) exposes the root-to-x path and splay rotations maintain preferred paths.

</details>
<details><summary>Hint 3</summary>

make_root toggles a reversal flag and swaps children; push lazy flags before rotations.

</details>

### References

- Sleator & Tarjan, A data structure for dynamic trees (JCSS 1983)
- Harel & Tarjan, Fast algorithms for finding nearest common ancestors (SIAM J. Comput. 1984)
- Sleator & Tarjan, Self-adjusting binary search trees (JACM 1985)

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-49 && ./catalogue/project_grader/pgrade grade --project ALG-49`

---

<a id="alg-50-dominator-tree-lengauer-tarjan"></a>

## ALG-50 — Dominator Tree & Lengauer-Tarjan

**ID:** `alg_50_dominator_tree_lengauer_tarjan` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Compute immediate dominators in directed flow graphs and dominance frontiers using iterative Cooper-Harvey-Kennedy refinement.

- **Core Concepts:** Dominators, reverse postorder, idom intersection, dominance frontiers, CFG analysis.
- **Stretch:** Implement the union-find Lengauer-Tarjan algorithm and validate on large CFGs.
- **Architecture:** DominatorTree::new runs DFS for reverse postorder, then iterates idom updates via intersect until fixed point; dominates/dominators walk idom chains and dominance_frontier applies the standard runner algorithm.
- **Starter / Tests / Reference:** [`templates/alg/alg_50_dominator_tree_lengauer_tarjan.rs`](../templates/alg/alg_50_dominator_tree_lengauer_tarjan.rs) · [`tests/alg/alg_50_dominator_tree_lengauer_tarjan.rs`](../tests/alg/alg_50_dominator_tree_lengauer_tarjan.rs) · [`solutions/alg/alg_50_dominator_tree_lengauer_tarjan.rs`](../solutions/alg/alg_50_dominator_tree_lengauer_tarjan.rs)

### Exercises

1. Implement full Lengauer-Tarjan with union-find eval/link and compare performance.
2. Extend to post-dominators using the reversed graph.
3. Integrate with a simple SSA construction pass on reducible graphs.
4. Visualize dominator trees for irreducible CFG examples.

### Progressive Hints

<details><summary>Hint 1</summary>

Build reverse postorder from the root; only reachable nodes have dominators.

</details>
<details><summary>Hint 2</summary>

Intersect two predecessor candidates by walking the one with larger postorder index up its idom chain.

</details>
<details><summary>Hint 3</summary>

Dominance frontier for edge (u,v) walks from u up to idom[v], adding v at each step.

</details>

### References

- Lengauer & Tarjan, A fast algorithm for finding dominators in a flowgraph (TOPLAS 1979)
- Cooper, Harvey & Kennedy, A Simple, Fast Dominance Algorithm (Software Practice & Experience 2001)
- Cytron et al., Efficiently computing static single assignment form and the control dependence graph (TOPLAS 1991)

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-50 && ./catalogue/project_grader/pgrade grade --project ALG-50`

---

<a id="alg-51-gale-shapley-stable-matching-deferred-acceptance"></a>

## ALG-51 — Gale-Shapley Stable Matching & Deferred Acceptance

**ID:** `alg_51_gale_shapley_stable_matching_deferred_acceptance` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Compute proposer-optimal and receiver-optimal stable matchings with the deferred-acceptance algorithm and verify absence of blocking pairs.

- **Core Concepts:** Stable marriage, deferred acceptance, blocking pairs, lattice structure.
- **Stretch:** Extend to many-to-one matching with capacities and test rural-hospitals style properties.
- **Architecture:** gale_shapley maintains free proposers, receiver preference ranks and tentative matches with eviction; receiver_optimal swaps market sides then inverts; is_stable checks ranks for every blocking pair.
- **Starter / Tests / Reference:** [`templates/alg/alg_51_gale_shapley_stable_matching_deferred_acceptance.rs`](../templates/alg/alg_51_gale_shapley_stable_matching_deferred_acceptance.rs) · [`tests/alg/alg_51_gale_shapley_stable_matching_deferred_acceptance.rs`](../tests/alg/alg_51_gale_shapley_stable_matching_deferred_acceptance.rs) · [`solutions/alg/alg_51_gale_shapley_stable_matching_deferred_acceptance.rs`](../solutions/alg/alg_51_gale_shapley_stable_matching_deferred_acceptance.rs)

### Exercises

1. Implement hospital-residents matching with capacities.
2. Add instability counting to guide tie-breaking or preference perturbation.
3. Extend to stable roommates or incomplete preference lists.
4. Test strategy-proofness properties on random preference profiles.

### Progressive Hints

<details><summary>Hint 1</summary>

Use receiver rank tables so comparisons are O(1) per proposal.

</details>
<details><summary>Hint 2</summary>

Each proposer proposes down its list once; receivers keep the best proposal seen so far.

</details>
<details><summary>Hint 3</summary>

Receiver-optimal is obtained by running the same algorithm with roles reversed and inverting the result.

</details>

### References

- Gale & Shapley, College Admissions and the Stability of Marriage (American Mathematical Monthly 1962)
- Gusfield & Irving, The Stable Marriage Problem: Structure and Algorithms (MIT Press 1989)
- Roth & Sotomayor, Two-Sided Matching (Cambridge University Press)

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-51 && ./catalogue/project_grader/pgrade grade --project ALG-51`

---

<a id="alg-52-simulated-annealing-genetic-algorithm-metaheuristics"></a>

## ALG-52 — Simulated Annealing & Genetic Algorithm Metaheuristics

**ID:** `alg_52_simulated_annealing_genetic_algorithm` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Implement deterministic seeded simulated annealing and a binary genetic algorithm for combinatorial and bit-vector optimization.

- **Core Concepts:** Metropolis acceptance, cooling schedules, tournament selection, crossover, mutation, elitism.
- **Stretch:** Implement permutation GA operators and benchmarking on TSPLIB-style instances.
- **Architecture:** Rng is a splitmix-backed LCG; simulated_annealing uses swap moves and geometric cooling; genetic_algorithm evolves bitstrings with tournament selection, one-point crossover, mutation, and elitism.
- **Starter / Tests / Reference:** [`templates/alg/alg_52_simulated_annealing_genetic_algorithm.rs`](../templates/alg/alg_52_simulated_annealing_genetic_algorithm.rs) · [`tests/alg/alg_52_simulated_annealing_genetic_algorithm.rs`](../tests/alg/alg_52_simulated_annealing_genetic_algorithm.rs) · [`solutions/alg/alg_52_simulated_annealing_genetic_algorithm.rs`](../solutions/alg/alg_52_simulated_annealing_genetic_algorithm.rs)

### Exercises

1. Add adaptive restarting or reheating to simulated annealing.
2. Implement permutation crossover (OX/PMX) and test on TSP instances.
3. Add multi-objective Pareto ranking and NSGA-II style selection.
4. Evaluate convergence on benchmark landscapes and tune hyperparameters.

### Progressive Hints

<details><summary>Hint 1</summary>

Use a deterministic PRNG so experimental comparisons are reproducible.

</details>
<details><summary>Hint 2</summary>

Geometric cooling schedules need t_start > typical cost deltas and t_end small enough to freeze.

</details>
<details><summary>Hint 3</summary>

For the GA, preserve the best genomes by elitism and keep mutation probability low.

</details>

### References

- Kirkpatrick, Gelatt & Vecchi, Optimization by Simulated Annealing (Science 1983)
- Holland, Adaptation in Natural and Artificial Systems (University of Michigan Press 1975)
- Goldberg, Genetic Algorithms in Search, Optimization, and Machine Learning (1989)

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-52 && ./catalogue/project_grader/pgrade grade --project ALG-52`

---

<a id="alg-53-suffix-automaton-eertree-palindromic-tree"></a>

## ALG-53 — Suffix Automaton & Eertree Palindromic Tree

**ID:** `alg_53_suffix_automaton_eertree_palindromic_tree` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Build a suffix automaton for substring indexing and an eertree for online distinct-palindrome enumeration.

- **Core Concepts:** Suffix automaton, occurrence propagation, longest common substring, palindromic tree, suffix links.
- **Stretch:** Combine suffix automaton with DP for minimum palindromic factorization and distinct-substring ranking.
- **Architecture:** SuffixAutomaton stores transitions, suffix links, lengths and occurrence counts for online construction and substring queries; PalindromicTree maintains two roots and suffix links to count distinct palindromes on append.
- **Starter / Tests / Reference:** [`templates/alg/alg_53_suffix_automaton_eertree_palindromic_tree.rs`](../templates/alg/alg_53_suffix_automaton_eertree_palindromic_tree.rs) · [`tests/alg/alg_53_suffix_automaton_eertree_palindromic_tree.rs`](../tests/alg/alg_53_suffix_automaton_eertree_palindromic_tree.rs) · [`solutions/alg/alg_53_suffix_automaton_eertree_palindromic_tree.rs`](../solutions/alg/alg_53_suffix_automaton_eertree_palindromic_tree.rs)

### Exercises

1. Add lexicographically k-th distinct substring extraction.
2. Support online longest common substring between two streams.
3. Count palindromic occurrences and find minimum palindromic factorization.
4. Benchmark memory against suffix arrays for large texts.

### Progressive Hints

<details><summary>Hint 1</summary>

When extending a suffix automaton, clone states as needed to preserve suffix-link endpos classes.

</details>
<details><summary>Hint 2</summary>

Count occurrences by propagating counts from longer states to suffix links in decreasing len order.

</details>
<details><summary>Hint 3</summary>

An eertree has roots of length -1 (odd) and 0 (even); follow suffix links until a matching outer character is found.

</details>

### References

- Blumer, Blumer, Haussler, Ehrenfeucht, Chen & Seiferas, The smallest automaton recognizing the subwords of a text (TCS 1985)
- Rubinchik & Shur, Eertree: An Efficient Data Structure for Processing Palindromes in Strings (2015)
- Crochemore, Hancart & Lecroq, Algorithms on Strings

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-53 && ./catalogue/project_grader/pgrade grade --project ALG-53`

---

<a id="alg-54-rope-piece-table-gap-buffer-text-editors"></a>

## ALG-54 — Rope, Piece Table & Gap Buffer Text Editors

**ID:** `alg_54_rope_piece_table_gap_buffer` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Implement three classic text-editor buffers: a binary rope, a piece table over original/added buffers and a movable-gap buffer.

- **Core Concepts:** Rope concatenation/split, piece tables, gap buffers, text editing operations.
- **Stretch:** Add rope balancing and editor undo/redo stacks.
- **Architecture:** Rope is a recursive binary tree with split/concat/insert/delete; PieceTable tracks slices of original and append-only added text; GapBuffer maintains a movable gap inside a byte vector with UTF-8 aware deletion.
- **Starter / Tests / Reference:** [`templates/alg/alg_54_rope_piece_table_gap_buffer.rs`](../templates/alg/alg_54_rope_piece_table_gap_buffer.rs) · [`tests/alg/alg_54_rope_piece_table_gap_buffer.rs`](../tests/alg/alg_54_rope_piece_table_gap_buffer.rs) · [`solutions/alg/alg_54_rope_piece_table_gap_buffer.rs`](../solutions/alg/alg_54_rope_piece_table_gap_buffer.rs)

### Exercises

1. Re-balance the rope by height or weight and implement rope indexing by char.
2. Add piece-table undo/redo by recording piece-list snapshots or deltas.
3. Make gap buffer operations Unicode-scalar aware and benchmark growth strategies.
4. Implement a shared text editor fuzz harness comparing all three buffers to String.

### Progressive Hints

<details><summary>Hint 1</summary>

A rope split descends using subtree lengths and rebuilds concatenations on the way back up.

</details>
<details><summary>Hint 2</summary>

The piece table inserts new text only at the end of the add buffer and splits pieces at edit boundaries.

</details>
<details><summary>Hint 3</summary>

Gap buffer edits happen at the gap; move_gap slides characters across one at a time.

</details>

### References

- Boehm, Atkinson & Plass, Ropes: an alternative to strings (Software Practice & Experience 1987)
- Knuth, The Art of Computer Programming, Volume 3 (dynamic memory / buffer techniques)
- Crowther & others, piece table implementations in editor design literature

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-54 && ./catalogue/project_grader/pgrade grade --project ALG-54`

---

<a id="alg-55-graph-coloring-register-allocator"></a>

## ALG-55 — Graph-Coloring Register Allocator

**ID:** `alg_55_graph_coloring_register_allocation` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Build interference graphs from live intervals and allocate K registers with Chaitin-Briggs simplify/select graph coloring.

- **Core Concepts:** Interference graphs, live ranges, K-coloring, simplify/select, spill heuristics.
- **Stretch:** Add coalescing and spill-cost heuristics with benchmark live-range sets.
- **Architecture:** InterferenceGraph stores adjacency sets; build_interference_graph adds edges for overlapping live intervals; chaitin_briggs repeatedly removes low-degree nodes, spills max-degree nodes when needed, then selects lowest available colors.
- **Starter / Tests / Reference:** [`templates/alg/alg_55_graph_coloring_register_allocation.rs`](../templates/alg/alg_55_graph_coloring_register_allocation.rs) · [`tests/alg/alg_55_graph_coloring_register_allocation.rs`](../tests/alg/alg_55_graph_coloring_register_allocation.rs) · [`solutions/alg/alg_55_graph_coloring_register_allocation.rs`](../solutions/alg/alg_55_graph_coloring_register_allocation.rs)

### Exercises

1. Add move coalescing and biased coloring for register pairs.
2. Implement iterative spilling with spill code insertion or a second coloring pass.
3. Try different spill heuristics (degree, spill cost per use).
4. Test coloring on random interval graphs and compare register counts.

### Progressive Hints

<details><summary>Hint 1</summary>

Represent live intervals as half-open [start,end) and add interference for strict overlaps.

</details>
<details><summary>Hint 2</summary>

During simplify, remove nodes of degree < K first; if none exist choose a max-degree node as potential spill.

</details>
<details><summary>Hint 3</summary>

During select, assign the smallest color not used by already-colored neighbors.

</details>

### References

- Chaitin et al., Register allocation via coloring (Computer Languages 1981)
- Briggs, Cooper, Torczon & Torczon, Improvements to graph coloring register allocation (TOPLAS 1994)
- George & Appel, Iterated register coalescing (TOPLAS 1996)

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-55 && ./catalogue/project_grader/pgrade grade --project ALG-55`

---

<a id="alg-56-arithmetic-coder-rans-entropy-coding"></a>

## ALG-56 — Arithmetic Coder & rANS Entropy Coding

**ID:** `alg_56_arithmetic_coder_rans_entropy_coding` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Implement static-model arithmetic coding and byte-renormalized order-0 rANS with a shared 12-bit frequency model.

- **Core Concepts:** Arithmetic coding, E1/E2/E3 renormalization, pending bits, rANS state, frequency normalization.
- **Stretch:** Add interleaved rANS for parallel decoding and order-1 adaptive coding.
- **Architecture:** Model::from_data builds 12-bit normalized frequencies and cumulative tables; arithmetic_encode/decode use classic low/high interval renormalization with pending bits; rans_encode iterates symbols in reverse with 32-bit state and 12-bit scale.
- **Starter / Tests / Reference:** [`templates/alg/alg_56_arithmetic_coder_rans_entropy_coding.rs`](../templates/alg/alg_56_arithmetic_coder_rans_entropy_coding.rs) · [`tests/alg/alg_56_arithmetic_coder_rans_entropy_coding.rs`](../tests/alg/alg_56_arithmetic_coder_rans_entropy_coding.rs) · [`solutions/alg/alg_56_arithmetic_coder_rans_entropy_coding.rs`](../solutions/alg/alg_56_arithmetic_coder_rans_entropy_coding.rs)

### Exercises

1. Implement adaptive frequency models for arithmetic and rANS coding.
2. Add order-1 context models and measure compression ratio on text.
3. Compare 16-bit versus 32-bit rANS state and interleaved rANS for SIMD decoding.
4. Integrate a simple LZ77 front-end before entropy coding.

### Progressive Hints

<details><summary>Hint 1</summary>

Arithmetic coding needs the E3 underflow rule (low in upper half and high in lower half) with pending-bit counting.

</details>
<details><summary>Hint 2</summary>

For rANS, encode symbols backwards and renormalize bytes when state exceeds the frequency-dependent bound.

</details>
<details><summary>Hint 3</summary>

The decoder must pop emitted bytes in reverse order after restoring the final state.

</details>

### References

- Witten, Neal & Cleary, Arithmetic coding for data compression (CACM 1987)
- Duda, Asymmetric numeral systems (arXiv:1311.2540)
- Sayood, Introduction to Data Compression (Morgan Kaufmann)

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-56 && ./catalogue/project_grader/pgrade grade --project ALG-56`

---

<a id="alg-57-merkle-dag-content-addressed-storage"></a>

## ALG-57 — Merkle DAG & Content-Addressed Storage

**ID:** `alg_57_merkle_dag_content_addressed_storage` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Implement SHA-256, content-addressed blocks, chunk deduplication, Merkle DAG construction and recursive verification.

- **Core Concepts:** SHA-256, content addressing, Merkle DAG, chunking, deduplication, tamper detection.
- **Stretch:** Add inclusion proofs, streaming chunking, and garbage collection.
- **Architecture:** sha256 implements FIPS 180-4 compression; MerkleStore stores DagNode(data, children) keyed by SHA-256 digests, build_dag chunks and builds binary parent nodes, verify_and_read recomputes every digest.
- **Starter / Tests / Reference:** [`templates/alg/alg_57_merkle_dag_content_addressed_storage.rs`](../templates/alg/alg_57_merkle_dag_content_addressed_storage.rs) · [`tests/alg/alg_57_merkle_dag_content_addressed_storage.rs`](../tests/alg/alg_57_merkle_dag_content_addressed_storage.rs) · [`solutions/alg/alg_57_merkle_dag_content_addressed_storage.rs`](../solutions/alg/alg_57_merkle_dag_content_addressed_storage.rs)

### Exercises

1. Add binary Merkle inclusion proofs for individual chunks.
2. Implement a streaming chunker and measure deduplication ratios on real datasets.
3. Add garbage collection via reachability from roots.
4. Support BLAKE3-style keyed or domain-separated hashing variants.

### Progressive Hints

<details><summary>Hint 1</summary>

Implement SHA-256 over 512-bit blocks with big-endian length padding and the standard K constants.

</details>
<details><summary>Hint 2</summary>

Hash leaves by raw data and internal nodes by domain-separated data plus ordered child digests.

</details>
<details><summary>Hint 3</summary>

Verification must recompute the hash at every node and reject on the first mismatch.

</details>

### References

- Merkle, A digital signature based on a conventional encryption function (CRYPTO 1987)
- NIST FIPS 180-4, Secure Hash Standard (SHS)
- Benet, IPFS - Content Addressed, Versioned, P2P File System (arXiv:1407.3561)

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-57 && ./catalogue/project_grader/pgrade grade --project ALG-57`

---

<a id="alg-58-raft-leader-election-log-replication"></a>

## ALG-58 — Raft Leader Election & Log Replication

**ID:** `alg_58_raft_leader_election_log_replication` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Simulate Raft terms, randomized election timeouts, RequestVote, AppendEntries log matching and majority commit in one deterministic process.

- **Core Concepts:** Terms, leader election, log matching property, commit index, failover, deterministic simulation.
- **Stretch:** Add log persistence, snapshots, and adversarial partition schedules.
- **Architecture:** RaftCluster holds RaftNode state (term, voted_for, log, commit_index, role, timers, next/match indices); tick advances elections/heartbeats; replicate aligns logs and advances commit by majority; crash/recover model partitions.
- **Starter / Tests / Reference:** [`templates/alg/alg_58_raft_leader_election_log_replication.rs`](../templates/alg/alg_58_raft_leader_election_log_replication.rs) · [`tests/alg/alg_58_raft_leader_election_log_replication.rs`](../tests/alg/alg_58_raft_leader_election_log_replication.rs) · [`solutions/alg/alg_58_raft_leader_election_log_replication.rs`](../solutions/alg/alg_58_raft_leader_election_log_replication.rs)

### Exercises

1. Add persistent term/vote/log state and snapshot installation.
2. Simulate network delays and reordering with an event queue.
3. Add client request forwarding and linearizable read-index checks.
4. Fuzz partition/heal schedules under a deterministic simulator.

### Progressive Hints

<details><summary>Hint 1</summary>

Use randomized timeouts to break split votes and reset timers on valid AppendEntries.

</details>
<details><summary>Hint 2</summary>

A leader only commits an index once a majority replicates an entry from its current term chain.

</details>
<details><summary>Hint 3</summary>

New leaders initialize next_index and back off until peer logs match on term and index.

</details>

### References

- Ongaro & Ousterhout, In Search of an Understandable Consensus Algorithm (USENIX ATC 2014)
- Ongaro, Consensus: Bridging Theory and Practice (PhD thesis, Stanford 2014)
- Howard et al., Raft Refloated: Do We Have Consensus? (ACM SIGOPS OSR 2015)

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-58 && ./catalogue/project_grader/pgrade grade --project ALG-58`

---

<a id="alg-59-black-scholes-merton-pricing-greeks"></a>

## ALG-59 — Black-Scholes-Merton Pricing & Greeks

**ID:** `alg_59_black_scholes_merton_greeks` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Price European calls and puts with continuous dividend yield and compute analytic Delta, Gamma, Vega, Theta and Rho.

- **Core Concepts:** Normal CDF/PDF, continuous dividend yield, put-call parity, option Greeks, edge cases.
- **Stretch:** Add American approximations and calibration to market option surfaces.
- **Architecture:** BsmInput captures S,K,r,q,sigma,T; norm_cdf uses the A&S erf approximation; bsm_price and bsm_greeks implement closed-form formulas; put_call_parity_gap verifies parity.
- **Starter / Tests / Reference:** [`templates/alg/alg_59_black_scholes_merton_greeks.rs`](../templates/alg/alg_59_black_scholes_merton_greeks.rs) · [`tests/alg/alg_59_black_scholes_merton_greeks.rs`](../tests/alg/alg_59_black_scholes_merton_greeks.rs) · [`solutions/alg/alg_59_black_scholes_merton_greeks.rs`](../solutions/alg/alg_59_black_scholes_merton_greeks.rs)

### Exercises

1. Add numerical Greeks via central differences and compare to analytic values.
2. Implement implied-volatility solvers and Bachelier normal model comparisons.
3. Add Monte Carlo pricing with antithetic variates and confidence intervals.
4. Test behavior in deep ITM/OTM wings and near expiry.

### Progressive Hints

<details><summary>Hint 1</summary>

Compute d1 and d2 with continuous dividend yield; check expiry and zero-volatility limits separately.

</details>
<details><summary>Hint 2</summary>

Call delta is e^{-qT} N(d1); put delta is e^{-qT}(N(d1)-1); vega and gamma share the discounted PDF.

</details>
<details><summary>Hint 3</summary>

Use put-call parity as an invariant test across all parameters.

</details>

### References

- Black & Scholes, The Pricing of Options and Corporate Liabilities (Journal of Political Economy 1973)
- Merton, Theory of Rational Option Pricing (Bell Journal of Economics and Management Science 1973)
- Hull, Options, Futures, and Other Derivatives (Pearson)

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-59 && ./catalogue/project_grader/pgrade grade --project ALG-59`

---

<a id="alg-60-binomial-trinomial-american-option-pricing"></a>

## ALG-60 — Binomial & Trinomial American Option Pricing

**ID:** `alg_60_binomial_trinomial_american_options` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Price American options with CRR binomial and Boyle trinomial trees and recover implied volatility with a deterministic bisection solver.

- **Core Concepts:** CRR tree, trinomial lattice, early exercise, risk-neutral probabilities, implied volatility.
- **Stretch:** Implement Longstaff-Schwartz American pricing and validate against trees.
- **Architecture:** crr builds a recombining up/down tree with risk-neutral p and backward induction; trinomial_american uses u=exp(sigma*sqrt(2dt)) and log-drift-corrected probabilities; implied_volatility bisects on BSM price.
- **Starter / Tests / Reference:** [`templates/alg/alg_60_binomial_trinomial_american_options.rs`](../templates/alg/alg_60_binomial_trinomial_american_options.rs) · [`tests/alg/alg_60_binomial_trinomial_american_options.rs`](../tests/alg/alg_60_binomial_trinomial_american_options.rs) · [`solutions/alg/alg_60_binomial_trinomial_american_options.rs`](../solutions/alg/alg_60_binomial_trinomial_american_options.rs)

### Exercises

1. Implement the Longstaff-Schwartz least-squares Monte Carlo method.
2. Add discrete dividend handling and compare tree vs PDE prices.
3. Calibrate a tree to market prices and compute finite-difference Greeks.
4. Vectorize or parallelize tree levels for performance.

### Progressive Hints

<details><summary>Hint 1</summary>

Backward induction takes max(continuation, intrinsic) at every node for American exercise.

</details>
<details><summary>Hint 2</summary>

Trinomial probabilities must match both log drift and variance: pu-pd = mu*dt/h.

</details>
<details><summary>Hint 3</summary>

Bracket implied volatility with price monotonicity and bisect to tolerance.

</details>

### References

- Cox, Ross & Rubinstein, Option pricing: A simplified approach (Journal of Financial Economics 1979)
- Boyle, A lattice framework for option pricing with two state variables (JFQA 1988)
- Brigo & Mercurio, Interest Rate Models - Theory and Practice (Springer)

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-60 && ./catalogue/project_grader/pgrade grade --project ALG-60`

---

<a id="alg-61-yield-curve-bootstrapping-nelson-siegel-svensson"></a>

## ALG-61 — Yield Curve Bootstrapping & Nelson-Siegel-Svensson

**ID:** `alg_61_yield_curve_bootstrapping_nelson_siegel` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Bootstrap a discount curve from deposits and par swaps, compute forward rates, and fit Nelson-Siegel-Svensson parameters to yields.

- **Core Concepts:** Bootstrapping, log-linear discount interpolation, par swap repricing, NSS curve fitting.
- **Stretch:** Implement multi-curve OIS/discount bootstrap and monotone convex interpolation.
- **Architecture:** discount_factor interpolates log discount factors; bootstrap_curve pins intermediate coupon dates and solves swap pillars from par rates; Nss evaluates the four-factor curve and fit_nss minimizes squared error by coordinate descent.
- **Starter / Tests / Reference:** [`templates/alg/alg_61_yield_curve_bootstrapping_nelson_siegel.rs`](../templates/alg/alg_61_yield_curve_bootstrapping_nelson_siegel.rs) · [`tests/alg/alg_61_yield_curve_bootstrapping_nelson_siegel.rs`](../tests/alg/alg_61_yield_curve_bootstrapping_nelson_siegel.rs) · [`solutions/alg/alg_61_yield_curve_bootstrapping_nelson_siegel.rs`](../solutions/alg/alg_61_yield_curve_bootstrapping_nelson_siegel.rs)

### Exercises

1. Add cubic spline or monotone convex interpolation and compare forward-rate stability.
2. Implement Jacobian-based Gauss-Newton NSS fitting with analytic derivatives.
3. Bootstrap FRAs, OIS and basis swaps in a multi-curve framework.
4. Stress-test curves under parallel and steepener shocks.

### Progressive Hints

<details><summary>Hint 1</summary>

For each swap pillar, pin earlier coupon dates to the current curve before solving for the new discount factor.

</details>
<details><summary>Hint 2</summary>

Log-linear discount interpolation keeps positive discounts and reasonable forward rates.

</details>
<details><summary>Hint 3</summary>

NSS has linear beta parameters and nonlinear lambdas; coordinate descent over both is simple and deterministic.

</details>

### References

- Nelson & Siegel, Parsimonious Modeling of Yield Curves (Journal of Business 1987)
- Svensson, Estimating and Interpreting Forward Interest Rates (IMF Working Paper 1994)
- Filipović, Term-Structure Models: A Graduate Course (Springer)

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-61 && ./catalogue/project_grader/pgrade grade --project ALG-61`

---

<a id="alg-62-markowitz-mean-variance-optimization-risk-parity"></a>

## ALG-62 — Markowitz Mean-Variance Optimization & Risk Parity

**ID:** `alg_62_markowitz_mean_variance_risk_parity` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Solve minimum-variance and maximum-Sharpe portfolios with analytic and long-only projected-gradient methods, plus equal-risk-contribution parity.

- **Core Concepts:** Covariance estimation, simplex projection, minimum variance, tangency portfolio, risk parity.
- **Stretch:** Add shrinkage covariance estimation and efficient frontier plotting across constraints.
- **Architecture:** sample_covariance, global_min_variance and max_sharpe_weights use linear solves for unconstrained portfolios and projected gradient with simplex projection for long-only; risk_parity_weights iterates w_i proportional to 1/(Sigma w)_i.
- **Starter / Tests / Reference:** [`templates/alg/alg_62_markowitz_mean_variance_risk_parity.rs`](../templates/alg/alg_62_markowitz_mean_variance_risk_parity.rs) · [`tests/alg/alg_62_markowitz_mean_variance_risk_parity.rs`](../tests/alg/alg_62_markowitz_mean_variance_risk_parity.rs) · [`solutions/alg/alg_62_markowitz_mean_variance_risk_parity.rs`](../solutions/alg/alg_62_markowitz_mean_variance_risk_parity.rs)

### Exercises

1. Add transaction-cost-aware rebalancing and turnover constraints.
2. Implement lasso/shrinkage covariance estimators (Ledoit-Wolf).
3. Add quadratic-programming equality/inequality constraints and test efficient frontiers.
4. Compare out-of-sample Sharpe ratios on rolling market data.

### Progressive Hints

<details><summary>Hint 1</summary>

Project weights onto the probability simplex after each gradient step for long-only constraints.

</details>
<details><summary>Hint 2</summary>

The tangency portfolio solves Sigma y = mu - rf*1 and normalizes y by its sum.

</details>
<details><summary>Hint 3</summary>

Risk parity updates w_i = 1/(Sigma w)_i then renormalizes to sum one.

</details>

### References

- Markowitz, Portfolio Selection (Journal of Finance 1952)
- Maillard, Roncalli & Teïletche, The properties of equally weighted risk contribution portfolios (Journal of Portfolio Management 2010)
- Boyd & Vandenberghe, Convex Optimization (Cambridge University Press)

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-62 && ./catalogue/project_grader/pgrade grade --project ALG-62`

---

<a id="alg-63-value-at-risk-expected-shortfall-garch-volatility"></a>

## ALG-63 — Value-at-Risk, Expected Shortfall & GARCH Volatility

**ID:** `alg_63_value_at_risk_expected_shortfall_garch` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Compute historical and parametric VaR/ES, EWMA volatility and fit/forecast a GARCH(1,1) model with deterministic grid likelihood search.

- **Core Concepts:** VaR, Expected Shortfall, coherence, EWMA, GARCH(1,1), maximum likelihood, volatility clustering.
- **Stretch:** Add EGARCH and VaR backtesting with regulatory traffic-light tests.
- **Architecture:** historical_var_es sorts losses and averages the worst tail; parametric_var_es uses normal quantiles and tail expectation; ewma_variance recurses; garch_fit grid-searches alpha/beta with variance targeting and log-likelihood scoring.
- **Starter / Tests / Reference:** [`templates/alg/alg_63_value_at_risk_expected_shortfall_garch.rs`](../templates/alg/alg_63_value_at_risk_expected_shortfall_garch.rs) · [`tests/alg/alg_63_value_at_risk_expected_shortfall_garch.rs`](../tests/alg/alg_63_value_at_risk_expected_shortfall_garch.rs) · [`solutions/alg/alg_63_value_at_risk_expected_shortfall_garch.rs`](../solutions/alg/alg_63_value_at_risk_expected_shortfall_garch.rs)

### Exercises

1. Add Student-t and Cornish-Fisher parametric VaR/ES.
2. Implement GARCH with Gaussian quasi-MLE gradients or Nelder-Mead refinement.
3. Backtest VaR with Kupiec and Christoffersen tests.
4. Extend to GJR-GARCH and EGARCH asymmetry.

### Progressive Hints

<details><summary>Hint 1</summary>

Sort losses descending so ES is the mean of the worst ceil(alpha*n) outcomes and is at least VaR.

</details>
<details><summary>Hint 2</summary>

Parametric normal ES is sigma*phi(z)/alpha - mu.

</details>
<details><summary>Hint 3</summary>

In GARCH MLE, variance-target omega = sample_var*(1-alpha-beta) and reject unstable alpha+beta near one.

</details>

### References

- Jorion, Value at Risk: The New Benchmark for Managing Financial Risk (McGraw-Hill)
- Rockafellar & Uryasev, Optimization of Conditional Value-at-Risk (Journal of Risk 2000)
- Bollerslev, Generalized autoregressive conditional heteroskedasticity (Journal of Econometrics 1986)

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-63 && ./catalogue/project_grader/pgrade grade --project ALG-63`

---

<a id="alg-64-almgren-chriss-optimal-execution"></a>

## ALG-64 — Almgren-Chriss Optimal Execution

**ID:** `alg_64_almgren_chriss_optimal_execution` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Optimize trade schedules under temporary/permanent market impact with a risk-aversion tradeoff between expected cost and execution variance.

- **Core Concepts:** Market impact, inventory trajectory, hyperbolic-sine solution, TWAP limit, efficient frontier.
- **Stretch:** Add nonlinear impact and multi-asset execution trajectories.
- **Architecture:** kappa computes sqrt(lambda sigma^2/eta); optimal_holdings builds the closed-form sinh trajectory; optimal_trades differ holdings; expected_cost_variance computes temporary/permanent cost and risk; efficient_frontier sweeps lambdas.
- **Starter / Tests / Reference:** [`templates/alg/alg_64_almgren_chriss_optimal_execution.rs`](../templates/alg/alg_64_almgren_chriss_optimal_execution.rs) · [`tests/alg/alg_64_almgren_chriss_optimal_execution.rs`](../tests/alg/alg_64_almgren_chriss_optimal_execution.rs) · [`solutions/alg/alg_64_almgren_chriss_optimal_execution.rs`](../solutions/alg/alg_64_almgren_chriss_optimal_execution.rs)

### Exercises

1. Add temporary impact nonlinearity and a simple dynamic-programming solver.
2. Implement multi-asset cross-impact optimization.
3. Calibrate impact parameters from synthetic order-book fills.
4. Compare against VWAP/POV schedules and compute implementation shortfall.

### Progressive Hints

<details><summary>Hint 1</summary>

For lambda=0, kappa vanishes and the optimal trajectory tends to linear TWAP.

</details>
<details><summary>Hint 2</summary>

Implement the sinh solution using the limit expansion when kappa is tiny to avoid 0/0 numerical issues.

</details>
<details><summary>Hint 3</summary>

Execution variance depends on remaining holdings after each period, excluding the final zero holding.

</details>

### References

- Almgren & Chriss, Optimal execution of portfolio transactions (Journal of Risk 2000/2001)
- Almgren, Optimal execution with nonlinear impact functions and trading-enhanced risk (Applied Mathematical Finance 2003)
- Cartea, Jaimungal & Penalva, Algorithmic and High-Frequency Trading (Cambridge University Press)

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-64 && ./catalogue/project_grader/pgrade grade --project ALG-64`

---

<a id="alg-65-barnes-hut-n-body-velocity-verlet"></a>

## ALG-65 — Barnes-Hut N-Body & Velocity Verlet

**ID:** `alg_65_barnes_hut_n_body_verlet` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Simulate gravitational N-body systems with velocity Verlet integration and Barnes-Hut octree force approximation.

- **Core Concepts:** Velocity Verlet, octree quadrupole approximation, center of mass, energy/momentum diagnostics.
- **Stretch:** Build a Morton-ordered octree and parallelize with rayon.
- **Architecture:** Vec3/Body define particle state; Octree recursively inserts bodies and computes center-of-mass; direct_accelerations and barnes_hut_accelerations evaluate forces within opening angle theta; velocity_verlet_step performs kick-drift-kick integration.
- **Starter / Tests / Reference:** [`templates/alg/alg_65_barnes_hut_n_body_verlet.rs`](../templates/alg/alg_65_barnes_hut_n_body_verlet.rs) · [`tests/alg/alg_65_barnes_hut_n_body_verlet.rs`](../tests/alg/alg_65_barnes_hut_n_body_verlet.rs) · [`solutions/alg/alg_65_barnes_hut_n_body_verlet.rs`](../solutions/alg/alg_65_barnes_hut_n_body_verlet.rs)

### Exercises

1. Implement a flat Morton-code octree for cache-friendly traversal.
2. Add softening schedules and periodic boundary support.
3. Validate energy drift over long symplectic integrations and compare theta accuracy.
4. Parallelize force computation with rayon and benchmark scaling.

### Progressive Hints

<details><summary>Hint 1</summary>

Octree insertion merges coincident regions carefully and accumulates mass and center of mass.

</details>
<details><summary>Hint 2</summary>

Use the opening criterion size/theta larger than distance to accept a node as a single mass.

</details>
<details><summary>Hint 3</summary>

Velocity Verlet updates velocities by half-step forces before and after the position drift.

</details>

### References

- Barnes & Hut, A hierarchical O(N log N) force-calculation algorithm (Nature 1986)
- Verlet, Computer experiments on classical fluids (Physical Review 1967)
- Hairer, Lubich & Wanner, Geometric Numerical Integration (Springer)

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-65 && ./catalogue/project_grader/pgrade grade --project ALG-65`

---

<a id="alg-66-lennard-jones-molecular-dynamics-thermostats"></a>

## ALG-66 — Lennard-Jones Molecular Dynamics & Thermostats

**ID:** `alg_66_lennard_jones_molecular_dynamics` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Simulate Lennard-Jones particles with Velocity Verlet, periodic minimum-image boundaries and Berendsen/rescale thermostats.

- **Core Concepts:** Lennard-Jones potential/force, minimum image convention, Velocity Verlet, Berendsen thermostat, temperature.
- **Stretch:** Add neighbor lists and Langevin dynamics with statistical validation.
- **Architecture:** lj_potential and lj_force evaluate the pair potential and radial force; forces_with_box uses minimum-image displacements; velocity_verlet_step integrates with optional wrapping; berendsen_thermostat and rescale_to_temperature control kinetic temperature.
- **Starter / Tests / Reference:** [`templates/alg/alg_66_lennard_jones_molecular_dynamics.rs`](../templates/alg/alg_66_lennard_jones_molecular_dynamics.rs) · [`tests/alg/alg_66_lennard_jones_molecular_dynamics.rs`](../tests/alg/alg_66_lennard_jones_molecular_dynamics.rs) · [`solutions/alg/alg_66_lennard_jones_molecular_dynamics.rs`](../solutions/alg/alg_66_lennard_jones_molecular_dynamics.rs)

### Exercises

1. Add cell lists or neighbor lists for O(N) force evaluation.
2. Implement Nosé-Hoover chains or stochastic Langevin thermostats.
3. Add cutoff/shift and long-range corrections to potential energy.
4. Measure radial distribution functions and diffusion coefficients.

### Progressive Hints

<details><summary>Hint 1</summary>

Force on particle i points along the negative of (r_j - r_i), so accumulate opposite forces on j.

</details>
<details><summary>Hint 2</summary>

Use minimum image dx - L*round(dx/L) for periodic boxes before computing separation.

</details>
<details><summary>Hint 3</summary>

Scale all velocities by sqrt(target_T/T_current) for exact velocity rescaling.

</details>

### References

- Lennard-Jones, Cohesion (Proceedings of the Physical Society 1931)
- Berendsen et al., Molecular dynamics with coupling to an external bath (Journal of Chemical Physics 1984)
- Frenkel & Smit, Understanding Molecular Simulation (Academic Press)

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-66 && ./catalogue/project_grader/pgrade grade --project ALG-66`

---

<a id="alg-67-ising-model-metropolis-wolff-cluster-monte-carlo"></a>

## ALG-67 — Ising Model Metropolis & Wolff Cluster Monte Carlo

**ID:** `alg_67_ising_model_metropolis_wolff` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Simulate the 2D Ising model with Metropolis single-spin updates and Wolff cluster flips, measuring energy and magnetization.

- **Core Concepts:** Ising Hamiltonian, detailed balance, Metropolis acceptance, Wolff cluster, phase transition.
- **Stretch:** Implement Swendsen-Wang and parallel tempering near Tc.
- **Architecture:** Ising stores spins on an n x n torus with energy counting right/down bonds; metropolis_sweep flips spins according to deltaE and Boltzmann acceptance; wolff_step grows a same-spin cluster with probability 1-exp(-2 beta J) and flips it.
- **Starter / Tests / Reference:** [`templates/alg/alg_67_ising_model_metropolis_wolff.rs`](../templates/alg/alg_67_ising_model_metropolis_wolff.rs) · [`tests/alg/alg_67_ising_model_metropolis_wolff.rs`](../tests/alg/alg_67_ising_model_metropolis_wolff.rs) · [`solutions/alg/alg_67_ising_model_metropolis_wolff.rs`](../solutions/alg/alg_67_ising_model_metropolis_wolff.rs)

### Exercises

1. Implement Swendsen-Wang clusters and compare autocorrelation times.
2. Add heat capacity and susceptibility measurements from fluctuations.
3. Simulate three dimensions and estimate critical exponents.
4. Add parallel tempering/replica exchange for near-critical temperatures.

### Progressive Hints

<details><summary>Hint 1</summary>

Flipping spin s changes energy by 2 J s sum(neighbors) under H = -J sum s_i s_j.

</details>
<details><summary>Hint 2</summary>

Wolff cluster growth accepts same-spin neighbors with p = 1 - exp(-2 beta J).

</details>
<details><summary>Hint 3</summary>

Use periodic neighbor indexing with modular arithmetic for the torus.

</details>

### References

- Metropolis, Rosenbluth, Rosenbluth, Teller & Teller, Equation of state calculations by fast computing machines (Journal of Chemical Physics 1953)
- Wolff, Collective Monte Carlo updating for spin systems (Physical Review Letters 1989)
- Newman & Barkema, Monte Carlo Methods in Statistical Physics (Oxford University Press)

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-67 && ./catalogue/project_grader/pgrade grade --project ALG-67`

---

<a id="alg-68-lattice-boltzmann-d2q9-fluid-solver"></a>

## ALG-68 — Lattice Boltzmann D2Q9 Fluid Solver

**ID:** `alg_68_lattice_boltzmann_d2q9_fluid_solver` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Solve 2D incompressible flow with the D2Q9 lattice Boltzmann method using BGK collision and periodic streaming.

- **Core Concepts:** D2Q9 lattice, BGK collision, equilibrium distributions, streaming, viscous decay, mass/momentum conservation.
- **Stretch:** Add bounce-back boundaries and lid-driven cavity with convergence validation.
- **Architecture:** Lbm stores f[i][dir] with D2Q9 weights/directions; equilibrium computes the quadratic Maxwellian; macroscopic recovers density and velocity; step collides toward equilibrium with relaxation omega and streams periodically.
- **Starter / Tests / Reference:** [`templates/alg/alg_68_lattice_boltzmann_d2q9_fluid_solver.rs`](../templates/alg/alg_68_lattice_boltzmann_d2q9_fluid_solver.rs) · [`tests/alg/alg_68_lattice_boltzmann_d2q9_fluid_solver.rs`](../tests/alg/alg_68_lattice_boltzmann_d2q9_fluid_solver.rs) · [`solutions/alg/alg_68_lattice_boltzmann_d2q9_fluid_solver.rs`](../solutions/alg/alg_68_lattice_boltzmann_d2q9_fluid_solver.rs)

### Exercises

1. Add bounce-back walls and a lid-driven cavity boundary condition.
2. Implement a body-force term for Poiseuille/channel flow.
3. Add Smagorinsky subgrid turbulence model or multi-relaxation-time collision.
4. Compare decay rates of Fourier modes against analytic Navier-Stokes solutions.

### Progressive Hints

<details><summary>Hint 1</summary>

Precompute equilibrium distributions and stream by pulling from upstream neighbors.

</details>
<details><summary>Hint 2</summary>

BGK relaxation omega controls viscosity: nu = (1/omega - 1/2)/3.

</details>
<details><summary>Hint 3</summary>

Periodic streaming preserves total mass and momentum up to floating-point drift.

</details>

### References

- McNamara & Zanetti, Use of the Boltzmann equation to simulate lattice-gas automata (Physical Review Letters 1988)
- Succi, The Lattice Boltzmann Equation for Fluid Dynamics and Beyond (Oxford University Press)
- Krüger et al., The Lattice Boltzmann Method: Principles and Practice (Springer)

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-68 && ./catalogue/project_grader/pgrade grade --project ALG-68`

---

<a id="alg-69-split-step-fourier-schrdinger-spectral-solvers"></a>

## ALG-69 — Split-Step Fourier Schrödinger & Spectral Solvers

**ID:** `alg_69_split_step_fourier_schrodinger` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Propagate 1D quantum wavepackets with FFT split-step Fourier methods and a radix-2 FFT implementation.

- **Core Concepts:** FFT, spectral differentiation, split-step operator splitting, norm conservation, wavepacket spreading.
- **Stretch:** Add 2D propagation, imaginary-time ground states, and Crank-Nicolson comparisons.
- **Architecture:** Complex and fft implement radix-2 Cooley-Tukey transforms; step applies half potential phases, FFT, kinetic phase exp(-i k^2 dt/2), inverse FFT, half potential; propagate loops steps; diagnostic helpers compute norm/position/variance.
- **Starter / Tests / Reference:** [`templates/alg/alg_69_split_step_fourier_schrodinger.rs`](../templates/alg/alg_69_split_step_fourier_schrodinger.rs) · [`tests/alg/alg_69_split_step_fourier_schrodinger.rs`](../tests/alg/alg_69_split_step_fourier_schrodinger.rs) · [`solutions/alg/alg_69_split_step_fourier_schrodinger.rs`](../solutions/alg/alg_69_split_step_fourier_schrodinger.rs)

### Exercises

1. Implement 2D split-step propagation and absorbing boundary layers.
2. Add imaginary-time propagation for ground-state eigenstates.
3. Compare split-step against Crank-Nicolson for accuracy and cost.
4. Compute momentum/position uncertainties and test Heisenberg limits.

### Progressive Hints

<details><summary>Hint 1</summary>

Split the kinetic and potential operators symmetrically for second-order accuracy.

</details>
<details><summary>Hint 2</summary>

Use the FFT frequency ordering (0..N/2, -N/2..-1) when building k values.

</details>
<details><summary>Hint 3</summary>

Normalize discrete wavefunctions by sqrt(dx) to keep probability integrals consistent.

</details>

### References

- Cooley & Tukey, An algorithm for the machine calculation of complex Fourier series (Mathematics of Computation 1965)
- Strang, On the construction and comparison of difference schemes (SIAM J. Numer. Anal. 1968)
- Press et al., Numerical Recipes: The Art of Scientific Computing (Cambridge University Press)

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-69 && ./catalogue/project_grader/pgrade grade --project ALG-69`

---

<a id="alg-70-quantum-statevector-circuit-simulator"></a>

## ALG-70 — Quantum Statevector Circuit Simulator

**ID:** `alg_70_quantum_statevector_circuit_simulator` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Simulate pure quantum circuits with a statevector: single-qubit gates, rotations, CNOT/CZ/swap, probabilities and seeded measurement collapse.

- **Core Concepts:** Qubits, statevector amplitudes, unitary gates, controlled gates, Born rule measurement, collapse.
- **Stretch:** Add density-matrix simulation and QFT/Grover circuits.
- **Architecture:** C defines complex arithmetic; QuantumCircuit stores 2^n amplitudes; apply_1q updates paired amplitudes; cnot/cz/swap operate on masked basis states; measure computes qubit marginals, samples and renormalizes.
- **Starter / Tests / Reference:** [`templates/alg/alg_70_quantum_statevector_circuit_simulator.rs`](../templates/alg/alg_70_quantum_statevector_circuit_simulator.rs) · [`tests/alg/alg_70_quantum_statevector_circuit_simulator.rs`](../tests/alg/alg_70_quantum_statevector_circuit_simulator.rs) · [`solutions/alg/alg_70_quantum_statevector_circuit_simulator.rs`](../solutions/alg/alg_70_quantum_statevector_circuit_simulator.rs)

### Exercises

1. Add parameterized gates, QFT and Grover search circuits.
2. Implement density matrices and noisy channels.
3. Add statevector stabilizer or tensor-network simulation comparisons.
4. Optimize gate fusion and benchmark against larger qubit counts.

### Progressive Hints

<details><summary>Hint 1</summary>

Index qubit q with bit mask 1<<q and iterate pairs i0/i1 where bit q is zero.

</details>
<details><summary>Hint 2</summary>

Gate application is a 2x2 matrix multiply on each (i0,i1) amplitude pair.

</details>
<details><summary>Hint 3</summary>

Measurement zeroes inconsistent amplitudes and renormalizes by the square root of the outcome probability.

</details>

### References

- Feynman, Simulating physics with computers (International Journal of Theoretical Physics 1982)
- Nielsen & Chuang, Quantum Computation and Quantum Information (Cambridge University Press)
- Preskill, Quantum Computing in the NISQ era and beyond (Quantum 2018)

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-70 && ./catalogue/project_grader/pgrade grade --project ALG-70`

---

<a id="alg-71-conjugate-gradient-gmres-krylov-solvers"></a>

## ALG-71 — Conjugate Gradient & GMRES Krylov Solvers

**ID:** `alg_71_conjugate_gradient_krylov_solvers` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Solve sparse SPD systems with Jacobi-preconditioned CG and general systems with restarted GMRES using Arnoldi and Givens rotations.

- **Core Concepts:** Sparse matrix-vector products, preconditioned CG, Krylov subspace, Arnoldi, GMRES, Givens rotations.
- **Stretch:** Add ILU preconditioning and matrix-free operator abstractions.
- **Architecture:** SparseMatrix stores adjacency rows with mul/diagonal; conjugate_gradient implements PCG; gmres restarts Arnoldi with modified Gram-Schmidt, applies Givens rotations to the Hessenberg least-squares problem and updates x.
- **Starter / Tests / Reference:** [`templates/alg/alg_71_conjugate_gradient_krylov_solvers.rs`](../templates/alg/alg_71_conjugate_gradient_krylov_solvers.rs) · [`tests/alg/alg_71_conjugate_gradient_krylov_solvers.rs`](../tests/alg/alg_71_conjugate_gradient_krylov_solvers.rs) · [`solutions/alg/alg_71_conjugate_gradient_krylov_solvers.rs`](../solutions/alg/alg_71_conjugate_gradient_krylov_solvers.rs)

### Exercises

1. Add incomplete Cholesky or ILU preconditioners.
2. Implement BiCGSTAB and compare against GMRES on nonsymmetric systems.
3. Use matrix-free operator traits and block Krylov methods.
4. Test convergence on 2D/3D Poisson and convection-diffusion discretizations.

### Progressive Hints

<details><summary>Hint 1</summary>

In PCG, apply Jacobi preconditioning to residuals and maintain conjugate directions with beta.

</details>
<details><summary>Hint 2</summary>

GMRES applies previous Givens rotations to each new Hessenberg column before computing the next rotation.

</details>
<details><summary>Hint 3</summary>

Back-substitute the upper-triangular Hessenberg to get y and update x with the Krylov basis.

</details>

### References

- Hestenes & Stiefel, Methods of conjugate gradients for solving linear systems (J. Res. NBS 1952)
- Saad & Schultz, GMRES: A generalized minimal residual algorithm for solving nonsymmetric linear systems (SIAM J. Sci. Stat. Comput. 1986)
- Saad, Iterative Methods for Sparse Linear Systems (SIAM)

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-71 && ./catalogue/project_grader/pgrade grade --project ALG-71`

---

<a id="alg-72-qr-algorithm-jacobi-eigensolver"></a>

## ALG-72 — QR Algorithm & Jacobi Eigensolver

**ID:** `alg_72_eigenvalue_qr_jacobi_eigensolver` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Compute symmetric eigenpairs with cyclic Jacobi rotations and shifted QR iterations, plus power and inverse iteration.

- **Core Concepts:** Jacobi rotations, orthogonal similarity, shifted QR, Hessenberg/QR iteration, power iteration, inverse iteration.
- **Stretch:** Implement Hessenberg + implicit QR and one-sided Jacobi SVD.
- **Architecture:** jacobi_eigen_symmetric rotates off-diagonal entries to zero and updates eigenvectors; qr_decompose uses modified Gram-Schmidt and qr_eigenvalues applies shifted QR; power_iteration and inverse_iteration solve shifted systems.
- **Starter / Tests / Reference:** [`templates/alg/alg_72_eigenvalue_qr_jacobi_eigensolver.rs`](../templates/alg/alg_72_eigenvalue_qr_jacobi_eigensolver.rs) · [`tests/alg/alg_72_eigenvalue_qr_jacobi_eigensolver.rs`](../tests/alg/alg_72_eigenvalue_qr_jacobi_eigensolver.rs) · [`solutions/alg/alg_72_eigenvalue_qr_jacobi_eigensolver.rs`](../solutions/alg/alg_72_eigenvalue_qr_jacobi_eigensolver.rs)

### Exercises

1. Implement full Hessenberg reduction and implicit double-shift QR for general real matrices.
2. Add SVD via one-sided Jacobi and compare with bidiagonal QR.
3. Use Householder reflections for a more stable QR factorization.
4. Test convergence and orthogonality on ill-conditioned matrices.

### Progressive Hints

<details><summary>Hint 1</summary>

In Jacobi, choose theta = 0.5 atan2(2 apq, aqq - app) and apply the rotation to rows/columns and eigenvectors.

</details>
<details><summary>Hint 2</summary>

For symmetric matrices, Wilkinson-like shifts (bottom-right entry) accelerate QR convergence.

</details>
<details><summary>Hint 3</summary>

Inverse iteration requires solving (A - sigma I) w = v repeatedly and normalizing.

</details>

### References

- Golub & Van Loan, Matrix Computations (Johns Hopkins University Press)
- Jacobi, Über ein leichtes Verfahren, die in der Theorie der Säkularstörungen vorkommenden Gleichungen numerisch aufzulösen (1846)
- Francis, The QR transformation: a unitary analogue to the LR transformation (Computer Journal 1961)

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-72 && ./catalogue/project_grader/pgrade grade --project ALG-72`

---

<a id="alg-73-number-theoretic-transform-polynomial-arithmetic"></a>

## ALG-73 — Number-Theoretic Transform & Polynomial Arithmetic

**ID:** `alg_73_number_theoretic_transform_polynomials` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Implement NTT modulo 998244353 for fast polynomial multiplication, evaluation, division/remainder and series inversion.

- **Core Concepts:** Number-theoretic transform, primitive roots, convolution, polynomial division, Newton series inverse.
- **Stretch:** Add product-tree multipoint evaluation and FPS exp/log.
- **Architecture:** ntt performs iterative Cooley-Tukey butterflies with primitive root 3 modulo 998244353; poly_mul pads to power of two; poly_divmod does long division with modular inverses; poly_inv_series uses Newton doubling.
- **Starter / Tests / Reference:** [`templates/alg/alg_73_number_theoretic_transform_polynomials.rs`](../templates/alg/alg_73_number_theoretic_transform_polynomials.rs) · [`tests/alg/alg_73_number_theoretic_transform_polynomials.rs`](../tests/alg/alg_73_number_theoretic_transform_polynomials.rs) · [`solutions/alg/alg_73_number_theoretic_transform_polynomials.rs`](../solutions/alg/alg_73_number_theoretic_transform_polynomials.rs)

### Exercises

1. Implement multipoint evaluation and interpolation with a product tree.
2. Add FPS log/exp and formal power series composition.
3. Support arbitrary NTT-friendly moduli and CRT convolution for large coefficients.
4. Benchmark against schoolbook multiplication and FFT-based convolution.

### Progressive Hints

<details><summary>Hint 1</summary>

Use wlen = g^((MOD-1)/len) and its modular inverse for the inverse transform, then scale by n^{-1}.

</details>
<details><summary>Hint 2</summary>

For long division, subtract lead_coeff * x^shift * divisor repeatedly.

</details>
<details><summary>Hint 3</summary>

Newton iteration for series inverse: g <- g * (2 - a*g) mod x^k.

</details>

### References

- Cooley & Tukey, An algorithm for the machine calculation of complex Fourier series (1965)
- Nussbaumer, Fast Fourier Transform and Convolution Algorithms (Springer)
- von zur Gathen & Gerhard, Modern Computer Algebra (Cambridge University Press)

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-73 && ./catalogue/project_grader/pgrade grade --project ALG-73`

---

<a id="alg-74-pollards-rho-pollards-p-1-factorization"></a>

## ALG-74 — Pollard's Rho & Pollard's p-1 Factorization

**ID:** `alg_74_pollard_rho_p_minus_one_factorization` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Factor 64-bit integers with deterministic Miller-Rabin, Pollard-Brent rho, Pollard p-1 and complete recursive factorization.

- **Core Concepts:** Miller-Rabin bases, modular multiplication with u128, cycle detection, Brent rho, p-1 smoothness, trial division.
- **Stretch:** Add Montgomery multiplication and ECM for 128-bit-scale factorization.
- **Architecture:** is_prime uses deterministic 64-bit witness bases; pollard_rho implements Brent cycle detection with gcd batching; pollard_p_minus_one raises a to successive j; factorize recurses and sorts prime factors.
- **Starter / Tests / Reference:** [`templates/alg/alg_74_pollard_rho_p_minus_one_factorization.rs`](../templates/alg/alg_74_pollard_rho_p_minus_one_factorization.rs) · [`tests/alg/alg_74_pollard_rho_p_minus_one_factorization.rs`](../tests/alg/alg_74_pollard_rho_p_minus_one_factorization.rs) · [`solutions/alg/alg_74_pollard_rho_p_minus_one_factorization.rs`](../solutions/alg/alg_74_pollard_rho_p_minus_one_factorization.rs)

### Exercises

1. Add Pollard rho with Montgomery multiplication for larger integers.
2. Implement ECM (elliptic curve method) for harder composites.
3. Add a quadratic sieve prototype and benchmark against rho.
4. Test on Carmichael numbers and semiprimes near 2^63.

### Progressive Hints

<details><summary>Hint 1</summary>

Use u128 intermediate products for 64-bit modular multiplication.

</details>
<details><summary>Hint 2</summary>

In Brent rho, batch gcd products over blocks and fall back to single-step gcd when g == n.

</details>
<details><summary>Hint 3</summary>

Handle even factors and prime inputs before invoking rho; sort the factor multiset.

</details>

### References

- Miller, Riemann's hypothesis and tests for primality (JCSS 1976)
- Rabin, Probabilistic algorithm for testing primality (Journal of Number Theory 1980)
- Pollard, A Monte Carlo method for factorization (BIT Numerical Mathematics 1975)
- Pollard, Theorems on factorization and primality testing (Proc. Cambridge Philos. Soc. 1974)

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-74 && ./catalogue/project_grader/pgrade grade --project ALG-74`

---

<a id="alg-75-convex-hull-rotating-calipers-polygon-clipping"></a>

## ALG-75 — Convex Hull, Rotating Calipers & Polygon Clipping

**ID:** `alg_75_convex_hull_rotating_calipers_clipping` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Compute convex hulls with Andrew monotone chain, diameters/width with rotating calipers, and clip polygons with Sutherland-Hodgman.

- **Core Concepts:** Cross products, monotone chain, rotating calipers, diameter/width, polygon clipping, point-in-polygon.
- **Stretch:** Add Minkowski sums, triangulation, and robust orientation predicates.
- **Architecture:** convex_hull sorts/dedups points and builds lower/upper chains using orientation; polygon_diameter uses antipodal calipers; clip_polygon_sutherland_hodgman clips against each CCW edge and intersects segment boundaries.
- **Starter / Tests / Reference:** [`templates/alg/alg_75_convex_hull_rotating_calipers_clipping.rs`](../templates/alg/alg_75_convex_hull_rotating_calipers_clipping.rs) · [`tests/alg/alg_75_convex_hull_rotating_calipers_clipping.rs`](../tests/alg/alg_75_convex_hull_rotating_calipers_clipping.rs) · [`solutions/alg/alg_75_convex_hull_rotating_calipers_clipping.rs`](../solutions/alg/alg_75_convex_hull_rotating_calipers_clipping.rs)

### Exercises

1. Add polygon offsetting/minkowski sums and triangulation.
2. Implement half-plane intersection for linear programming in 2D.
3. Add robust predicates/shewchuk adaptive orientation tests.
4. Test clipping and hulls on degenerate collinear and duplicate inputs.

### Progressive Hints

<details><summary>Hint 1</summary>

Sort points lexicographically and pop while orient(a,b,p) <= 0 to remove collinear interior points.

</details>
<details><summary>Hint 2</summary>

In rotating calipers, advance the antipodal pointer while triangle area increases.

</details>
<details><summary>Hint 3</summary>

Sutherland-Hodgman emits intersections when crossing each clip-edge half-plane.

</details>

### References

- Andrew, Another efficient algorithm for convex hulls in two dimensions (Information Processing Letters 1979)
- Shamos & Hoey, Geometric intersection problems (FOCS 1976)
- Sutherland & Hodgman, Reentrant polygon clipping (CACM 1974)
- de Berg et al., Computational Geometry: Algorithms and Applications (Springer)

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-75 && ./catalogue/project_grader/pgrade grade --project ALG-75`

---

<a id="alg-76-aberth-ehrlich-polynomial-root-finder"></a>

## ALG-76 — Aberth-Ehrlich Polynomial Root Finder

**ID:** `alg_76_aberth_polynomial_root_finder` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Find all complex roots of a polynomial simultaneously with Aberth-Ehrlich iteration, Cauchy bounds and Horner evaluation.

- **Core Concepts:** Complex arithmetic, Horner scheme, Cauchy root bound, Aberth correction, simultaneous iteration.
- **Stretch:** Add multiple-root deflation and compensated Horner evaluation.
- **Architecture:** Complex implements arithmetic/division; eval_poly and derivative_poly use Horner; aberth_ehrlich initializes roots on a Cauchy-bound circle and applies the Newton-like Aberth correction including pairwise repulsion terms.
- **Starter / Tests / Reference:** [`templates/alg/alg_76_aberth_polynomial_root_finder.rs`](../templates/alg/alg_76_aberth_polynomial_root_finder.rs) · [`tests/alg/alg_76_aberth_polynomial_root_finder.rs`](../tests/alg/alg_76_aberth_polynomial_root_finder.rs) · [`solutions/alg/alg_76_aberth_polynomial_root_finder.rs`](../solutions/alg/alg_76_aberth_polynomial_root_finder.rs)

### Exercises

1. Implement Durand-Kerner as a fallback and compare convergence basins.
2. Add defensive handling for multiple roots via gcd(p,p') deflation.
3. Use compensated Horner evaluation for ill-conditioned polynomials.
4. Benchmark conditioning on Wilkinson and Chebyshev polynomials.

### Progressive Hints

<details><summary>Hint 1</summary>

Trim leading/trailing zero coefficients and use the Cauchy bound 1 + max |a_i/a_n| for initial radius.

</details>
<details><summary>Hint 2</summary>

The Aberth correction is w / (1 - w * sum_{j!=k} 1/(z_k - z_j)) where w = p(z)/p'(z).

</details>
<details><summary>Hint 3</summary>

Spread initial guesses around a circle to avoid symmetry traps on roots of unity.

</details>

### References

- Aberth, Iteration methods for finding all zeros of a polynomial simultaneously (Mathematics of Computation 1973)
- Ehrlich, A modified Newton method for polynomials (CACM 1967)
- Higham, Accuracy and Stability of Numerical Algorithms (SIAM)

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-76 && ./catalogue/project_grader/pgrade grade --project ALG-76`

---

<a id="alg-77-bpe-unigram-wordpiece-tokenizers"></a>

## ALG-77 — BPE, Unigram & WordPiece Tokenizers

**ID:** `alg_77_bpe_unigram_wordpiece_tokenizers` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Implement byte-pair-encoding merge training, WordPiece greedy longest-match with continuations, and Unigram Viterbi segmentation.

- **Core Concepts:** Subword tokenization, BPE merges, WordPiece continuation prefixes, Unigram language model, Viterbi.
- **Stretch:** Implement byte-level BPE and Unigram EM vocabulary pruning.
- **Architecture:** train_bpe counts adjacent symbol pairs on whitespace words, merges the most frequent pair and records merge order; BpeTokenizer applies merges in order; WordPieceTokenizer greedily matches longest vocab pieces; UnigramModel segments by Viterbi over log probabilities.
- **Starter / Tests / Reference:** [`templates/alg/alg_77_bpe_unigram_wordpiece_tokenizers.rs`](../templates/alg/alg_77_bpe_unigram_wordpiece_tokenizers.rs) · [`tests/alg/alg_77_bpe_unigram_wordpiece_tokenizers.rs`](../tests/alg/alg_77_bpe_unigram_wordpiece_tokenizers.rs) · [`solutions/alg/alg_77_bpe_unigram_wordpiece_tokenizers.rs`](../solutions/alg/alg_77_bpe_unigram_wordpiece_tokenizers.rs)

### Exercises

1. Add byte-level BPE with a 256-byte base vocabulary.
2. Train Unigram vocabulary pruning via EM and likelihood loss.
3. Implement pair-frequency caching for fast BPE training on large corpora.
4. Compare tokenization fertility and compression across languages.

### Progressive Hints

<details><summary>Hint 1</summary>

BPE starts from characters and repeatedly merges the most frequent adjacent pair.

</details>
<details><summary>Hint 2</summary>

WordPiece prepends ## to pieces that do not start at the beginning of a word.

</details>
<details><summary>Hint 3</summary>

Unigram segmentation maximizes the sum of token log-probabilities with DP/Viterbi.

</details>

### References

- Sennrich, Haddow & Birch, Neural Machine Translation of Rare Words with Subword Units (ACL 2016)
- Wu et al., Google's Neural Machine Translation System (arXiv:1609.08144, WordPiece)
- Kudo, Subword Regularization: Improving Neural Network Translation Models with Multiple Subword Candidates (ACL 2018)

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-77 && ./catalogue/project_grader/pgrade grade --project ALG-77`

---

<a id="alg-78-word2vec-skip-gram-negative-sampling"></a>

## ALG-78 — Word2Vec Skip-Gram & Negative Sampling

**ID:** `alg_78_word2vec_skip_gram_negative_sampling` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Train deterministic skip-gram word embeddings with negative sampling, unigram^0.75 noise distribution and cosine nearest neighbors.

- **Core Concepts:** Skip-gram, negative sampling, sigmoid/logistic gradients, subsampling, noise distribution, cosine similarity.
- **Stretch:** Add subsampling and Hogwild parallel training with an alias-table sampler.
- **Architecture:** Word2Vec::train initializes input/output matrices, builds a unigram^0.75 CDF noise table, iterates sentence center-context pairs within a window, draws negative samples and updates embeddings with logistic gradients.
- **Starter / Tests / Reference:** [`templates/alg/alg_78_word2vec_skip_gram_negative_sampling.rs`](../templates/alg/alg_78_word2vec_skip_gram_negative_sampling.rs) · [`tests/alg/alg_78_word2vec_skip_gram_negative_sampling.rs`](../tests/alg/alg_78_word2vec_skip_gram_negative_sampling.rs) · [`solutions/alg/alg_78_word2vec_skip_gram_negative_sampling.rs`](../solutions/alg/alg_78_word2vec_skip_gram_negative_sampling.rs)

### Exercises

1. Implement frequent-word subsampling and Hogwild-style parallel updates.
2. Compare CBOW versus skip-gram and tune window/dimension.
3. Add negative sampling alias table for O(1) sampling.
4. Evaluate analogies and nearest-neighbor quality on a small corpus.

### Progressive Hints

<details><summary>Hint 1</summary>

For each positive pair maximize log sigmoid(u·v); for negatives maximize log sigmoid(-u·v).

</details>
<details><summary>Hint 2</summary>

The gradient of the logistic loss is (label - sigmoid(score)) times lr.

</details>
<details><summary>Hint 3</summary>

Sample negatives from a unigram^0.75 distribution to flatten frequent words.

</details>

### References

- Mikolov, Chen, Corrado & Dean, Efficient Estimation of Word Representations in Vector Space (arXiv:1301.3781)
- Mikolov et al., Distributed Representations of Words and Phrases and their Compositionality (NIPS 2013)
- Goldberg & Levy, word2vec Explained: Deriving Mikolov et al.'s Negative-Sampling Word-Embedding Method (arXiv:1402.3722)

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-78 && ./catalogue/project_grader/pgrade grade --project ALG-78`

---

<a id="alg-79-gaussian-process-regression-kernel-ridge"></a>

## ALG-79 — Gaussian Process Regression & Kernel Ridge

**ID:** `alg_79_gaussian_process_kernel_ridge` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Implement RBF and Matérn-3/2 kernels, Cholesky solves, kernel ridge prediction, GP posterior mean/variance and log marginal likelihood.

- **Core Concepts:** Kernels, positive-definite matrices, Cholesky decomposition, kernel ridge, GP posterior, marginal likelihood.
- **Stretch:** Add marginal-likelihood hyperparameter optimization and inducing-point sparsity.
- **Architecture:** Kernel::eval handles RBF and Matérn-3/2; cholesky/cholesky_solve implement factorization and triangular solves; GaussianProcess::fit solves (K+noise I) alpha = y; predict computes posterior mean and variance; KernelRidge adds lambda on the diagonal.
- **Starter / Tests / Reference:** [`templates/alg/alg_79_gaussian_process_kernel_ridge.rs`](../templates/alg/alg_79_gaussian_process_kernel_ridge.rs) · [`tests/alg/alg_79_gaussian_process_kernel_ridge.rs`](../tests/alg/alg_79_gaussian_process_kernel_ridge.rs) · [`solutions/alg/alg_79_gaussian_process_kernel_ridge.rs`](../solutions/alg/alg_79_gaussian_process_kernel_ridge.rs)

### Exercises

1. Add hyperparameter optimization by marginal likelihood gradients.
2. Implement sparse inducing-point GP approximations.
3. Add ARD kernels and automatic relevance determination.
4. Compare GP and KRR inference time and uncertainty calibration.

### Progressive Hints

<details><summary>Hint 1</summary>

Cholesky fails when the kernel matrix is not positive definite; add jitter/noise to the diagonal.

</details>
<details><summary>Hint 2</summary>

GP posterior variance is k(x,x) - k_*^T (K+noise I)^{-1} k_*.

</details>
<details><summary>Hint 3</summary>

Log marginal likelihood is -1/2(y^T alpha + log|K+noise I| + n log 2pi).

</details>

### References

- Rasmussen & Williams, Gaussian Processes for Machine Learning (MIT Press 2006)
- Schölkopf & Smola, Learning with Kernels (MIT Press 2002)
- Murphy, Machine Learning: A Probabilistic Perspective (MIT Press 2012)

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-79 && ./catalogue/project_grader/pgrade grade --project ALG-79`

---

<a id="alg-80-apriori-fp-growth-frequent-itemsets"></a>

## ALG-80 — Apriori & FP-Growth Frequent Itemsets

**ID:** `alg_80_apriori_fp_growth_itemsets` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Mine frequent itemsets with Apriori candidate generation and FP-Growth over FP-trees, plus confidence/lift association rule metrics.

- **Core Concepts:** Frequent itemsets, support/confidence/lift, Apriori pruning, FP-tree, conditional pattern base.
- **Stretch:** Add Eclat bitsets and closed itemset mining.
- **Architecture:** apriori joins frequent k-itemsets, counts support and prunes by threshold; build_fp_tree sorts items by frequency and stores prefix counts, mine_fp recursively projects conditional pattern bases; rule_confidence_lift computes metrics directly.
- **Starter / Tests / Reference:** [`templates/alg/alg_80_apriori_fp_growth_itemsets.rs`](../templates/alg/alg_80_apriori_fp_growth_itemsets.rs) · [`tests/alg/alg_80_apriori_fp_growth_itemsets.rs`](../tests/alg/alg_80_apriori_fp_growth_itemsets.rs) · [`solutions/alg/alg_80_apriori_fp_growth_itemsets.rs`](../solutions/alg/alg_80_apriori_fp_growth_itemsets.rs)

### Exercises

1. Add Eclat/vertical bitset mining and compare on dense datasets.
2. Implement closed/maximal itemset mining with CHARM or LCM.
3. Add support for weighted/cost-based association rules.
4. Benchmark on synthetic retail and market-basket datasets.

### Progressive Hints

<details><summary>Hint 1</summary>

Apriori only joins itemsets sharing a (k-1)-prefix and then checks full support.

</details>
<details><summary>Hint 2</summary>

FP-tree compresses transactions by sharing prefixes and ordering items by descending frequency.

</details>
<details><summary>Hint 3</summary>

For each item, collect parent paths as conditional patterns and recurse on the projected tree.

</details>

### References

- Agrawal & Srikant, Fast Algorithms for Mining Association Rules (VLDB 1994)
- Han, Pei & Yin, Mining Frequent Patterns without Candidate Generation (SIGMOD 2000)
- Tan, Steinbach & Kumar, Introduction to Data Mining (Pearson)

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-80 && ./catalogue/project_grader/pgrade grade --project ALG-80`

---

<a id="alg-81-r-tree-hilbert-curve-spatial-indexing"></a>

## ALG-81 — R-Tree & Hilbert Curve Spatial Indexing

**ID:** `alg_81_r_tree_hilbert_spatial_index` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Implement Hilbert curve coordinate mapping and a bounding-box tree with insert, rectangle intersection queries and nearest-neighbor search.

- **Core Concepts:** Hilbert space-filling curve, bounding boxes, R-tree splitting, rectangle intersection, branch-and-bound nearest neighbor.
- **Stretch:** Add deletion with condensing, bulk loading, and k-NN search.
- **Architecture:** xy2d/d2xy implement Hilbert rotation recursion; Rect provides area/union/intersection/distance; RTree stores leaf buckets and internal children with bounding boxes, splitting leaves by spread along the wider axis and recursing on minimal enlargement.
- **Starter / Tests / Reference:** [`templates/alg/alg_81_r_tree_hilbert_spatial_index.rs`](../templates/alg/alg_81_r_tree_hilbert_spatial_index.rs) · [`tests/alg/alg_81_r_tree_hilbert_spatial_index.rs`](../tests/alg/alg_81_r_tree_hilbert_spatial_index.rs) · [`solutions/alg/alg_81_r_tree_hilbert_spatial_index.rs`](../solutions/alg/alg_81_r_tree_hilbert_spatial_index.rs)

### Exercises

1. Add quadratic/linear R-tree splitting and deletion with condensing.
2. Add bulk loading by Hilbert sort or STR packing.
3. Implement k-NN queries with a priority queue.
4. Benchmark query throughput versus brute force on clustered points.

### Progressive Hints

<details><summary>Hint 1</summary>

In Hilbert coordinates, rotate and reflect sub-quadrants at each scale bit.

</details>
<details><summary>Hint 2</summary>

When splitting a full leaf, sort by center along the wider axis and halve into two leaves.

</details>
<details><summary>Hint 3</summary>

Nearest-neighbor search sorts children by bounding-box distance and prunes distant branches.

</details>

### References

- Guttman, R-Trees: A Dynamic Index Structure for Spatial Searching (SIGMOD 1984)
- Skilling, Programming the Hilbert curve (AIP Conference Proceedings 2004)
- Beckmann, Kriegel, Schneider & Seeger, The R*-tree (SIGMOD 1990)

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-81 && ./catalogue/project_grader/pgrade grade --project ALG-81`

---

<a id="alg-82-spectral-clustering-laplacian-eigenmaps"></a>

## ALG-82 — Spectral Clustering & Laplacian Eigenmaps

**ID:** `alg_82_spectral_clustering_laplacian_eigenmaps` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Cluster data via spectral embedding: RBF/kNN affinity, symmetric normalized Laplacian, eigen-decomposition and k-means.

- **Core Concepts:** Affinity graphs, normalized Laplacian, spectral embedding, Jacobi eigen-decomposition, k-means.
- **Stretch:** Add self-tuning affinity and out-of-sample extension.
- **Architecture:** rbf_affinity/knn_affinity build similarity matrices; normalized_laplacian forms I - D^-1/2 W D^-1/2; eigen_symmetric uses Jacobi rotations; spectral_embedding takes row-normalized smallest eigenvectors; kmeans uses farthest-point initialization and Lloyd updates.
- **Starter / Tests / Reference:** [`templates/alg/alg_82_spectral_clustering_laplacian_eigenmaps.rs`](../templates/alg/alg_82_spectral_clustering_laplacian_eigenmaps.rs) · [`tests/alg/alg_82_spectral_clustering_laplacian_eigenmaps.rs`](../tests/alg/alg_82_spectral_clustering_laplacian_eigenmaps.rs) · [`solutions/alg/alg_82_spectral_clustering_laplacian_eigenmaps.rs`](../solutions/alg/alg_82_spectral_clustering_laplacian_eigenmaps.rs)

### Exercises

1. Add self-tuning local scaling affinity (Zelnik-Manor & Perona).
2. Implement diffusion maps and heat-kernel scaling.
3. Add Nyström out-of-sample extension for new points.
4. Evaluate clustering quality with NMI/ARI on synthetic and image data.

### Progressive Hints

<details><summary>Hint 1</summary>

For normalized spectral clustering, row-normalize the first k eigenvectors before k-means.

</details>
<details><summary>Hint 2</summary>

The smallest eigenvalue of the normalized Laplacian is zero with eigenvector sqrt(degrees).

</details>
<details><summary>Hint 3</summary>

Use farthest-point deterministic initialization in k-means for reproducible clusters.

</details>

### References

- Ng, Jordan & Weiss, On Spectral Clustering: Analysis and an Algorithm (NIPS 2001)
- von Luxburg, A tutorial on spectral clustering (Statistics and Computing 2007)
- Belkin & Niyogi, Laplacian Eigenmaps for Dimensionality Reduction and Data Representation (Neural Computation 2003)

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-82 && ./catalogue/project_grader/pgrade grade --project ALG-82`

---

<a id="alg-83-scrypt-memory-hard-kdf-pbkdf2-hmac"></a>

## ALG-83 — scrypt Memory-Hard KDF & PBKDF2-HMAC

**ID:** `alg_83_scrypt_pbkdf2_hmac_kdf` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Implement SHA-256, HMAC-SHA256, PBKDF2-HMAC-SHA256 and scrypt ROMix/BlockMix/Salsa20-8 against RFC 7914 vectors.

- **Core Concepts:** SHA-256, HMAC, PBKDF2, scrypt, Salsa20/8, ROMix, BlockMix, memory-hard KDF.
- **Stretch:** Add Argon2id and parallel scrypt lanes with constant-time verification.
- **Architecture:** sha256 implements FIPS 180-4; hmac_sha256 pads keys to 64 bytes; pbkdf2_hmac_sha256 iterates HMAC blocks; salsa20_8_core, block_mix and romix implement scrypt; scrypt derives p*128*r blocks via PBKDF2 and applies ROMix per lane.
- **Starter / Tests / Reference:** [`templates/alg/alg_83_scrypt_pbkdf2_hmac_kdf.rs`](../templates/alg/alg_83_scrypt_pbkdf2_hmac_kdf.rs) · [`tests/alg/alg_83_scrypt_pbkdf2_hmac_kdf.rs`](../tests/alg/alg_83_scrypt_pbkdf2_hmac_kdf.rs) · [`solutions/alg/alg_83_scrypt_pbkdf2_hmac_kdf.rs`](../solutions/alg/alg_83_scrypt_pbkdf2_hmac_kdf.rs)

### Exercises

1. Implement Argon2id and compare memory-hardness parameters.
2. Add constant-time comparison and zeroizing key buffers.
3. Parallelize scrypt lanes p using threads.
4. Benchmark memory/time cost across N, r, p parameters.

### Progressive Hints

<details><summary>Hint 1</summary>

Salsa20/8 core reads 16 little-endian u32 words and performs 4 double rounds.

</details>
<details><summary>Hint 2</summary>

BlockMix XORs each 64-byte block with a running value, applies Salsa20/8 and reorders even then odd blocks.

</details>
<details><summary>Hint 3</summary>

ROMix fills V[i] with sequential BlockMix outputs and then randomly XORs V[Integerify(X) mod N].

</details>

### References

- Percival, Stronger key derivation via sequential memory-hard functions (BSDCon 2009)
- RFC 7914, The scrypt Password-Based Key Derivation Function (IETF 2016)
- RFC 8018, PKCS #5: Password-Based Cryptography Specification Version 2.1
- RFC 2104, HMAC: Keyed-Hashing for Message Authentication

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-83 && ./catalogue/project_grader/pgrade grade --project ALG-83`

---

<a id="alg-84-pedersen-commitments-schnorr-proofs"></a>

## ALG-84 — Pedersen Commitments & Schnorr Proofs

**ID:** `alg_84_pedersen_commitments_schnorr_proofs` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Implement toy-field Pedersen commitments and Fiat-Shamir Schnorr signatures with completeness, soundness and forgery checks.

- **Core Concepts:** Pedersen commitments, blinding, hiding/binding, Schnorr identification, Fiat-Shamir, modular arithmetic.
- **Stretch:** Move to a 256-bit group and add batch verification and range proofs.
- **Architecture:** Uses subgroup order-11 generator arithmetic mod 23 as a pedagogical field; pedersen_commit computes g^m h^r; schnorr_keypair/sign/verify implement deterministic nonce hashing, challenge and verification equations using modular exponentiation.
- **Starter / Tests / Reference:** [`templates/alg/alg_84_pedersen_commitments_schnorr_proofs.rs`](../templates/alg/alg_84_pedersen_commitments_schnorr_proofs.rs) · [`tests/alg/alg_84_pedersen_commitments_schnorr_proofs.rs`](../tests/alg/alg_84_pedersen_commitments_schnorr_proofs.rs) · [`solutions/alg/alg_84_pedersen_commitments_schnorr_proofs.rs`](../solutions/alg/alg_84_pedersen_commitments_schnorr_proofs.rs)

### Exercises

1. Replace toy parameters with a 256-bit prime-order subgroup and hash-to-scalar.
2. Implement batch verification and zero-knowledge range proofs.
3. Add transcript-separated Fiat-Shamir and domain separation.
4. Test against RFC 8032 EdDSA-related Schnorr variants.

### Progressive Hints

<details><summary>Hint 1</summary>

Pedersen commitment is g^m h^r; additive homomorphism means commitments multiply under addition of messages.

</details>
<details><summary>Hint 2</summary>

Schnorr signing picks nonce k, computes R=g^k, challenge e=H(R,msg), response s=k+e*x.

</details>
<details><summary>Hint 3</summary>

Verification recomputes R' = g^s * y^{-e} and checks H(R',msg) == e.

</details>

### References

- Pedersen, Non-interactive and information-theoretic secure verifiable secret sharing (CRYPTO 1991)
- Schnorr, Efficient signature generation by smart cards (Journal of Cryptology 1991)
- Boneh & Shoup, A Graduate Course in Applied Cryptography

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-84 && ./catalogue/project_grader/pgrade grade --project ALG-84`

---

<a id="alg-85-fountain-codes-lt-erasure-coding"></a>

## ALG-85 — Fountain Codes (LT) & Erasure Coding

**ID:** `alg_85_fountain_codes_lt_erasure_coding` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Encode data into XORed LT fountain symbols with robust-soliton degrees and recover it with a belief-propagation peeling decoder.

- **Core Concepts:** LT codes, robust soliton distribution, XOR encoding, belief propagation, peeling decoder, overhead.
- **Stretch:** Add a systematic Raptor-style precode and overhead curves.
- **Architecture:** sample_degree samples a robust soliton degree distribution; source_indices deterministically picks source blocks from a seed; lt_encode XORs selected blocks; lt_decode maintains equation sets and peels singleton equations while propagating XORs.
- **Starter / Tests / Reference:** [`templates/alg/alg_85_fountain_codes_lt_erasure_coding.rs`](../templates/alg/alg_85_fountain_codes_lt_erasure_coding.rs) · [`tests/alg/alg_85_fountain_codes_lt_erasure_coding.rs`](../tests/alg/alg_85_fountain_codes_lt_erasure_coding.rs) · [`solutions/alg/alg_85_fountain_codes_lt_erasure_coding.rs`](../solutions/alg/alg_85_fountain_codes_lt_erasure_coding.rs)

### Exercises

1. Add belief-propagation LDPC/raptor precode before LT encoding.
2. Measure decoding failure probability versus overhead for many seeds.
3. Implement Gaussian elimination fallback for small k.
4. Optimize memory layout for SIMD XOR of blocks.

### Progressive Hints

<details><summary>Hint 1</summary>

Both encoder and decoder derive the same source indices from symbol seeds.

</details>
<details><summary>Hint 2</summary>

In peeling, equations with zero unknowns must be checked for consistency and discarded.

</details>
<details><summary>Hint 3</summary>

Removing a solved variable XORs its value into every equation containing it and can create new singletons.

</details>

### References

- Luby, LT Codes (FOCS 2002)
- Shokrollahi, Raptor Codes (IEEE Transactions on Information Theory 2006)
- MacKay, Fountain Codes (IEE Proceedings - Communications 2005)

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-85 && ./catalogue/project_grader/pgrade grade --project ALG-85`

---

<a id="alg-86-cubic-congestion-control-codel-aqm"></a>

## ALG-86 — CUBIC Congestion Control & CoDel AQM

**ID:** `alg_86_cubic_congestion_control_codel` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Implement CUBIC window growth with TCP-friendly estimation and CoDel controlled-delay AQM dropping.

- **Core Concepts:** Cubic window function, loss reduction, TCP-friendly region, CoDel sojourn, drop schedule.
- **Stretch:** Add FQ-CoDel and HyStart++ to the congestion simulation.
- **Architecture:** Cubic tracks cwnd, w_max, k, beta and w_est; on_loss reduces cwnd by beta and recomputes k; on_ack takes max of cubic and Reno-friendly estimates; CoDel tracks first_above_time and schedules drops at interval/sqrt(count).
- **Starter / Tests / Reference:** [`templates/alg/alg_86_cubic_congestion_control_codel.rs`](../templates/alg/alg_86_cubic_congestion_control_codel.rs) · [`tests/alg/alg_86_cubic_congestion_control_codel.rs`](../tests/alg/alg_86_cubic_congestion_control_codel.rs) · [`solutions/alg/alg_86_cubic_congestion_control_codel.rs`](../solutions/alg/alg_86_cubic_congestion_control_codel.rs)

### Exercises

1. Implement pacing and HyStart++ slow start.
2. Add FQ-CoDel with flow hashing and per-flow queues.
3. Simulate a TCP/BBR and CoDel network with a deterministic link model.
4. Visualize cwnd, RTT and drop traces over time.

### Progressive Hints

<details><summary>Hint 1</summary>

CUBIC window is C*(t-K)^3 + W_max where K = cbrt(W_max*(1-beta)/C).

</details>
<details><summary>Hint 2</summary>

CoDel enters dropping only after sojourn stays above target for a full interval.

</details>
<details><summary>Hint 3</summary>

Drop spacing shrinks as interval/sqrt(count) to drain persistent queues.

</details>

### References

- Ha, Rhee & Xu, CUBIC: a new TCP-friendly high-speed TCP variant (ACM SIGOPS OSR 2008)
- Nichols & Jacobson, Controlling Queue Delay (ACM Queue 2012)
- RFC 8289, Controlled Delay Active Queue Management (IETF 2018)

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-86 && ./catalogue/project_grader/pgrade grade --project ALG-86`

---

<a id="alg-87-kademlia-dht-routing-rpc"></a>

## ALG-87 — Kademlia DHT Routing & RPC

**ID:** `alg_87_kademlia_dht_routing_rpc` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Simulate a Kademlia DHT with XOR-distance IDs, k-buckets, iterative FIND_NODE/FIND_VALUE lookups and STORE replication.

- **Core Concepts:** XOR metric, k-buckets, routing table refresh, iterative lookup, DHT store/find value, replication.
- **Stretch:** Add bucket splitting, refresh RPCs, and churn simulation.
- **Architecture:** KadNode keeps 64 k-buckets indexed by leading zeros of XOR distance and a local key-value store; KadNetwork runs iterative lookups over alpha closest unqueried peers; store replicates to k closest nodes; get performs FIND_VALUE.
- **Starter / Tests / Reference:** [`templates/alg/alg_87_kademlia_dht_routing_rpc.rs`](../templates/alg/alg_87_kademlia_dht_routing_rpc.rs) · [`tests/alg/alg_87_kademlia_dht_routing_rpc.rs`](../tests/alg/alg_87_kademlia_dht_routing_rpc.rs) · [`solutions/alg/alg_87_kademlia_dht_routing_rpc.rs`](../solutions/alg/alg_87_kademlia_dht_routing_rpc.rs)

### Exercises

1. Add bucket splitting and periodic bucket refresh RPCs.
2. Simulate message delays, churn and node failures.
3. Implement RPC ID matching and iterative vs recursive lookup modes.
4. Measure lookup hops and replication stability under churn.

### Progressive Hints

<details><summary>Hint 1</summary>

Bucket index is leading_zeros(id ^ peer), and eviction keeps the k closest peers.

</details>
<details><summary>Hint 2</summary>

Iterative lookup maintains a shortlist sorted by XOR distance to the target key.

</details>
<details><summary>Hint 3</summary>

FIND_VALUE returns immediately on a value hit; otherwise the lookup converges to k closest peers.

</details>

### References

- Maymounkov & Mazières, Kademlia: A Peer-to-Peer Information System Based on the XOR Metric (IPTPS 2002)
- Baumgart & Heep, Kademlia: A Design Specification (kademlia.scs.stanford.edu)
- Stoica et al., Chord: A Scalable Peer-to-peer Lookup Service for Internet Applications (SIGCOMM 2001)

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-87 && ./catalogue/project_grader/pgrade grade --project ALG-87`

---

<a id="alg-88-sparse-merkle-tree-membership-proofs"></a>

## ALG-88 — Sparse Merkle Tree & Membership Proofs

**ID:** `alg_88_sparse_merkle_tree_membership_proofs` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Maintain a fixed-depth sparse Merkle tree with deterministic 256-bit digests, inclusion/non-inclusion proofs and tamper verification.

- **Core Concepts:** Sparse Merkle tree, default zero hashes, inclusion proof, non-inclusion proof, root verification.
- **Stretch:** Add persistent versions, compressed proofs, and SHA-256 domain separation.
- **Architecture:** SparseMerkleTree caches node hashes by (level,prefix), precomputes zero hashes for empty subtrees, updates the path to root and produces sibling arrays; verify_proof folds leaf-to-root using key bits.
- **Starter / Tests / Reference:** [`templates/alg/alg_88_sparse_merkle_tree_membership_proofs.rs`](../templates/alg/alg_88_sparse_merkle_tree_membership_proofs.rs) · [`tests/alg/alg_88_sparse_merkle_tree_membership_proofs.rs`](../tests/alg/alg_88_sparse_merkle_tree_membership_proofs.rs) · [`solutions/alg/alg_88_sparse_merkle_tree_membership_proofs.rs`](../solutions/alg/alg_88_sparse_merkle_tree_membership_proofs.rs)

### Exercises

1. Add batch updates and persistent root versions.
2. Replace the toy digest with SHA-256/BLAKE3 and domain separation per level.
3. Implement compressed SMT proofs for non-inclusion.
4. Benchmark proof size and verification against binary Merkle trees.

### Progressive Hints

<details><summary>Hint 1</summary>

Empty leaves use a canonical zero hash and empty internal nodes hash two zero children.

</details>
<details><summary>Hint 2</summary>

Update only rehashes the path from the leaf to the root, memoizing (level,prefix) nodes.

</details>
<details><summary>Hint 3</summary>

Verification recomputes the root from leaf value or empty leaf and sibling list.

</details>

### References

- Laurie, Langley & Kasper, Certificate Transparency (RFC 6962, IETF 2013)
- Mykletun, Narasimha & Tsudik, Authentication and Integrity in Outsourced Databases (ACM TOS 2006)
- Wood, Ethereum: A Secure Decentralised Generalised Transaction Ledger (Yellow Paper)

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-88 && ./catalogue/project_grader/pgrade grade --project ALG-88`

---

<a id="alg-89-bvh-with-surface-area-heuristic-ray-traversal"></a>

## ALG-89 — BVH with Surface Area Heuristic & Ray Traversal

**ID:** `alg_89_bvh_surface_area_heuristic_ray_traversal` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Build a bounding-volume hierarchy with binned SAH splits and trace rays through triangles with slab tests and Möller-Trumbore intersection.

- **Core Concepts:** AABB, ray-slab intersection, Möller-Trumbore, surface area heuristic, BVH traversal, closest hit.
- **Stretch:** Add BVH refitting, animation, and SIMD traversal.
- **Architecture:** Vec3/Ray/Aabb/Triangle primitives support intersection; Bvh::build_node computes binned SAH splits over centroid axes (or median strategy); trace_node visits nearer child first and tracks closest hit.
- **Starter / Tests / Reference:** [`templates/alg/alg_89_bvh_surface_area_heuristic_ray_traversal.rs`](../templates/alg/alg_89_bvh_surface_area_heuristic_ray_traversal.rs) · [`tests/alg/alg_89_bvh_surface_area_heuristic_ray_traversal.rs`](../tests/alg/alg_89_bvh_surface_area_heuristic_ray_traversal.rs) · [`solutions/alg/alg_89_bvh_surface_area_heuristic_ray_traversal.rs`](../solutions/alg/alg_89_bvh_surface_area_heuristic_ray_traversal.rs)

### Exercises

1. Add triangle strips/meshes and BVH refitting for animation.
2. Implement QBVH/SIMD traversal and stackless traversal.
3. Add Embree-style spatial splits and SAH cost visualization.
4. Benchmark traversal against brute force on clustered and uniform scenes.

### Progressive Hints

<details><summary>Hint 1</summary>

Ray-AABB slab tests keep t_min/t_max and reject empty intervals.

</details>
<details><summary>Hint 2</summary>

Binned SAH evaluates left/right surface area times primitive counts over candidate split planes.

</details>
<details><summary>Hint 3</summary>

Traverse the child whose bounding box entry t is smaller first to tighten the closest-hit bound.

</details>

### References

- Möller & Trumbore, Fast, Minimum Storage Ray/Triangle Intersection (Journal of Graphics Tools 1997)
- Wald, On Fast Construction of SAH-based Bounding Volume Hierarchies (IEEE Symposium on Interactive Ray Tracing 2007)
- Akenine-Möller et al., Real-Time Rendering (CRC Press)

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-89 && ./catalogue/project_grader/pgrade grade --project ALG-89`

---

<a id="alg-90-perlinsimplex-noise-poisson-disk-sampling"></a>

## ALG-90 — Perlin/Simplex Noise & Poisson-Disk Sampling

**ID:** `alg_90_perlin_simplex_noise_poisson_disk` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Generate deterministic Perlin and simplex 2D gradient noise with fBm, and sample well-spaced points with Bridson Poisson-disk sampling.

- **Core Concepts:** Gradient noise, permutation tables, fade curves, fBm, simplex skewing, Bridson sampling, spatial grid.
- **Stretch:** Add 3D/curl/tileable noise and variable-radius blue-noise sampling.
- **Architecture:** Noise2D builds a seeded permutation table and evaluates Perlin noise via fade/lerp/grad2, simplex noise via skew/unskew triangle contributions, and fBm octave summation; poisson_disk uses an active list and background grid with annulus candidates.
- **Starter / Tests / Reference:** [`templates/alg/alg_90_perlin_simplex_noise_poisson_disk.rs`](../templates/alg/alg_90_perlin_simplex_noise_poisson_disk.rs) · [`tests/alg/alg_90_perlin_simplex_noise_poisson_disk.rs`](../tests/alg/alg_90_perlin_simplex_noise_poisson_disk.rs) · [`solutions/alg/alg_90_perlin_simplex_noise_poisson_disk.rs`](../solutions/alg/alg_90_perlin_simplex_noise_poisson_disk.rs)

### Exercises

1. Add 3D Perlin/simplex noise and curl noise for fluid-like fields.
2. Implement tileable noise by wrapping permutation indices.
3. Add variable-radius Poisson sampling and blue-noise texture generation.
4. Visualize noise spectra and compare with white/blue noise.

### Progressive Hints

<details><summary>Hint 1</summary>

Perlin uses quintic fade interpolation between integer lattice gradients.

</details>
<details><summary>Hint 2</summary>

Simplex noise skews coordinates to a triangular lattice and sums three corner contributions.

</details>
<details><summary>Hint 3</summary>

Bridson sampling checks candidate points against background grid cells within two cells.

</details>

### References

- Perlin, An image synthesizer (SIGGRAPH 1985)
- Perlin, Improving noise (SIGGRAPH 2002)
- Bridson, Fast Poisson disk sampling in arbitrary dimensions (SIGGRAPH Sketches 2007)

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-90 && ./catalogue/project_grader/pgrade grade --project ALG-90`

---

<a id="alg-91-yin-pitch-detection-phase-vocoder"></a>

## ALG-91 — YIN Pitch Detection & Phase Vocoder

**ID:** `alg_91_yin_pitch_detection_phase_vocoder` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Estimate fundamental frequency with YIN difference functions and time-stretch audio with an STFT phase vocoder.

- **Core Concepts:** Difference function, CMNDF, parabolic interpolation, STFT, phase unwrapping, overlap-add, time stretching.
- **Stretch:** Add streaming phase vocoder blocks and a pitch-shift pipeline.
- **Architecture:** yin_pitch_detection computes difference, CMNDF, threshold selection and parabolic lag refinement; phase_vocoder_time_stretch uses Hann windows, local radix-2 FFT, phase deviation propagation and normalized overlap-add.
- **Starter / Tests / Reference:** [`templates/alg/alg_91_yin_pitch_detection_phase_vocoder.rs`](../templates/alg/alg_91_yin_pitch_detection_phase_vocoder.rs) · [`tests/alg/alg_91_yin_pitch_detection_phase_vocoder.rs`](../tests/alg/alg_91_yin_pitch_detection_phase_vocoder.rs) · [`solutions/alg/alg_91_yin_pitch_detection_phase_vocoder.rs`](../solutions/alg/alg_91_yin_pitch_detection_phase_vocoder.rs)

### Exercises

1. Add real-time streaming block processing and latency management.
2. Implement pitch shifting by combining time stretch with resampling.
3. Add harmonic-percussive separation before stretching.
4. Benchmark pitch accuracy on noisy and polyphonic test signals.

### Progressive Hints

<details><summary>Hint 1</summary>

The cumulative mean normalized difference avoids choosing lag zero.

</details>
<details><summary>Hint 2</summary>

Phase vocoder advances synthesis phase by omega*Hs + phase_deviation*(Hs/hop).

</details>
<details><summary>Hint 3</summary>

Normalize overlap-add output by the sum of squared windows to avoid amplitude modulation.

</details>

### References

- de Cheveigné & Kawahara, YIN, a fundamental frequency estimator for speech and music (JASA 2002)
- Flanagan & Golden, Phase vocoder (Bell System Technical Journal 1966)
- Zölzer (ed.), DAFX: Digital Audio Effects (Wiley)

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-91 && ./catalogue/project_grader/pgrade grade --project ALG-91`

---

<a id="alg-92-icp-ransac-point-cloud-registration"></a>

## ALG-92 — ICP & RANSAC Point-Cloud Registration

**ID:** `alg_92_icp_ransac_point_cloud_registration` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Align 2D point clouds with iterative closest point and estimate rigid transforms via closed-form rotation, plus robust RANSAC line fitting.

- **Core Concepts:** Rigid transforms, Kabsch 2D rotation, nearest neighbors, ICP convergence, RANSAC, robust fitting.
- **Stretch:** Add 3D SVD registration, point-to-plane ICP, and KD-tree matching.
- **Architecture:** Rigid2D stores cos/sin/translation with apply/compose; estimate_rigid_2d computes centroid-aligned cross/dot sums to recover rotation; icp_2d alternates nearest matching and transform updates; ransac_line samples seeded point pairs and counts inliers.
- **Starter / Tests / Reference:** [`templates/alg/alg_92_icp_ransac_point_cloud_registration.rs`](../templates/alg/alg_92_icp_ransac_point_cloud_registration.rs) · [`tests/alg/alg_92_icp_ransac_point_cloud_registration.rs`](../tests/alg/alg_92_icp_ransac_point_cloud_registration.rs) · [`solutions/alg/alg_92_icp_ransac_point_cloud_registration.rs`](../solutions/alg/alg_92_icp_ransac_point_cloud_registration.rs)

### Exercises

1. Extend to 3D Kabsch with SVD and point-to-plane ICP.
2. Add KD-tree nearest neighbor acceleration and robust kernels.
3. Implement RANSAC plane/cylinder fitting and PROSAC sampling.
4. Test convergence on partial overlaps and noisy LiDAR-style clouds.

### Progressive Hints

<details><summary>Hint 1</summary>

Closed-form 2D rotation aligns centered point sets using atan2(cross, dot).

</details>
<details><summary>Hint 2</summary>

ICP composes each incremental transform with the accumulated transform and stops on error/tolerance.

</details>
<details><summary>Hint 3</summary>

RANSAC tries many minimal samples and keeps the model with the most within-threshold inliers.

</details>

### References

- Besl & McKay, A Method for Registration of 3-D Shapes (IEEE TPAMI 1992)
- Fischler & Bolles, Random Sample Consensus (Communications of the ACM 1981)
- Arun, Huang & Blostein, Least-Squares Fitting of Two 3-D Point Sets (IEEE TPAMI 1987)

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-92 && ./catalogue/project_grader/pgrade grade --project ALG-92`

---

<a id="alg-93-de-bruijn-graph-genome-assembler"></a>

## ALG-93 — De Bruijn Graph Genome Assembler

**ID:** `alg_93_de_bruijn_graph_genome_assembler` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Assemble sequencing reads via k-mer counting, de Bruijn graph construction and unitig/contig compaction.

- **Core Concepts:** K-mers, de Bruijn graph, spectrum, graph compaction, tips/bubbles, contigs.
- **Stretch:** Add tip/bubble cleaning and synthetic-read assembly benchmarks.
- **Architecture:** kmer_counts/de_bruijn_graph build k-mer spectra; assemble_contigs builds edge multiplicities, walks unitig boundaries and cycles marking used edges, and emits contigs; kmer_coverage measures assembled spectrum coverage.
- **Starter / Tests / Reference:** [`templates/alg/alg_93_de_bruijn_graph_genome_assembler.rs`](../templates/alg/alg_93_de_bruijn_graph_genome_assembler.rs) · [`tests/alg/alg_93_de_bruijn_graph_genome_assembler.rs`](../tests/alg/alg_93_de_bruijn_graph_genome_assembler.rs) · [`solutions/alg/alg_93_de_bruijn_graph_genome_assembler.rs`](../solutions/alg/alg_93_de_bruijn_graph_genome_assembler.rs)

### Exercises

1. Add tip trimming and bubble popping based on coverage thresholds.
2. Implement a succinct de Bruijn graph with BOSS representation.
3. Add paired-end scaffolding and gap filling.
4. Evaluate N50 and misassembly rates on simulated sequencing reads.

### Progressive Hints

<details><summary>Hint 1</summary>

Nodes are (k-1)-mers and each k-mer is a directed edge from prefix to suffix.

</details>
<details><summary>Hint 2</summary>

Walk maximal paths through 1-in/1-out nodes; start at branch nodes and then consume leftover cycles.

</details>
<details><summary>Hint 3</summary>

Sort contigs deterministically and verify every observed k-mer is covered.

</details>

### References

- Pevzner, Tang & Waterman, An Eulerian path approach to DNA fragment assembly (PNAS 2001)
- Idury & Waterman, A new algorithm for DNA sequence assembly (Journal of Computational Biology 1995)
- Compeau, Pevzner & Tesler, How to apply de Bruijn graphs to genome assembly (Nature Biotechnology 2011)

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-93 && ./catalogue/project_grader/pgrade grade --project ALG-93`

---

<a id="alg-94-neighbor-joining-upgma-phylogenetics"></a>

## ALG-94 — Neighbor-Joining & UPGMA Phylogenetics

**ID:** `alg_94_neighbor_joining_upgma_phylogenetics` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Reconstruct phylogenetic trees with UPGMA and Saitou-Nei neighbor-joining, including branch lengths and Newick output.

- **Core Concepts:** Distance matrices, ultrametric clustering, additive tree recovery, branch lengths, Newick serialization.
- **Stretch:** Add bootstrap support and a parsimony scoring pass.
- **Architecture:** PhyloTree stores named leaves and internal children with edge lengths; upgma merges closest clusters with weighted-average distances; neighbor_joining computes Q matrices, branch lengths and reduced distance matrices; newick serializes the tree.
- **Starter / Tests / Reference:** [`templates/alg/alg_94_neighbor_joining_upgma_phylogenetics.rs`](../templates/alg/alg_94_neighbor_joining_upgma_phylogenetics.rs) · [`tests/alg/alg_94_neighbor_joining_upgma_phylogenetics.rs`](../tests/alg/alg_94_neighbor_joining_upgma_phylogenetics.rs) · [`solutions/alg/alg_94_neighbor_joining_upgma_phylogenetics.rs`](../solutions/alg/alg_94_neighbor_joining_upgma_phylogenetics.rs)

### Exercises

1. Add Fitch/parsimony and maximum-likelihood phylogenetic methods.
2. Implement bootstrap resampling and consensus tree construction.
3. Add rooted/unrooted tree viewers and distance-matrix validation.
4. Compare NJ and UPGMA on non-ultrametric and additive benchmark trees.

### Progressive Hints

<details><summary>Hint 1</summary>

UPGMA merges the minimum-distance pair with half-distance branches and size-weighted average updates.

</details>
<details><summary>Hint 2</summary>

Neighbor-joining chooses the pair minimizing Q_ij = (n-2)d_ij - r_i - r_j.

</details>
<details><summary>Hint 3</summary>

Branch lengths follow li = d_ij/2 + (r_i - r_j)/(2(n-2)) and lj = d_ij - li.

</details>

### References

- Saitou & Nei, The neighbor-joining method: a new method for reconstructing phylogenetic trees (Molecular Biology and Evolution 1987)
- Sokal & Michener, A statistical method for evaluating systematic relationships (University of Kansas Science Bulletin 1958)
- Felsenstein, Inferring Phylogenies (Sinauer Associates 2004)

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-94 && ./catalogue/project_grader/pgrade grade --project ALG-94`

---

<a id="alg-95-treap-splay-tree-persistent-segment-tree"></a>

## ALG-95 — Treap, Splay Tree & Persistent Segment Tree

**ID:** `alg_95_treap_splay_persistent_segment_tree` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Implement randomized treaps, bottom-up splay trees, and fully persistent segment trees with versioned point updates.

- **Core Concepts:** Treap priorities, split/merge, splay rotations, amortized analysis, persistence, path copying.
- **Stretch:** Add persistent treaps and lazy range reversal in splay trees.
- **Architecture:** Treap uses deterministic splitmix priorities and split/merge; SplayTree performs bottom-up rotations and tracks rotation counts; PersistentSegTree path-copies nodes during updates and queries historical roots without mutation.
- **Starter / Tests / Reference:** [`templates/alg/alg_95_treap_splay_persistent_segment_tree.rs`](../templates/alg/alg_95_treap_splay_persistent_segment_tree.rs) · [`tests/alg/alg_95_treap_splay_persistent_segment_tree.rs`](../tests/alg/alg_95_treap_splay_persistent_segment_tree.rs) · [`solutions/alg/alg_95_treap_splay_persistent_segment_tree.rs`](../solutions/alg/alg_95_treap_splay_persistent_segment_tree.rs)

### Exercises

1. Add treap split by rank and persistent treap versions.
2. Implement splay range reversal with lazy propagation.
3. Compare persistent segment tree with persistent Fenwick trees.
4. Run amortized splay rotation statistics on sequential and random access patterns.

### Progressive Hints

<details><summary>Hint 1</summary>

Treap insert splits by key, merges with the new node and relies on heap priority ordering.

</details>
<details><summary>Hint 2</summary>

Splay zig/zig-zig rotations bring accessed nodes to root; remove joins left and right subtrees.

</details>
<details><summary>Hint 3</summary>

Persistent segment tree updates copy O(log n) nodes and return the new root index.

</details>

### References

- Aragon & Seidel, Randomized search trees (FOCS 1989)
- Sleator & Tarjan, Self-adjusting binary search trees (JACM 1985)
- Driscoll, Sarnak, Sleator & Tarjan, Making data structures persistent (JCSS 1989)

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-95 && ./catalogue/project_grader/pgrade grade --project ALG-95`

---

<a id="alg-96-cdcl-sat-solver-with-watched-literals"></a>

## ALG-96 — CDCL SAT Solver with Watched Literals

**ID:** `alg_96_cdcl_sat_solver_watched_literals` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Solve CNF formulas with two-watched-literal propagation, 1-UIP conflict analysis, clause learning and backjumping.

- **Core Concepts:** Boolean satisfiability, unit propagation, watched literals, implication graph, 1-UIP learning, backjumping.
- **Stretch:** Add VSIDS, restarts, clause database reduction, and DIMACS parsing.
- **Architecture:** Solver stores clauses with watched literals, assignment/level/reason arrays and a trail; propagate scans false-literal watch lists; analyze derives 1-UIP clauses; learned clauses are added and the solver backtracks before asserting them.
- **Starter / Tests / Reference:** [`templates/alg/alg_96_cdcl_sat_solver_watched_literals.rs`](../templates/alg/alg_96_cdcl_sat_solver_watched_literals.rs) · [`tests/alg/alg_96_cdcl_sat_solver_watched_literals.rs`](../tests/alg/alg_96_cdcl_sat_solver_watched_literals.rs) · [`solutions/alg/alg_96_cdcl_sat_solver_watched_literals.rs`](../solutions/alg/alg_96_cdcl_sat_solver_watched_literals.rs)

### Exercises

1. Add VSIDS activity scores and phase saving.
2. Implement clause deletion/LBD metrics and Luby restarts.
3. Add preprocessing (pure literal, failed literal probing).
4. Benchmark on pigeonhole, graph-coloring and random 3-SAT formulas.

### Progressive Hints

<details><summary>Hint 1</summary>

Watch the first two literals of each clause; when one becomes false, find a replacement or propagate/conflict.

</details>
<details><summary>Hint 2</summary>

During conflict analysis, count current-level literals and resolve reasons until exactly one remains (1-UIP).

</details>
<details><summary>Hint 3</summary>

Backtrack to the second-highest level in the learned clause and assert its first literal.

</details>

### References

- Marques-Silva & Sakallah, GRASP: A Search Algorithm for Propositional Satisfiability (IEEE Transactions on Computers 1999)
- Moskewicz et al., Chaff: Engineering an Efficient SAT Solver (DAC 2001)
- Een & Sørensen, An Extensible SAT-solver (MiniSat, SAT 2003)

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-96 && ./catalogue/project_grader/pgrade grade --project ALG-96`

---

<a id="alg-97-buddy-slab-memory-allocators"></a>

## ALG-97 — Buddy & Slab Memory Allocators

**ID:** `alg_97_buddy_slab_allocators` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Implement a power-of-two buddy allocator with splitting/coalescing and a size-class slab allocator with free lists.

- **Core Concepts:** Buddy system, free lists by order, coalescing, slab allocation, size classes, fragmentation metrics.
- **Stretch:** Build a thread-safe slab magazine cache and replay allocation traces.
- **Architecture:** BuddyAllocator keeps free BTreeSets per order, splits larger blocks on allocate and merges buddies on free; SlabAllocator maps sizes to classes, allocates slabs of slots on demand and tracks live allocations with encoded handles.
- **Starter / Tests / Reference:** [`templates/alg/alg_97_buddy_slab_allocators.rs`](../templates/alg/alg_97_buddy_slab_allocators.rs) · [`tests/alg/alg_97_buddy_slab_allocators.rs`](../tests/alg/alg_97_buddy_slab_allocators.rs) · [`solutions/alg/alg_97_buddy_slab_allocators.rs`](../solutions/alg/alg_97_buddy_slab_allocators.rs)

### Exercises

1. Add a thread-safe per-CPU slab cache with magazines.
2. Implement boundary-tag malloc or segregated free lists for comparison.
3. Add fragmentation benchmarks and allocation trace replay.
4. Add guard pages/red zones and leak diagnostics in a test harness.

### Progressive Hints

<details><summary>Hint 1</summary>

Round requests to the next power-of-two order and split a larger free block down to that order.

</details>
<details><summary>Hint 2</summary>

A block and its buddy differ by one bit at the block order; merge when the buddy is free.

</details>
<details><summary>Hint 3</summary>

Slab allocators trade internal fragmentation for O(1) alloc/free using per-class free lists.

</details>

### References

- Knowlton, A Fast Storage Allocator (Communications of the ACM 1965)
- Bonwick, The Slab Allocator: An Object-Caching Kernel Memory Allocator (USENIX ATC 1994)
- Wilson, Johnstone, Neely & Boles, Dynamic Storage Allocation: A Survey and Critical Review (IWMM 1995)

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-97 && ./catalogue/project_grader/pgrade grade --project ALG-97`

---

<a id="alg-98-lru-k-clock-arc-cache-replacement"></a>

## ALG-98 — LRU-K, CLOCK & ARC Cache Replacement

**ID:** `alg_98_lru_k_clock_arc_cache_replacement` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Compare classic and adaptive cache eviction policies: LRU-K, CLOCK second chance and ARC adaptive replacement.

- **Core Concepts:** LRU-K history, CLOCK reference bits, ARC T1/T2/B1/B2, adaptive target p, ghost lists.
- **Stretch:** Implement Belady OPT and replay traces to compare ARC/LRU-K/LIRS hit rates.
- **Architecture:** LruKCache stores k-th access histories and evicts by k-th recency; ClockCache scans slots with reference bits clearing on first pass; ArcCache maintains T1/T2 resident and B1/B2 ghost queues with target p adapted on ghost hits.
- **Starter / Tests / Reference:** [`templates/alg/alg_98_lru_k_clock_arc_cache_replacement.rs`](../templates/alg/alg_98_lru_k_clock_arc_cache_replacement.rs) · [`tests/alg/alg_98_lru_k_clock_arc_cache_replacement.rs`](../tests/alg/alg_98_lru_k_clock_arc_cache_replacement.rs) · [`solutions/alg/alg_98_lru_k_clock_arc_cache_replacement.rs`](../solutions/alg/alg_98_lru_k_clock_arc_cache_replacement.rs)

### Exercises

1. Implement 2Q, S3-FIFO, and LIRS caches for comparison.
2. Replay real block traces and compute hit ratios against Belady OPT.
3. Add per-workload adaptive policies and concurrency-safe caches.
4. Study scan resistance and loop workloads in synthetic traces.

### Progressive Hints

<details><summary>Hint 1</summary>

For LRU-K, eviction priority is the timestamp of the k-th most recent access; pages with fewer accesses have lowest priority.

</details>
<details><summary>Hint 2</summary>

CLOCK clears reference bits during a sweep and evicts the first slot with bit 0.

</details>
<details><summary>Hint 3</summary>

ARC increases p on B1 hits and decreases p on B2 hits before replacing a resident entry.

</details>

### References

- O'Neil, O'Neil & Weikum, The LRU-K Page Replacement Algorithm For Database Disk Buffering (SIGMOD 1993)
- Corbató, A Paging Experiment with the Multics System (MIT Project MAC 1969)
- Megiddo & Modha, ARC: A Self-Tuning, Low Overhead Replacement Cache (FAST 2003)

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-98 && ./catalogue/project_grader/pgrade grade --project ALG-98`

---

<a id="alg-99-lqr-model-predictive-control"></a>

## ALG-99 — LQR & Model Predictive Control

**ID:** `alg_99_lqr_model_predictive_control` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Design discrete-time LQR controllers via Riccati iteration and receding-horizon MPC with unconstrained and box-constrained projected-gradient solvers.

- **Core Concepts:** Discrete Riccati equation, LQR gain, finite horizon MPC, receding horizon, projected gradient, input saturation.
- **Stretch:** Add tracking LQG with Kalman filtering and a sparse QP solver.
- **Architecture:** Matrix helpers support multiplication/inversion; dlqr iterates the discrete Riccati equation and returns P and K; finite_horizon_gain runs backward recursion; mpc_control rolls out a constant finite-horizon gain; mpc_control_constrained optimizes control sequences via adjoint gradients and projection.
- **Starter / Tests / Reference:** [`templates/alg/alg_99_lqr_model_predictive_control.rs`](../templates/alg/alg_99_lqr_model_predictive_control.rs) · [`tests/alg/alg_99_lqr_model_predictive_control.rs`](../tests/alg/alg_99_lqr_model_predictive_control.rs) · [`solutions/alg/alg_99_lqr_model_predictive_control.rs`](../solutions/alg/alg_99_lqr_model_predictive_control.rs)

### Exercises

1. Add linear-quadratic tracking with reference trajectories.
2. Implement sparse/condensed MPC and active-set or interior-point QP solvers.
3. Add Kalman state estimation for output-feedback LQG control.
4. Test robustness under plant-model mismatch and input delays.

### Progressive Hints

<details><summary>Hint 1</summary>

The discrete Riccati iteration is P <- Q + A^T P A - A^T P B (R + B^T P B)^-1 B^T P A.

</details>
<details><summary>Hint 2</summary>

LQR control is u = -K x with K = (R + B^T P B)^-1 B^T P A.

</details>
<details><summary>Hint 3</summary>

Constrained MPC projects updated controls onto [-u_limit, u_limit] after each proximal step.

</details>

### References

- Anderson & Moore, Optimal Control: Linear Quadratic Methods (Prentice Hall 1990)
- Mayne, Rawlings, Rao & Scokaert, Constrained model predictive control: Stability and optimality (Automatica 2000)
- Rawlings, Mayne & Diehl, Model Predictive Control: Theory, Computation, and Design (Nob Hill)

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-99 && ./catalogue/project_grader/pgrade grade --project ALG-99`

---

<a id="alg-100-job-shop-scheduling-with-branch-and-bound"></a>

## ALG-100 — Job-Shop Scheduling with Branch-and-Bound

**ID:** `alg_100_job_shop_scheduling_branch_bound` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Model job-shop instances, verify schedules and find optimal makespans with branch-and-bound over Giffler-Thompson active schedules.

- **Core Concepts:** Job-shop scheduling, disjunctive constraints, Giffler-Thompson active schedules, lower bounds, branch-and-bound.
- **Stretch:** Add shifting-bottleneck heuristic and benchmark FT/LA instances.
- **Architecture:** JobShop stores jobs as ordered (machine,duration) operations with verification and makespan checks; Solver recursively enumerates active schedules from the earliest-completion conflict set and prunes with job/machine remaining-work lower bounds.
- **Starter / Tests / Reference:** [`templates/alg/alg_100_job_shop_scheduling_branch_bound.rs`](../templates/alg/alg_100_job_shop_scheduling_branch_bound.rs) · [`tests/alg/alg_100_job_shop_scheduling_branch_bound.rs`](../tests/alg/alg_100_job_shop_scheduling_branch_bound.rs) · [`solutions/alg/alg_100_job_shop_scheduling_branch_bound.rs`](../solutions/alg/alg_100_job_shop_scheduling_branch_bound.rs)

### Exercises

1. Add shifting bottleneck or tabu search local search for larger instances.
2. Implement an LP/CP-SAT model formulation for comparison.
3. Add job-shop benchmarks (FT06, LA instances) and gap tracking.
4. Introduce release dates, machine availability windows, or setup times.

### Progressive Hints

<details><summary>Hint 1</summary>

A schedule is feasible when job precedences hold and intervals on each machine do not overlap.

</details>
<details><summary>Hint 2</summary>

The Giffler-Thompson conflict set contains available operations on the pivot machine starting before the pivot finishes.

</details>
<details><summary>Hint 3</summary>

Prune a branch when max(job-ready + remaining job work, machine-ready + remaining machine work) is not better than the incumbent.

</details>

### References

- Giffler & Thompson, Algorithms for Solving Production-Scheduling Problems (Operations Research 1960)
- Applegate & Cook, A Computational Study of the Job-Shop Scheduling Problem (ORSA Journal on Computing 1991)
- Pinedo, Scheduling: Theory, Algorithms, and Systems (Springer)

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-100 && ./catalogue/project_grader/pgrade grade --project ALG-100`

---

<a id="alg-101-tarjan-scc-bridges-articulation-points"></a>

## ALG-101 — Tarjan SCC, Bridges & Articulation Points

**ID:** `alg_101_tarjan_scc_bridges_articulation_points` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Compute strongly connected components in directed graphs with Tarjan's lowlink DFS and find bridges and articulation points in undirected graphs.

- **Core Concepts:** Tarjan lowlink, DFS stack, SCC condensation, bridge and articulation-point conditions, parent-edge handling.
- **Stretch:** Emit the condensation DAG and convert the recursive DFS to an explicit stack for very deep graphs.
- **Architecture:** TarjanScc runs one DFS per root over adjacency lists, pushing vertices onto an active stack and popping an SCC whenever low[v] == disc[v]. BridgesAndArticulationPoints performs DFS from each unvisited vertex, skipping the parent edge exactly once; a tree edge is a bridge when low[v] > disc[u], and u is an articulation point when a non-root child satisfies low[v] >= disc[u] or the root has two or more DFS children.
- **Starter / Tests / Reference:** [`templates/alg/alg_101_tarjan_scc_bridges_articulation_points.rs`](../templates/alg/alg_101_tarjan_scc_bridges_articulation_points.rs) · [`tests/alg/alg_101_tarjan_scc_bridges_articulation_points.rs`](../tests/alg/alg_101_tarjan_scc_bridges_articulation_points.rs) · [`solutions/alg/alg_101_tarjan_scc_bridges_articulation_points.rs`](../solutions/alg/alg_101_tarjan_scc_bridges_articulation_points.rs)

### Exercises

1. Return the condensation DAG and topological ordering of its SCCs.
2. Add tests for self-loops, parallel edges, disconnected graphs, and single-vertex graphs.
3. Rewrite both DFS routines iteratively and verify identical output on deep chains.
4. Extend bridge detection to report biconnected components' edge sets.

### Progressive Hints

<details><summary>Hint 1</summary>

Initialize disc and low to discovery index on entry, push the vertex on the SCC stack, and recurse over unvisited neighbors.

</details>
<details><summary>Hint 2</summary>

After visiting a neighbor, low[u] = min(low[u], low[v]); for an already-on-stack neighbor use disc[v] instead.

</details>
<details><summary>Hint 3</summary>

An articulation point is the root with more than one DFS child, or any non-root vertex with a child v where low[v] >= disc[u].

</details>

### References

- R. Tarjan, Depth-First Search and Linear Graph Algorithms (SIAM Journal on Computing, 1972)
- J. Hopcroft & R. Tarjan, Algorithm 447: Efficient Algorithms for Graph Manipulation (Communications of the ACM, 1973)
- T. H. Cormen, C. E. Leiserson, R. L. Rivest & C. Stein, Introduction to Algorithms, Ch. 22 (MIT Press)

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-101 && ./catalogue/project_grader/pgrade grade --project ALG-101`

---
<a id="alg-102-disjoint-set-union-kruskal-prim-msts"></a>

## ALG-102 — Disjoint-Set Union, Kruskal & Prim MSTs

**ID:** `alg_102_kruskal_prim_mst_dsu` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Implement union-find with path compression and union by size, then compute minimum spanning trees with Kruskal's edge-sorting algorithm and Prim's priority-queue expansion.

- **Core Concepts:** Path compression, union by size, connected components, edge sorting, Prim priority queue, MST weight.
- **Stretch:** Support dynamic edge deletions with offline DSU rollback and test on dense graphs.
- **Architecture:** Dsu stores parent and size arrays with find performing path compression and union attaching the smaller tree; components tracks the current component count. Kruskal sorts edges by weight, unions endpoints, and accepts edges whose endpoints were in different components, returning None for disconnected graphs. Prim grows a tree from vertex 0 using a BinaryHeap frontier with stale-edge skipping.
- **Starter / Tests / Reference:** [`templates/alg/alg_102_kruskal_prim_mst_dsu.rs`](../templates/alg/alg_102_kruskal_prim_mst_dsu.rs) · [`tests/alg/alg_102_kruskal_prim_mst_dsu.rs`](../tests/alg/alg_102_kruskal_prim_mst_dsu.rs) · [`solutions/alg/alg_102_kruskal_prim_mst_dsu.rs`](../solutions/alg/alg_102_kruskal_prim_mst_dsu.rs)

### Exercises

1. Implement DSU with union by rank and compare tree heights against union by size.
2. Add a maximum spanning tree mode and test on negative edge weights.
3. Implement Boruvka's MST algorithm and verify matching total weight with Kruskal/Prim.
4. Build a dense-graph benchmark comparing Kruskal's O(E log E) and Prim's O(E log V) behavior.

### Progressive Hints

<details><summary>Hint 1</summary>

Sort Kruskal edges ascending and accept an edge only when find(u) != find(v).

</details>
<details><summary>Hint 2</summary>

In Prim, push (weight, vertex) for edges leaving the growing tree and skip popped entries whose vertex is already visited.

</details>
<details><summary>Hint 3</summary>

Return None when fewer than n-1 edges were accepted or n == 0.

</details>

### References

- J. B. Kruskal, On the Shortest Spanning Subtree of a Graph and the Traveling Salesman Problem (Proceedings of the AMS, 1956)
- R. C. Prim, Shortest Connection Networks and Some Generalizations (Bell System Technical Journal, 1957)
- R. E. Tarjan, Efficiency of a Good But Not Linear Set Union Algorithm (Journal of the ACM, 1975)

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-102 && ./catalogue/project_grader/pgrade grade --project ALG-102`

---
<a id="alg-103-bellman-ford-floyd-warshall-negative-cycles"></a>

## ALG-103 — Bellman-Ford & Floyd-Warshall Negative Cycles

**ID:** `alg_103_bellman_ford_floyd_warshall_negative_cycles` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Find single-source shortest paths with negative-cycle detection using Bellman-Ford, and all-pairs shortest paths with negative-cycle flags using Floyd-Warshall.

- **Core Concepts:** Edge relaxation, negative cycles, reachability, INF handling, all-pairs DP, path reconstruction.
- **Stretch:** Reconstruct paths, use checked arithmetic for negative weights, and compare against Johnson's reweighting.
- **Architecture:** BellmanFord returns None when any vertex reachable from the source relaxes on the V-th pass; distances use i64 INF with guarded additions. FloydWarshall fills a distance matrix from edges (diagonal 0), minimizes through intermediate vertices k, and returns (dist, has_negative_cycle) where a negative diagonal entry signals a negative cycle.
- **Starter / Tests / Reference:** [`templates/alg/alg_103_bellman_ford_floyd_warshall_negative_cycles.rs`](../templates/alg/alg_103_bellman_ford_floyd_warshall_negative_cycles.rs) · [`tests/alg/alg_103_bellman_ford_floyd_warshall_negative_cycles.rs`](../tests/alg/alg_103_bellman_ford_floyd_warshall_negative_cycles.rs) · [`solutions/alg/alg_103_bellman_ford_floyd_warshall_negative_cycles.rs`](../solutions/alg/alg_103_bellman_ford_floyd_warshall_negative_cycles.rs)

### Exercises

1. Reconstruct a shortest path and verify its weight equals the returned distance.
2. Add Johnson's algorithm using Bellman-Ford potentials plus Dijkstra.
3. Test unreachable vertices, zero-weight cycles, and negative self-loops.
4. Compare O(VE) Bellman-Ford against SPFA on random graphs and adversarial cases.

### Progressive Hints

<details><summary>Hint 1</summary>

Run V-1 relaxation passes over all edges; one more pass returning true means a reachable negative cycle.

</details>
<details><summary>Hint 2</summary>

Guard relaxations with dist[u] != INF to avoid overflow.

</details>
<details><summary>Hint 3</summary>

In Floyd-Warshall, diagonal starts at 0 and edge entries take the minimum when parallel edges exist.

</details>

### References

- R. Bellman, On a Routing Problem (Quarterly of Applied Mathematics, 1958)
- R. W. Floyd, Algorithm 97: Shortest Path (Communications of the ACM, 1962)
- D. B. Johnson, Efficient Algorithms for Shortest Paths in Sparse Networks (Journal of the ACM, 1977)

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-103 && ./catalogue/project_grader/pgrade grade --project ALG-103`

---
<a id="alg-104-2-sat-via-implication-graph-sccs"></a>

## ALG-104 — 2-SAT via Implication Graph & SCCs

**ID:** `alg_104_two_sat_implication_graph_scc` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Solve 2-CNF satisfiability by building the implication graph, running SCC decomposition, detecting contradictions, and extracting a satisfying assignment.

- **Core Concepts:** 2-CNF clauses, implication graph, contrapositive edges, Kosaraju SCCs, topological order, assignment extraction.
- **Stretch:** Validate assignments against clauses and support incremental clause addition with rollback.
- **Architecture:** solve_2sat maps variable v to literal indices 2*v (false) and 2*v+1 (true) and adds edges not-a->b and not-b->a for each clause (a or b). Kosaraju computes finishing order and SCC ids on the reversed graph; if a variable and its negation share an SCC it returns None, otherwise the assignment chooses truth from SCC ordering. satisfies checks each clause against the assignment.
- **Starter / Tests / Reference:** [`templates/alg/alg_104_two_sat_implication_graph_scc.rs`](../templates/alg/alg_104_two_sat_implication_graph_scc.rs) · [`tests/alg/alg_104_two_sat_implication_graph_scc.rs`](../tests/alg/alg_104_two_sat_implication_graph_scc.rs) · [`solutions/alg/alg_104_two_sat_implication_graph_scc.rs`](../solutions/alg/alg_104_two_sat_implication_graph_scc.rs)

### Exercises

1. Reconstruct an assignment satisfying a random satisfiable formula and test it with satisfies.
2. Implement Tarjan SCCs as an alternative to Kosaraju and verify the same satisfiability results.
3. Add unit clauses, duplicate literals, and tautologies.
4. Model a small graph-coloring or scheduling problem as 2-SAT.

### Progressive Hints

<details><summary>Hint 1</summary>

Handle signed literals with i32: abs()-1 is the variable and sign selects the polarity.

</details>
<details><summary>Hint 2</summary>

Run first DFS on the graph to get finishing order, then DFS on the reversed graph in reverse finishing order.

</details>
<details><summary>Hint 3</summary>

If comp[2v] == comp[2v+1] the formula is unsatisfiable; otherwise choose truth based on SCC order.

</details>

### References

- B. Aspvall, M. F. Plass & R. E. Tarjan, A Linear-Time Algorithm for Testing the Truth of Certain Quantified Boolean Formulas (Information Processing Letters, 1979)
- M. R. Garey & D. S. Johnson, Computers and Intractability: A Guide to the Theory of NP-Completeness (W. H. Freeman, 1979)
- R. Tarjan, Depth-First Search and Linear Graph Algorithms (SIAM Journal on Computing, 1972)

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-104 && ./catalogue/project_grader/pgrade grade --project ALG-104`

---
<a id="alg-105-kmp-z-algorithm-rabin-karp-search"></a>

## ALG-105 — KMP, Z-Algorithm & Rabin-Karp Search

**ID:** `alg_105_kmp_z_rabin_karp_string_search` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Implement linear-time pattern matching with the KMP prefix function, the Z-algorithm, and rolling-hash Rabin-Karp, reporting all match positions.

- **Core Concepts:** Prefix function, failure links, Z-box, rolling hash, collision verification, byte slicing.
- **Stretch:** Add Aho-Corasick multi-pattern matching and double hashing for collision-resistant Rabin-Karp.
- **Architecture:** kmp_prefix computes the longest proper border for each prefix; kmp_search scans text while falling back via the prefix table on mismatch. z_function maintains a Z-box [l, r] to copy values and extend matches; rabin_karp_search computes a polynomial rolling hash over bytes and verifies each hash hit with a direct slice comparison.
- **Starter / Tests / Reference:** [`templates/alg/alg_105_kmp_z_rabin_karp_string_search.rs`](../templates/alg/alg_105_kmp_z_rabin_karp_string_search.rs) · [`tests/alg/alg_105_kmp_z_rabin_karp_string_search.rs`](../tests/alg/alg_105_kmp_z_rabin_karp_string_search.rs) · [`solutions/alg/alg_105_kmp_z_rabin_karp_string_search.rs`](../solutions/alg/alg_105_kmp_z_rabin_karp_string_search.rs)

### Exercises

1. Compare match results across all three algorithms on random and repetitive strings.
2. Test empty patterns, patterns longer than text, overlapping matches, and UTF-8 byte boundaries.
3. Add Aho-Corasick for simultaneous matching of a dictionary of patterns.
4. Benchmark pathological patterns such as 'aaaa...ab' to demonstrate linear behavior.

### Progressive Hints

<details><summary>Hint 1</summary>

In KMP, set j = prefix[j-1] while j > 0 and bytes differ, then increment on match and report at j == pattern.len().

</details>
<details><summary>Hint 2</summary>

For the Z-algorithm, copy min(r - i + 1, z[i - l]) inside the current box before extending.

</details>
<details><summary>Hint 3</summary>

Rabin-Karp hashes use wrapping arithmetic and always verify candidate matches byte by byte.

</details>

### References

- D. E. Knuth, J. H. Morris & V. R. Pratt, Fast Pattern Matching in Strings (SIAM Journal on Computing, 1977)
- R. M. Karp & M. O. Rabin, Efficient Randomized Pattern-Matching Algorithms (IBM Journal of Research and Development, 1987)
- D. Gusfield, Algorithms on Strings, Trees, and Sequences (Cambridge University Press, 1997)

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-105 && ./catalogue/project_grader/pgrade grade --project ALG-105`

---
<a id="alg-106-b-tree-page-index-range-scans"></a>

## ALG-106 — B+ Tree Page Index & Range Scans

**ID:** `alg_106_b_plus_tree_page_index` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Implement a configurable-order B+ tree with sorted linked leaf pages for range scans, recursive internal splits, root splits, and point lookups.

- **Core Concepts:** B+ tree leaves, separator keys, node splits, linked leaf traversal, tree height, range queries.
- **Stretch:** Add delete with borrow/merge underflow handling and page serialization to bytes.
- **Architecture:** BPlusTree stores internal and leaf nodes in a Vec arena; internal nodes hold sorted keys and child indices, while leaves hold sorted key-value pairs plus a next pointer. Point lookup descends via partition_point; insertion splits overfull leaves and propagates a promoted separator upward recursively, creating a new root when the old root splits. range finds the leaf for start and walks next pointers to the end bound.
- **Starter / Tests / Reference:** [`templates/alg/alg_106_b_plus_tree_page_index.rs`](../templates/alg/alg_106_b_plus_tree_page_index.rs) · [`tests/alg/alg_106_b_plus_tree_page_index.rs`](../tests/alg/alg_106_b_plus_tree_page_index.rs) · [`solutions/alg/alg_106_b_plus_tree_page_index.rs`](../solutions/alg/alg_106_b_plus_tree_page_index.rs)

### Exercises

1. Implement deletion with borrowing from a sibling and merging underfull nodes.
2. Compare page counts and height against a sorted Vec on random insert workloads.
3. Add range-scan iterators that do not allocate a Vec.
4. Serialize pages to byte buffers and test rebuilding from serialized pages.

### Progressive Hints

<details><summary>Hint 1</summary>

Separator keys in internal nodes represent the minimum key of the right child; use partition_point to pick the child.

</details>
<details><summary>Hint 2</summary>

Split an overfull leaf at half its entries and return (separator, new_leaf_index); internal splits do the same.

</details>
<details><summary>Hint 3</summary>

For range scans, follow next indices from the starting leaf collecting pairs while key <= end.

</details>

### References

- R. Bayer & E. McCreight, Organization and Maintenance of Large Ordered Indexes (Acta Informatica, 1972)
- D. Comer, The Ubiquitous B-Tree (ACM Computing Surveys, 1979)
- G. Graefe, Modern B-Tree Techniques (Foundations and Trends in Databases, 2011)

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-106 && ./catalogue/project_grader/pgrade grade --project ALG-106`

---
<a id="alg-107-lsm-tree-engine-with-wal-compaction"></a>

## ALG-107 — LSM-Tree Engine with WAL & Compaction

**ID:** `alg_107_lsm_tree_engine_wal_compaction` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Build a log-structured merge tree with a mutable memtable, sorted string tables, bloom filters, tombstones, and compaction.

- **Core Concepts:** Memtable, SSTable, bloom filter, write-ahead log, tombstones, compaction, newest-wins reads.
- **Stretch:** Add WAL replay on restart, leveled compaction, and block-level checksums.
- **Architecture:** LsmEngine buffers puts/deletes in a BTreeMap memtable plus a WAL Vector; when the memtable reaches its limit it flushes to an SsTable with a BloomFilter. Reads probe the memtable then SSTables from newest to oldest, using bloom filters to skip tables and honoring Option<i64> tombstones. Compaction merges runs into a new SsTable keeping the latest value per key.
- **Starter / Tests / Reference:** [`templates/alg/alg_107_lsm_tree_engine_wal_compaction.rs`](../templates/alg/alg_107_lsm_tree_engine_wal_compaction.rs) · [`tests/alg/alg_107_lsm_tree_engine_wal_compaction.rs`](../tests/alg/alg_107_lsm_tree_engine_wal_compaction.rs) · [`solutions/alg/alg_107_lsm_tree_engine_wal_compaction.rs`](../solutions/alg/alg_107_lsm_tree_engine_wal_compaction.rs)

### Exercises

1. Add write-ahead log persistence and recovery tests that replay only unflushed operations.
2. Implement leveled compaction and compare read/write amplification against size-tiered compaction.
3. Fuzz the Bloom filter false-positive rate against theory for various bits-per-key settings.
4. Add merged range scans over memtable and SSTable iterators.

### Progressive Hints

<details><summary>Hint 1</summary>

Search the memtable first, then SSTables in reverse creation order; the first key found wins even if its value is a deletion tombstone.

</details>
<details><summary>Hint 2</summary>

BloomFilter uses k hashes derived from one 64-bit mix and checks bit positions in a bit vector.

</details>
<details><summary>Hint 3</summary>

Compaction merges sorted entries from oldest to newest so newer values overwrite older ones.

</details>

### References

- P. O'Neil, E. Cheng, D. Gawlick & E. O'Neil, The Log-Structured Merge-Tree (Acta Informatica, 1996)
- B. H. Bloom, Space/Time Trade-offs in Hash Coding with Allowable Errors (Communications of the ACM, 1970)
- F. Chang et al., Bigtable: A Distributed Storage System for Structured Data (OSDI, 2006)

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-107 && ./catalogue/project_grader/pgrade grade --project ALG-107`

---
<a id="alg-108-aries-write-ahead-log-crash-recovery"></a>

## ALG-108 — ARIES Write-Ahead-Log Crash Recovery

**ID:** `alg_108_aries_wal_recovery` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Simulate ARIES-style analysis, redo, and undo over a write-ahead log with page LSNs, committed and loser transactions, and compensation log records.

- **Core Concepts:** Write-ahead logging, page LSN, redo, undo chains, loser transactions, compensation log records (CLRs).
- **Stretch:** Add fuzzy checkpoints with dirty-page and transaction tables and crash-during-recovery tests.
- **Architecture:** recover scans the log to identify committed transactions and losers, redoes updates whose page_lsn is behind the log record (including CLRs), then undoes loser records in reverse LSN order, appending CLRs whose undo_next chains skip already-undone updates. simulate builds pages from initial values, appends updates/commits, flushes some pages, and returns resulting pages, log, and committed transaction ids.
- **Starter / Tests / Reference:** [`templates/alg/alg_108_aries_wal_recovery.rs`](../templates/alg/alg_108_aries_wal_recovery.rs) · [`tests/alg/alg_108_aries_wal_recovery.rs`](../tests/alg/alg_108_aries_wal_recovery.rs) · [`solutions/alg/alg_108_aries_wal_recovery.rs`](../solutions/alg/alg_108_aries_wal_recovery.rs)

### Exercises

1. Add checkpoint records and skip log scanning before the checkpoint's dirty-page table.
2. Simulate a crash during undo and verify recovery is idempotent.
3. Model page writes as byte buffers and validate torn-write detection with checksums.
4. Generate random workloads and compare recovered state against a crash-free oracle.

### Progressive Hints

<details><summary>Hint 1</summary>

A transaction is a loser if it has Begin/Update records but no Commit/End in the log.

</details>
<details><summary>Hint 2</summary>

Redo repeats history: apply an update when the page's stored page_lsn is less than the record's LSN.

</details>
<details><summary>Hint 3</summary>

Undo loser updates from highest LSN down; when writing a CLR set undo_next to the previous update LSN of that transaction.

</details>

### References

- C. Mohan, D. Haderle, B. Lindsay, H. Pirahesh & P. Schwarz, ARIES: A Transaction Recovery Method Supporting Fine-Granularity Locking and Partial Rollbacks (ACM TODS, 1992)
- J. Gray & A. Reuter, Transaction Processing: Concepts and Techniques (Morgan Kaufmann, 1993)
- P. A. Bernstein, V. Hadzilacos & N. Goodman, Concurrency Control and Recovery in Database Systems (Addison-Wesley, 1987)

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-108 && ./catalogue/project_grader/pgrade grade --project ALG-108`

---
<a id="alg-109-mvcc-snapshot-isolation-serializability"></a>

## ALG-109 — MVCC Snapshot Isolation & Serializability

**ID:** `alg_109_mvcc_serializable_transactions` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Implement a multi-version key-value store with snapshot reads, optimistic write-conflict checks, read-set validation, and commit-time serializability checks.

- **Core Concepts:** Multi-version concurrency control, snapshot isolation, write-write conflicts, read sets, serializable validation, version chains.
- **Stretch:** Add write-skew detection via read-set validation and vacuum old versions below the oldest active snapshot.
- **Architecture:** SerializableMvcc stores per-key version chains tagged with commit sequence numbers and keeps active transactions with begin sequence, write sets, and read sets. Reads return the latest version <= the transaction snapshot; writes buffer in the transaction; commit validates read and write sets against newer commits before appending versions.
- **Starter / Tests / Reference:** [`templates/alg/alg_109_mvcc_serializable_transactions.rs`](../templates/alg/alg_109_mvcc_serializable_transactions.rs) · [`tests/alg/alg_109_mvcc_serializable_transactions.rs`](../tests/alg/alg_109_mvcc_serializable_transactions.rs) · [`solutions/alg/alg_109_mvcc_serializable_transactions.rs`](../solutions/alg/alg_109_mvcc_serializable_transactions.rs)

### Exercises

1. Construct a write-skew schedule and show snapshot isolation allows it while serializable validation rejects it.
2. Add garbage collection that removes versions older than the oldest active snapshot.
3. Run deterministic interleavings of concurrent transactions and compare outcomes with a serial oracle.
4. Add range scans over a snapshot-consistent BTreeMap view.

### Progressive Hints

<details><summary>Hint 1</summary>

Each version is (commit_seq, value); a snapshot reads the newest version with commit_seq <= tx snapshot.

</details>
<details><summary>Hint 2</summary>

Write-write conflict: another transaction committed a version of the key after this transaction's snapshot.

</details>
<details><summary>Hint 3</summary>

For serializability, also validate the read set: fail if a key read at the snapshot now has a newer committed version.

</details>

### References

- H. Berenson, P. Bernstein, J. Gray, J. Melton, E. O'Neil & P. O'Neil, A Critique of ANSI SQL Isolation Levels (SIGMOD, 1995)
- M. J. Cahill, U. Röhm & A. D. Fekete, Serializable Isolation for Snapshot Databases (SIGMOD, 2008)
- P. A. Bernstein, V. Hadzilacos & N. Goodman, Concurrency Control and Recovery in Database Systems (Addison-Wesley, 1987)

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-109 && ./catalogue/project_grader/pgrade grade --project ALG-109`

---
<a id="alg-110-state-based-crdts-counters-lww-or-set"></a>

## ALG-110 — State-Based CRDTs: Counters, LWW & OR-Set

**ID:** `alg_110_crdts_counters_lww_orset` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Implement state-based CRDTs — G-Counter, PN-Counter, LWW-Register, and OR-Set — with deterministic merge operations that converge under arbitrary message reordering.

- **Core Concepts:** Join-semilattice, per-replica counters, last-writer-wins timestamps, add-wins observed-remove set, merge laws.
- **Stretch:** Add a causal-context/dotted version-vector CRDT and property-test convergence under random merges.
- **Architecture:** GCounter tracks per-replica counts and merges by component-wise max. PnCounter combines positive and negative GCounters for signed totals. LwwRegister compares (ts, replica) lexicographically on merge. OrSet tracks unique add tags and tombstones, merging by set union/intersection so observed removals win only for the elements and tags they observed.
- **Starter / Tests / Reference:** [`templates/alg/alg_110_crdts_counters_lww_orset.rs`](../templates/alg/alg_110_crdts_counters_lww_orset.rs) · [`tests/alg/alg_110_crdts_counters_lww_orset.rs`](../tests/alg/alg_110_crdts_counters_lww_orset.rs) · [`solutions/alg/alg_110_crdts_counters_lww_orset.rs`](../solutions/alg/alg_110_crdts_counters_lww_orset.rs)

### Exercises

1. Write property-style tests that randomize merge order and check all replicas converge.
2. Add PN-Counter decrements and verify merge across three replicas.
3. Implement delta-state CRDT variants and compare payload sizes.
4. Add remove-wins set semantics and document the semantic difference.

### Progressive Hints

<details><summary>Hint 1</summary>

Merge for any state-based CRDT must be idempotent, commutative, and associative — usually set union or component-wise max.

</details>
<details><summary>Hint 2</summary>

LWW-Register needs a total tie-breaker such as replica name when timestamps are equal.

</details>
<details><summary>Hint 3</summary>

OR-Set members remain present while at least one of their add tags is not in the tombstone set.

</details>

### References

- M. Shapiro, N. Preguiça, C. Baquero & M. Zawirski, Conflict-Free Replicated Data Types (SSS, 2011)
- M. Shapiro, N. Preguiça, C. Baquero & M. Zawirski, A Comprehensive Study of Convergent and Commutative Replicated Data Types (INRIA TR 7506, 2011)
- P. R. Johnson & R. Thomas, The Maintenance of Duplicate Databases (RFC 677, IETF, 1975)

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-110 && ./catalogue/project_grader/pgrade grade --project ALG-110`

---
<a id="alg-111-vector-clocks-causal-broadcast"></a>

## ALG-111 — Vector Clocks & Causal Broadcast

**ID:** `alg_111_vector_clocks_causal_broadcast` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Track logical time with vector clocks, compare events for happened-before and concurrency, and deliver messages in a causal broadcast simulation with deferred buffering.

- **Core Concepts:** Vector clocks, happens-before partial order, concurrency detection, causal ordering, pending buffers.
- **Stretch:** Add compact version vectors, causal stability estimation, and dynamic process membership.
- **Architecture:** VectorClock stores one u64 per process with tick incrementing a slot, merge taking component-wise max, happens_before requiring <= on all and < on at least one, and concurrent meaning neither direction holds. CausalBroadcast holds per-receiver delivered clocks and pending queues; undeliverable messages are buffered until dependencies arrive, and topological_sort_causal orders events by vector-clock dominance.
- **Starter / Tests / Reference:** [`templates/alg/alg_111_vector_clocks_causal_broadcast.rs`](../templates/alg/alg_111_vector_clocks_causal_broadcast.rs) · [`tests/alg/alg_111_vector_clocks_causal_broadcast.rs`](../tests/alg/alg_111_vector_clocks_causal_broadcast.rs) · [`solutions/alg/alg_111_vector_clocks_causal_broadcast.rs`](../solutions/alg/alg_111_vector_clocks_causal_broadcast.rs)

### Exercises

1. Simulate three processes broadcasting with random delays and verify deliveries preserve causality.
2. Detect concurrent updates in a replicated register and demonstrate merge-order independence.
3. Implement causal stability detection from acknowledgments and garbage-collect clock entries.
4. Compare vector clocks with Lamport timestamps on concurrent events.

### Progressive Hints

<details><summary>Hint 1</summary>

A happens-before B iff every component of A <= B and at least one component is strictly smaller.

</details>
<details><summary>Hint 2</summary>

For causal broadcast, a message from p with clock c can be delivered at q when c[p] == delivered[q][p] + 1 and c[k] <= delivered[q][k] for k != p.

</details>
<details><summary>Hint 3</summary>

On delivery, update the local clock with component-wise max and drain any pending messages that became deliverable.

</details>

### References

- L. Lamport, Time, Clocks, and the Ordering of Events in a Distributed System (Communications of the ACM, 1978)
- C. J. Fidge, Timestamps in Message-Passing Systems That Preserve the Partial Ordering (Australian Computer Science Communications, 1988)
- F. Mattern, Virtual Time and Global States of Distributed Systems (Parallel and Distributed Algorithms, 1989)

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-111 && ./catalogue/project_grader/pgrade grade --project ALG-111`

---
<a id="alg-112-chandy-lamport-distributed-snapshot"></a>

## ALG-112 — Chandy-Lamport Distributed Snapshot

**ID:** `alg_112_chandy_lamport_distributed_snapshot` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Simulate a FIFO-channel distributed system and capture a consistent global snapshot with the Chandy-Lamport marker algorithm.

- **Core Concepts:** Global states, consistent cuts, marker messages, FIFO channel recording, in-transit messages, snapshot completion.
- **Stretch:** Model asynchronous delays, process failures, and verify snapshot consistency against invariants.
- **Architecture:** SnapshotSim maintains per-process state values, FIFO channels, recorded per-channel message logs, and snapshot state. initiate_snapshot marks the initiator's local state and sends Marker events on outgoing channels; on receiving the first marker a process records local state, marks the incoming channel empty, and sends markers out; subsequent markers close that channel's recording.
- **Starter / Tests / Reference:** [`templates/alg/alg_112_chandy_lamport_distributed_snapshot.rs`](../templates/alg/alg_112_chandy_lamport_distributed_snapshot.rs) · [`tests/alg/alg_112_chandy_lamport_distributed_snapshot.rs`](../tests/alg/alg_112_chandy_lamport_distributed_snapshot.rs) · [`solutions/alg/alg_112_chandy_lamport_distributed_snapshot.rs`](../solutions/alg/alg_112_chandy_lamport_distributed_snapshot.rs)

### Exercises

1. Verify the recorded global state equals a valid cut for simple message schedules.
2. Add channel message IDs and assert each message appears either in the snapshot or after the cut.
3. Simulate multiple concurrent snapshots and compare results.
4. Add process failure during snapshot and discuss why the algorithm assumes reliable FIFO channels.

### Progressive Hints

<details><summary>Hint 1</summary>

A process records its local state on its first marker (or at initiation), then records messages arriving on every other incoming channel until that channel's marker arrives.

</details>
<details><summary>Hint 2</summary>

Channels must be FIFO so markers bound exactly the in-transit messages.

</details>
<details><summary>Hint 3</summary>

The snapshot is complete when every process has recorded state and every channel has both a marker and recorded messages.

</details>

### References

- K. M. Chandy & L. Lamport, Distributed Snapshots: Determining Global States of Distributed Systems (ACM TOCS, 1985)
- L. Lamport, Time, Clocks, and the Ordering of Events in a Distributed System (Communications of the ACM, 1978)
- A. Kshemkalyani & M. Singhal, Distributed Computing: Principles, Algorithms, and Systems (Cambridge University Press, 2008)

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-112 && ./catalogue/project_grader/pgrade grade --project ALG-112`

---
<a id="alg-113-two-phase-commit-saga-coordinator"></a>

## ALG-113 — Two-Phase Commit & Saga Coordinator

**ID:** `alg_113_two_phase_commit_saga_coordinator` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Simulate a two-phase commit coordinator collecting participant votes and deciding commit/abort, and a saga coordinator executing compensating actions on failure.

- **Core Concepts:** 2PC prepare/commit phases, atomic commit, participant states, saga compensation, failure recovery.
- **Stretch:** Add coordinator crash recovery via a durable decision log and timeout-induced aborts.
- **Architecture:** TwoPhaseCommit drives participants through Prepare, Vote, and Commit/Abort events; run collects votes and only commits when every participant votes yes, leaving all participants uniformly committed or aborted. SagaStep holds forward and compensating actions; run_saga executes steps in order and, on the first failing step, runs compensations for completed steps in reverse order.
- **Starter / Tests / Reference:** [`templates/alg/alg_113_two_phase_commit_saga_coordinator.rs`](../templates/alg/alg_113_two_phase_commit_saga_coordinator.rs) · [`tests/alg/alg_113_two_phase_commit_saga_coordinator.rs`](../tests/alg/alg_113_two_phase_commit_saga_coordinator.rs) · [`solutions/alg/alg_113_two_phase_commit_saga_coordinator.rs`](../solutions/alg/alg_113_two_phase_commit_saga_coordinator.rs)

### Exercises

1. Add durability: log coordinator decisions and recover after a crash between phases.
2. Implement three-phase commit and compare blocking behavior under participant failure.
3. Model sagas with parallel branches and idempotent compensations.
4. Test empty step lists and failures on the first, middle, and last steps.

### Progressive Hints

<details><summary>Hint 1</summary>

Phase 1 asks every participant to prepare and collects boolean votes; a single no forces a global abort.

</details>
<details><summary>Hint 2</summary>

In 2PC the coordinator's decision must be identical for all participants even if votes differ.

</details>
<details><summary>Hint 3</summary>

Saga compensation runs in reverse order only for steps that already succeeded.

</details>

### References

- J. N. Gray, Notes on Data Base Operating Systems (Operating Systems: An Advanced Course, 1978)
- H. Garcia-Molina & K. Salem, Sagas (SIGMOD, 1987)
- P. A. Bernstein, V. Hadzilacos & N. Goodman, Concurrency Control and Recovery in Database Systems (Addison-Wesley, 1987)

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-113 && ./catalogue/project_grader/pgrade grade --project ALG-113`

---
<a id="alg-114-rv32i-risc-v-instruction-set-emulator"></a>

## ALG-114 — RV32I RISC-V Instruction-Set Emulator

**ID:** `alg_114_riscv_rv32i_emulator` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Fetch, decode, and execute RV32I instructions — arithmetic, branches, jumps, loads, and stores — with little-endian memory and register x0 hardwired to zero.

- **Core Concepts:** RISC-V RV32I encoding, immediate sign extension, PC-relative branches, load/store, ECALL halt.
- **Stretch:** Support the M extension (multiply/divide), compressed RVC instructions, and run a small assembled program.
- **Architecture:** Rv32i holds 32 registers, a PC, and byte-addressable memory. step fetches the instruction at PC, decodes opcode/funct3/funct7/rd/rs1/rs2 fields, sign-extends I/S/B/J immediates, executes the operation against registers and memory, enforces x0 == 0, and advances or redirects PC. Loads and stores access little-endian 32-bit words; unsupported encodings return errors.
- **Starter / Tests / Reference:** [`templates/alg/alg_114_riscv_rv32i_emulator.rs`](../templates/alg/alg_114_riscv_rv32i_emulator.rs) · [`tests/alg/alg_114_riscv_rv32i_emulator.rs`](../tests/alg/alg_114_riscv_rv32i_emulator.rs) · [`solutions/alg/alg_114_riscv_rv32i_emulator.rs`](../solutions/alg/alg_114_riscv_rv32i_emulator.rs)

### Exercises

1. Assemble and run a loop computing factorial and a recursive Fibonacci routine.
2. Add the RV32M multiply/divide extension and test edge cases.
3. Add disassembly output for each executed instruction.
4. Compare against RISC-V spec test vectors or an existing emulator.

### Progressive Hints

<details><summary>Hint 1</summary>

Extract fields: opcode = insn & 0x7f, rd = (insn >> 7) & 31, funct3 = (insn >> 12) & 7, rs1 = (insn >> 15) & 31.

</details>
<details><summary>Hint 2</summary>

I-immediate is a sign-extended arithmetic shift right by 20; B/J immediates require re-assembling scattered bit fields.

</details>
<details><summary>Hint 3</summary>

Write x0 through a helper that ignores writes so register 0 always stays zero.

</details>

### References

- A. Waterman & K. Asanović (eds.), The RISC-V Instruction Set Manual, Volume I: Unprivileged ISA (RISC-V International)
- D. A. Patterson & J. L. Hennessy, Computer Organization and Design RISC-V Edition (Morgan Kaufmann, 2017)
- RISC-V International, ISA Specifications and Opcode Tables (riscv.org/technical/specifications)

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-114 && ./catalogue/project_grader/pgrade grade --project ALG-114`

---
<a id="alg-115-elf64-parser-static-relocation-linker"></a>

## ALG-115 — ELF64 Parser & Static Relocation Linker

**ID:** `alg_115_elf64_parser_relocation_linker` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Parse ELF64 headers, program headers, and section headers safely, then resolve symbols and apply relocations to produce a linked static image.

- **Core Concepts:** ELF64 layout, bounds-checked parsing, program/section headers, symbol tables, relocations, linker sections.
- **Stretch:** Parse symbol tables and section-name strings, support static archives, and emit a loadable ELF.
- **Architecture:** parse_elf64 validates magic, class, endianness, and table bounds before decoding header, program, and section headers from raw bytes. link_objects lays out object sections starting at a base address, builds a global symbol table, checks duplicate definitions, and applies Abs64/PcRel32 relocations against resolved symbol addresses, returning a LinkedImage.
- **Starter / Tests / Reference:** [`templates/alg/alg_115_elf64_parser_relocation_linker.rs`](../templates/alg/alg_115_elf64_parser_relocation_linker.rs) · [`tests/alg/alg_115_elf64_parser_relocation_linker.rs`](../tests/alg/alg_115_elf64_parser_relocation_linker.rs) · [`solutions/alg/alg_115_elf64_parser_relocation_linker.rs`](../solutions/alg/alg_115_elf64_parser_relocation_linker.rs)

### Exercises

1. Add symbol-table and string-table parsing and report unresolved symbols.
2. Fuzz malformed ELF headers and assert no panics occur.
3. Support section merging and link real object files produced by as/ld -r.
4. Implement weak symbols and local-versus-global binding precedence.

### Progressive Hints

<details><summary>Hint 1</summary>

Validate every offset + count * entry_size against the byte slice length before reading table entries.

</details>
<details><summary>Hint 2</summary>

Use little-endian readers and reject non-ELF64 or big-endian files with descriptive errors.

</details>
<details><summary>Hint 3</summary>

For PcRel32 relocations, patched value = symbol_addr + addend - relocation_address.

</details>

### References

- System V Application Binary Interface — ELF64 Specification (Tool Interface Standard)
- J. R. Levine, Linkers and Loaders (Morgan Kaufmann, 1999)
- W. R. Stevens & S. A. Rago, Advanced Programming in the UNIX Environment (Addison-Wesley)

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-115 && ./catalogue/project_grader/pgrade grade --project ALG-115`

---
<a id="alg-116-set-associative-cache-hierarchy-simulator"></a>

## ALG-116 — Set-Associative Cache Hierarchy Simulator

**ID:** `alg_116_cache_hierarchy_simulator` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Simulate set-associative caches with LRU replacement, hit/miss accounting, and a two-level hierarchy with AMAT computation.

- **Core Concepts:** Set indexing, tag matching, associativity, LRU replacement, hit rate, average memory access time (AMAT).
- **Stretch:** Add write-back dirty bits, inclusive/exclusive policies, and victim caches.
- **Architecture:** CacheLevel splits addresses into tag, set index, and offset based on its config, maintains lines per set, and updates LRU timestamps on access. CacheHierarchy accesses L1 first, consults L2 on miss, updates per-level hit/miss counters, and computes AMAT from hit rates and configured latencies; access_many returns total accesses for throughput loops.
- **Starter / Tests / Reference:** [`templates/alg/alg_116_cache_hierarchy_simulator.rs`](../templates/alg/alg_116_cache_hierarchy_simulator.rs) · [`tests/alg/alg_116_cache_hierarchy_simulator.rs`](../tests/alg/alg_116_cache_hierarchy_simulator.rs) · [`solutions/alg/alg_116_cache_hierarchy_simulator.rs`](../solutions/alg/alg_116_cache_hierarchy_simulator.rs)

### Exercises

1. Compare LRU, random, and FIFO replacement hit rates on loop and stride traces.
2. Add write-back and write-allocate policies with dirty eviction tracking.
3. Simulate inclusive versus exclusive L1/L2 hierarchies on a matrix-multiply trace.
4. Validate cache capacity and address mapping invariants with property tests.

### Progressive Hints

<details><summary>Hint 1</summary>

Compute index bits = log2(sets), offset bits = log2(line_size), and tag = addr >> (index_bits + offset_bits).

</details>
<details><summary>Hint 2</summary>

For LRU, store a last-used timestamp per line and evict the smallest timestamp on a miss.

</details>
<details><summary>Hint 3</summary>

AMAT = L1 hit_latency + L1_miss_rate * (L2 hit_latency + L2_miss_rate * L2 miss_latency).

</details>

### References

- A. J. Smith, Cache Memories (ACM Computing Surveys, 1982)
- J. L. Hennessy & D. A. Patterson, Computer Architecture: A Quantitative Approach (Morgan Kaufmann)
- D. A. Patterson & J. L. Hennessy, Computer Organization and Design (Morgan Kaufmann)

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-116 && ./catalogue/project_grader/pgrade grade --project ALG-116`

---
<a id="alg-117-bimodal-gshare-branch-predictor-simulator"></a>

## ALG-117 — Bimodal & Gshare Branch Predictor Simulator

**ID:** `alg_117_branch_predictor_simulator` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Simulate bimodal and gshare branch predictors with saturating two-bit counters and compare their accuracy on branch traces.

- **Core Concepts:** Two-bit saturating counters, bimodal indexing, global branch history, XOR indexing (gshare), predictor warmup.
- **Stretch:** Add tournament/hybrid predictors and evaluate on SPEC-like branch traces.
- **Architecture:** BimodalPredictor indexes a table of 2-bit counters by low PC bits, predicting taken when the counter's high bit is set and updating saturating counters. GSharePredictor XORs PC bits with the global history register before indexing and shifts actual outcomes into history. record runs predict then update and tracks correct/taken statistics for accuracy; compare_predictors contrasts both on one trace.
- **Starter / Tests / Reference:** [`templates/alg/alg_117_branch_predictor_simulator.rs`](../templates/alg/alg_117_branch_predictor_simulator.rs) · [`tests/alg/alg_117_branch_predictor_simulator.rs`](../tests/alg/alg_117_branch_predictor_simulator.rs) · [`solutions/alg/alg_117_branch_predictor_simulator.rs`](../solutions/alg/alg_117_branch_predictor_simulator.rs)

### Exercises

1. Generate synthetic branch traces (always-taken, alternating, correlated) and compare accuracy.
2. Add a tournament predictor choosing between bimodal and gshare with a meta-predictor.
3. Add branch target buffers (BTB) and estimate fetch latency.
4. Measure warmup effects by varying table sizes and history lengths.

### Progressive Hints

<details><summary>Hint 1</summary>

A 2-bit saturating counter predicts taken for states 2 and 3 and moves within 0..3 on update.

</details>
<details><summary>Hint 2</summary>

Keep a global history register of history_bits bits and mask it after shifting.

</details>
<details><summary>Hint 3</summary>

Gshare index = (pc >> 2) XOR history, masked to table size.

</details>

### References

- J. E. Smith, A Study of Branch Prediction Strategies (ISCA, 1981)
- T.-Y. Yeh & Y. N. Patt, Alternative Implementations of Two-Level Adaptive Branch Training (ISCA, 1992)
- S. McFarling, Combining Branch Predictors (WRL Technical Note TN-36, 1993)

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-117 && ./catalogue/project_grader/pgrade grade --project ALG-117`

---
<a id="alg-118-thompson-nfa-regular-expression-engine"></a>

## ALG-118 — Thompson NFA Regular Expression Engine

**ID:** `alg_118_thompson_nfa_regex_engine` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Compile regular expressions (literals, '.', '*', '+', '?', concatenation, '|', and groups) into Thompson NFAs and simulate matching by state-set transitions.

- **Core Concepts:** Thompson construction, epsilon transitions, state sets, NFA simulation, regex parsing, repetition operators.
- **Stretch:** Add character classes, anchors, capture groups, and DFA subset construction with memoization.
- **Architecture:** Regex stores NFA states with epsilon transitions built by a recursive-descent parser for alternation, concatenation, repetition, and atoms. is_match simulates the NFA by computing epsilon closures of the active state set per input character; full_match requires acceptance only after consuming all input.
- **Starter / Tests / Reference:** [`templates/alg/alg_118_thompson_nfa_regex_engine.rs`](../templates/alg/alg_118_thompson_nfa_regex_engine.rs) · [`tests/alg/alg_118_thompson_nfa_regex_engine.rs`](../tests/alg/alg_118_thompson_nfa_regex_engine.rs) · [`solutions/alg/alg_118_thompson_nfa_regex_engine.rs`](../solutions/alg/alg_118_thompson_nfa_regex_engine.rs)

### Exercises

1. Add character classes [a-z], negated classes, and anchors ^ and $.
2. Implement capture groups by tracking start/end positions per thread.
3. Compile the NFA to a DFA lazily and compare matching speed.
4. Fuzz-test regex semantics against a simple reference matcher.

### Progressive Hints

<details><summary>Hint 1</summary>

Handle '.', '*', '+', '?', '|', and parentheses with recursive descent: alternation, concatenation, repetition, atom.

</details>
<details><summary>Hint 2</summary>

An epsilon closure is a DFS over epsilon edges from a set of states.

</details>
<details><summary>Hint 3</summary>

For full_match, accept only if the final state set contains the accept state after all characters are consumed.

</details>

### References

- K. Thompson, Programming Techniques: Regular Expression Search Algorithm (Communications of the ACM, 1968)
- R. Cox, Regular Expression Matching Can Be Simple And Fast (2007)
- M. O. Rabin & D. Scott, Finite Automata and Their Decision Problems (IBM Journal of Research and Development, 1959)

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-118 && ./catalogue/project_grader/pgrade grade --project ALG-118`

---
<a id="alg-119-salsa-style-incremental-query-engine"></a>

## ALG-119 — Salsa-Style Incremental Query Engine

**ID:** `alg_119_salsa_incremental_query_engine` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Build a memoized query engine where input changes mark dependent queries dirty and recomputation happens lazily only when requested.

- **Core Concepts:** Incremental computation, query dependencies, memoization, revisions, dirty propagation, lazy recomputation.
- **Stretch:** Add revision-based dependency validation, cycle detection, and parallel query execution.
- **Architecture:** IncrementalEngine stores input values, memo entries with value/version/dependencies, and a dirty set. set_input updates a value, bumps revision, and marks dependent memos dirty transitively; memoize recomputes only when missing or dirty, records dependency keys, increments the query version, and clears dirty status; cached/version_of expose current state.
- **Starter / Tests / Reference:** [`templates/alg/alg_119_salsa_incremental_query_engine.rs`](../templates/alg/alg_119_salsa_incremental_query_engine.rs) · [`tests/alg/alg_119_salsa_incremental_query_engine.rs`](../tests/alg/alg_119_salsa_incremental_query_engine.rs) · [`solutions/alg/alg_119_salsa_incremental_query_engine.rs`](../solutions/alg/alg_119_salsa_incremental_query_engine.rs)

### Exercises

1. Model a spreadsheet dependency DAG and measure recomputations after cell edits.
2. Add dependency version validation like Salsa's red/green algorithm.
3. Detect dependency cycles at runtime and report clean errors.
4. Compare eager invalidation with lazy memo validation on random update/query sequences.

### Progressive Hints

<details><summary>Hint 1</summary>

Track dependencies per memo key so changing an input dirties only affected queries.

</details>
<details><summary>Hint 2</summary>

When a dirty query is recomputed, also validate whether its dependencies' versions changed since storage.

</details>
<details><summary>Hint 3</summary>

On set_input, return false without dirtying dependents if the value is unchanged.

</details>

### References

- N. D. Matsakis, Salsa: Incremental Computation Framework for Rust (salsa-rs)
- A. Gupta, I. S. Mumick & V. S. Subrahmanian, Maintaining Views Incrementally (SIGMOD, 1993)
- T. Reps & T. Teitelbaum, The Synthesizer Generator (Springer, 1989)

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-119 && ./catalogue/project_grader/pgrade grade --project ALG-119`

---
<a id="alg-120-tso-memory-model-litmus-simulator"></a>

## ALG-120 — TSO Memory-Model Litmus Simulator

**ID:** `alg_120_tso_memory_model_litmus_simulator` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Explore outcomes of small litmus programs under Total Store Order and sequential consistency using store buffers, including store buffering and message passing tests.

- **Core Concepts:** Total Store Order, store buffers, memory model litmus tests, operational semantics, outcome enumeration, SC comparison.
- **Stretch:** Add load buffering, fences, partial store order, and compare against axiomatic TSO models.
- **Architecture:** explore_outcomes searches all interleavings of per-thread operations under either sequential consistency (writes immediately visible) or TSO (each thread buffers writes and reads forward from its newest buffered write before shared memory). State deduplication via visited-state sets enumerates reachable read-value vectors; helper functions construct store-buffering and message-passing litmus programs.
- **Starter / Tests / Reference:** [`templates/alg/alg_120_tso_memory_model_litmus_simulator.rs`](../templates/alg/alg_120_tso_memory_model_litmus_simulator.rs) · [`tests/alg/alg_120_tso_memory_model_litmus_simulator.rs`](../tests/alg/alg_120_tso_memory_model_litmus_simulator.rs) · [`solutions/alg/alg_120_tso_memory_model_litmus_simulator.rs`](../solutions/alg/alg_120_tso_memory_model_litmus_simulator.rs)

### Exercises

1. Show store buffering r0=1,r1=1 is possible under TSO but forbidden under SC.
2. Add message passing and demonstrate the role of fences.
3. Add load buffering and compare TSO, PSO, and ARM models.
4. Generate random litmus programs and compare simulator outcomes with expected model behavior.

### Progressive Hints

<details><summary>Hint 1</summary>

In TSO, a write goes into the thread's store buffer and drains to shared memory nondeterministically; reads check the local buffer first.

</details>
<details><summary>Hint 2</summary>

A fence empties the thread's store buffer before continuing.

</details>
<details><summary>Hint 3</summary>

Explore states (program counters, buffers, memory, observed reads) with visited-state dedup to enumerate all outcomes.

</details>

### References

- L. Lamport, How to Make a Multiprocessor Computer That Correctly Executes Multiprocess Programs (IEEE Transactions on Computers, 1979)
- P. Sewell, S. Sarkar, S. Owens, F. Z. Nardelli & M. O. Myreen, x86-TSO: A Rigorous and Usable Programmer's Model for x86 Multiprocessors (Communications of the ACM, 2010)
- J. Alglave, L. Maranget & M. Tautschnig, Herding Cats: Modelling, Simulation, Testing, and Data Mining for Weak Memory (ACM TOPLAS, 2014)

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-120 && ./catalogue/project_grader/pgrade grade --project ALG-120`

---
<a id="alg-121-bloom-cuckoo-filters"></a>

## ALG-121 — Bloom & Cuckoo Filters

**ID:** `alg_121_bloom_cuckoo_filter` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Implement Bloom filters with double hashing and mergeable bit vectors, plus Cuckoo filters with fingerprint buckets, relocations, membership, and deletion.

- **Core Concepts:** Bloom filter bit arrays, k hash functions, false positives, Cuckoo hashing, fingerprints, bucket relocation, mergeability.
- **Stretch:** Add counting/scalable Bloom filters, blocked Bloom filters, and compare false-positive rates empirically.
- **Architecture:** BloomFilter derives multiple probe indices from a 64-bit mix of the key and sets/checks bits in a Vec<u64>; merge ORs bit arrays of equal size. CuckooFilter stores fixed-size buckets of short fingerprints; insert computes two candidate buckets and relocates existing fingerprints via kick-out loops up to a limit, while contains/remove probe both buckets.
- **Starter / Tests / Reference:** [`templates/alg/alg_121_bloom_cuckoo_filter.rs`](../templates/alg/alg_121_bloom_cuckoo_filter.rs) · [`tests/alg/alg_121_bloom_cuckoo_filter.rs`](../tests/alg/alg_121_bloom_cuckoo_filter.rs) · [`solutions/alg/alg_121_bloom_cuckoo_filter.rs`](../solutions/alg/alg_121_bloom_cuckoo_filter.rs)

### Exercises

1. Plot measured false-positive rate against theoretical (1 - e^{-kn/m})^k for several configs.
2. Test Cuckoo filter insert/remove/contains cycles and measure load factor.
3. Implement a counting Bloom filter with saturating counters and test deletions.
4. Compare space per key for Bloom, Cuckoo, and a sorted Vec at target FP rates.

### Progressive Hints

<details><summary>Hint 1</summary>

Bloom k hashes: use double hashing h1 + i*h2 mod nbits for i in 0..k to avoid recomputing hashes.

</details>
<details><summary>Hint 2</summary>

Cuckoo alternate bucket index = i1 XOR hash(fp), masked to bucket count.

</details>
<details><summary>Hint 3</summary>

On insert, try both buckets; if full, kick an existing fingerprint to its alternate bucket until space appears or max kicks is exceeded.

</details>

### References

- B. H. Bloom, Space/Time Trade-offs in Hash Coding with Allowable Errors (Communications of the ACM, 1970)
- B. Fan, D. G. Andersen, M. Kaminsky & M. D. Mitzenmacher, Cuckoo Filter: Practically Better Than Bloom (CoNEXT, 2014)
- A. Broder & M. Mitzenmacher, Network Applications of Bloom Filters: A Survey (Internet Mathematics, 2004)

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-121 && ./catalogue/project_grader/pgrade grade --project ALG-121`

---
<a id="alg-122-hpack-header-compression-rfc-7541"></a>

## ALG-122 — HPACK Header Compression (RFC 7541)

**ID:** `alg_122_hpack_header_compression` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Implement HPACK prefix-integer coding, static and dynamic header tables, indexed and literal header representations, and header block decoding.

- **Core Concepts:** Prefix integers, static table, dynamic table eviction, indexed/literal representations, header list decoding, RFC 7541.
- **Stretch:** Add Huffman coding with the RFC 7541 code table and fuzz round-trip correctness.
- **Architecture:** encode_int/decode_int implement HPACK variable-length prefix integers with continuation octets. HpackContext holds a VecDeque dynamic table with size accounting and eviction; lookup indexes static then dynamic tables. encode_headers emits indexed or literal representations with incremental indexing where useful; decode_headers parses representations, updates the dynamic table, and returns the header list.
- **Starter / Tests / Reference:** [`templates/alg/alg_122_hpack_header_compression.rs`](../templates/alg/alg_122_hpack_header_compression.rs) · [`tests/alg/alg_122_hpack_header_compression.rs`](../tests/alg/alg_122_hpack_header_compression.rs) · [`solutions/alg/alg_122_hpack_header_compression.rs`](../solutions/alg/alg_122_hpack_header_compression.rs)

### Exercises

1. Add Huffman decoding and encoding using the RFC 7541 Appendix B code table.
2. Implement dynamic table size updates (0x20 prefix) and test eviction.
3. Round-trip randomized header lists with repeated names and values.
4. Check against RFC 7541 test vectors and report compression ratios.

### Progressive Hints

<details><summary>Hint 1</summary>

Prefix integers: if value < 2^prefix - 1 encode directly; otherwise emit all ones and continue with 7-bit chunks using the high bit as continuation.

</details>
<details><summary>Hint 2</summary>

Static table indices are 1..61; dynamic table entries start at index 62 and are addressed newest first.

</details>
<details><summary>Hint 3</summary>

Dynamic table entry size is name.len() + value.len() + 32 per RFC 7541; evict oldest entries until it fits.

</details>

### References

- R. Peon & H. Ruellan, HPACK: Header Compression for HTTP/2 (RFC 7541, IETF, 2015)
- M. Belshe, R. Peon & M. Thomson, Hypertext Transfer Protocol Version 2 (HTTP/2) (RFC 7540, IETF, 2015)

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-122 && ./catalogue/project_grader/pgrade grade --project ALG-122`

---
<a id="alg-123-token-bucket-policing-wfq-scheduler"></a>

## ALG-123 — Token Bucket Policing & WFQ Scheduler

**ID:** `alg_123_token_bucket_wfq_scheduler` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Implement token-bucket traffic policing with burst capacity and refill rate, and a weighted fair queueing packet scheduler using finish tags.

- **Core Concepts:** Token bucket, burst, refill, policing, weighted fair queueing, virtual finish time, packet scheduling.
- **Stretch:** Add deficit round robin, hierarchical WFQ, and latency/jitter measurement on arrival traces.
- **Architecture:** TokenBucket refills tokens proportional to elapsed time up to capacity and admits a packet only when enough tokens exist, deducting on success. WfqScheduler maintains per-flow queues and weights, computes each packet's finish tag = max(virtual_time, last_finish) + size/weight, and dequeues the packet with the smallest finish tag while updating virtual time.
- **Starter / Tests / Reference:** [`templates/alg/alg_123_token_bucket_wfq_scheduler.rs`](../templates/alg/alg_123_token_bucket_wfq_scheduler.rs) · [`tests/alg/alg_123_token_bucket_wfq_scheduler.rs`](../tests/alg/alg_123_token_bucket_wfq_scheduler.rs) · [`solutions/alg/alg_123_token_bucket_wfq_scheduler.rs`](../solutions/alg/alg_123_token_bucket_wfq_scheduler.rs)

### Exercises

1. Verify WFQ bandwidth shares match flow weights over long synthetic traffic.
2. Add strict priority queues and compare tail latency against WFQ.
3. Implement deficit round robin and compare fairness guarantees and complexity.
4. Simulate bursty traffic through token-bucket shapers and plot admitted throughput.

### Progressive Hints

<details><summary>Hint 1</summary>

Token refill: tokens = min(capacity, tokens + rate * (now - last_time)).

</details>
<details><summary>Hint 2</summary>

WFQ finish tag: F = max(V, F_prev) + len / weight; pick the smallest finish tag among non-empty flows.

</details>
<details><summary>Hint 3</summary>

Update the scheduler's virtual time V to the finish tag of the dequeued packet.

</details>

### References

- A. Demers, S. Keshav & S. Shenker, Analysis and Simulation of a Fair Queueing Algorithm (SIGCOMM, 1989)
- A. K. Parekh & R. G. Gallager, A Generalized Processor Sharing Approach to Flow Control in Integrated Services Networks (IEEE/ACM Transactions on Networking, 1993)
- J. Heinanen & R. Guerin, A Single Rate Three Color Marker (RFC 2697, IETF, 1999)

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-123 && ./catalogue/project_grader/pgrade grade --project ALG-123`

---
<a id="alg-124-tls-13-key-schedule-over-hkdf-sha256"></a>

## ALG-124 — TLS 1.3 Key Schedule over HKDF-SHA256

**ID:** `alg_124_tls13_key_schedule_hkdf` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Implement SHA-256, HMAC, HKDF extract/expand, TLS 1.3 Derive-Secret and HKDF-Expand-Label, and the handshake/master/traffic secret schedule.

- **Core Concepts:** SHA-256, HMAC, HKDF, HKDF-Expand-Label, transcript hash, TLS 1.3 key schedule, traffic keys and IVs.
- **Stretch:** Add SHA-384/AES-GCM record encryption and verify against RFC 8448 test vectors.
- **Architecture:** sha256 and hmac_sha256 implement the primitives; hkdf_extract and hkdf_expand follow RFC 5869. hkdf_expand_label constructs the TLS 1.3 HkdfLabel structure (length, 'tls13 ' prefix, context) and derive_secret uses the transcript hash. Tls13KeySchedule derives handshake/master secrets, derives traffic secrets with labels, and extracts 16-byte keys and 12-byte IVs.
- **Starter / Tests / Reference:** [`templates/alg/alg_124_tls13_key_schedule_hkdf.rs`](../templates/alg/alg_124_tls13_key_schedule_hkdf.rs) · [`tests/alg/alg_124_tls13_key_schedule_hkdf.rs`](../tests/alg/alg_124_tls13_key_schedule_hkdf.rs) · [`solutions/alg/alg_124_tls13_key_schedule_hkdf.rs`](../solutions/alg/alg_124_tls13_key_schedule_hkdf.rs)

### Exercises

1. Verify SHA-256, HMAC, and HKDF against NIST/RFC vectors.
2. Test the full key schedule against RFC 8448 example transcripts.
3. Add SHA-384 and implement the cipher-suite hash abstraction.
4. Implement record encryption/decryption with AES-GCM and sequence-number nonce XOR.

### Progressive Hints

<details><summary>Hint 1</summary>

HKDF-Extract(salt, IKM) = HMAC-Hash(salt, IKM); HKDF-Expand iterates T(i) = HMAC(PRK, T(i-1) || info || i).

</details>
<details><summary>Hint 2</summary>

HKDF-Expand-Label encodes length as u16, label as 'tls13 ' + label with a u8 length prefix, and context with a u8 length prefix.

</details>
<details><summary>Hint 3</summary>

TLS 1.3 derived secret = HKDF-Expand-Label(secret, label, transcript_hash, 32).

</details>

### References

- E. Rescorla, The Transport Layer Security (TLS) Protocol Version 1.3 (RFC 8446, IETF, 2018)
- H. Krawczyk & P. Eronen, HMAC-based Extract-and-Expand Key Derivation Function (HKDF) (RFC 5869, IETF, 2010)
- NIST, FIPS 180-4: Secure Hash Standard (SHS) (2015)

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-124 && ./catalogue/project_grader/pgrade grade --project ALG-124`

---
<a id="alg-125-shamir-secret-sharing-feldman-vss"></a>

## ALG-125 — Shamir Secret Sharing & Feldman VSS

**ID:** `alg_125_shamir_secret_sharing_feldman_vss` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Split secrets with Shamir threshold sharing over the Mersenne prime 2^61-1 and verify shares with Feldman polynomial commitments.

- **Core Concepts:** Polynomial interpolation, Lagrange basis, finite fields, Mersenne prime 2^61-1, threshold schemes, Feldman commitments.
- **Stretch:** Add proactive share refresh, verifiable secret resharing, and test with larger committees.
- **Architecture:** evaluate_polynomial evaluates coefficients mod P using Horner's rule with u128 multiplication; split_secret generates a random polynomial with constant term equal to the secret and issues (x, f(x)) shares. combine_shares reconstructs f(0) via Lagrange interpolation at x=0 using modular inverses; feldman_commit produces g^a_i commitments and verify_share checks g^y against the commitment product.
- **Starter / Tests / Reference:** [`templates/alg/alg_125_shamir_secret_sharing_feldman_vss.rs`](../templates/alg/alg_125_shamir_secret_sharing_feldman_vss.rs) · [`tests/alg/alg_125_shamir_secret_sharing_feldman_vss.rs`](../tests/alg/alg_125_shamir_secret_sharing_feldman_vss.rs) · [`solutions/alg/alg_125_shamir_secret_sharing_feldman_vss.rs`](../solutions/alg/alg_125_shamir_secret_sharing_feldman_vss.rs)

### Exercises

1. Test threshold reconstruction with every subset of size t and show t-1 shares reveal nothing.
2. Add share verification to detect tampered shares via commitments.
3. Implement verifiable secret resharing without reconstructing the secret.
4. Compare naive O(t^2) interpolation against product-tree optimized versions.

### Progressive Hints

<details><summary>Hint 1</summary>

All arithmetic is mod P = 2^61 - 1; multiply using u128 then reduce mod P.

</details>
<details><summary>Hint 2</summary>

Lagrange at x=0: secret = sum y_i * prod_{j != i} x_j / (x_j - x_i) mod P.

</details>
<details><summary>Hint 3</summary>

Feldman verification: check g^y == product over k of C_k^(x^k) mod P.

</details>

### References

- A. Shamir, How to Share a Secret (Communications of the ACM, 1979)
- P. Feldman, A Practical Scheme for Non-interactive Verifiable Secret Sharing (FOCS, 1987)
- G. R. Blakley, Safeguarding Cryptographic Keys (AFIPS National Computer Conference, 1979)

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-125 && ./catalogue/project_grader/pgrade grade --project ALG-125`

---
<a id="alg-126-kd-tree-ball-tree-nearest-neighbors"></a>

## ALG-126 — KD-Tree & Ball-Tree Nearest Neighbors

**ID:** `alg_126_kd_tree_ball_tree_nearest_neighbor` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Build balanced KD-trees with nearest-neighbor and orthogonal range queries, plus ball trees with bounding-sphere pruning for metric nearest-neighbor search.

- **Core Concepts:** KD-tree construction, bounding boxes, nearest-neighbor pruning, range search, ball tree, triangle-inequality pruning.
- **Stretch:** Add k-nearest-neighbor queries, approximate search with epsilon, and higher-dimensional variants.
- **Architecture:** KdTree recursively partitions points on a splitting axis at the median and stores bounding boxes for pruning. nearest does branch-and-bound: visit the near child first, then the far child only if the query's distance to the splitting plane or box is less than the best distance. range prunes nodes whose bounding boxes miss the query rectangle. BallTree stores centroid and radius and prunes subtrees when dist(query, center) - radius exceeds the best distance.
- **Starter / Tests / Reference:** [`templates/alg/alg_126_kd_tree_ball_tree_nearest_neighbor.rs`](../templates/alg/alg_126_kd_tree_ball_tree_nearest_neighbor.rs) · [`tests/alg/alg_126_kd_tree_ball_tree_nearest_neighbor.rs`](../tests/alg/alg_126_kd_tree_ball_tree_nearest_neighbor.rs) · [`solutions/alg/alg_126_kd_tree_ball_tree_nearest_neighbor.rs`](../solutions/alg/alg_126_kd_tree_ball_tree_nearest_neighbor.rs)

### Exercises

1. Validate KD-tree and ball-tree nearest neighbors against brute force on random point sets.
2. Compare query performance on clustered versus uniform distributions and in 2D versus higher dimensions.
3. Add k-NN with a max-heap of size k.
4. Implement incremental insertion with periodic rebalancing and test correctness.

### Progressive Hints

<details><summary>Hint 1</summary>

KD-tree nearest-neighbor: recurse into the side containing the query first, then check whether the other child's bounding box could contain a closer point.

</details>
<details><summary>Hint 2</summary>

Use squared distances to avoid sqrt in comparisons.

</details>
<details><summary>Hint 3</summary>

Ball tree prune: if dist(query, center) - radius > best_dist, skip the entire subtree.

</details>

### References

- J. L. Bentley, Multidimensional Binary Search Trees Used for Associative Searching (Communications of the ACM, 1975)
- J. H. Friedman, J. L. Bentley & R. A. Finkel, An Algorithm for Finding Best Matches in Logarithmic Expected Time (ACM TOMS, 1977)
- S. M. Omohundro, Five Balltree Construction Algorithms (ICSI Technical Report TR-89-063, 1989)

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-126 && ./catalogue/project_grader/pgrade grade --project ALG-126`

---
<a id="alg-127-sobol-quasi-monte-carlo-variance-reduction"></a>

## ALG-127 — Sobol Quasi-Monte Carlo & Variance Reduction

**ID:** `alg_127_sobol_quasi_monte_carlo_variance_reduction` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Generate low-discrepancy 2D Sobol sequences using Gray-code direction numbers and compare quasi-Monte Carlo, antithetic, and control-variate integration.

- **Core Concepts:** Low-discrepancy sequences, Sobol direction numbers, Gray code, quasi-Monte Carlo, antithetic variates, control variates, standard error.
- **Stretch:** Add scrambled Sobol sequences, higher dimensions, and randomized QMC error estimates.
- **Architecture:** sobol_point maps an index through Gray-code XOR of direction numbers to produce points in [0,1)^2; sobol_integrate averages f over the sequence. Lcg provides deterministic draws for plain Monte Carlo; antithetic_integrate pairs f(u) with f(1-u); control_variate_estimate computes the optimal regression coefficient to subtract correlation with a known-mean control variate.
- **Starter / Tests / Reference:** [`templates/alg/alg_127_sobol_quasi_monte_carlo_variance_reduction.rs`](../templates/alg/alg_127_sobol_quasi_monte_carlo_variance_reduction.rs) · [`tests/alg/alg_127_sobol_quasi_monte_carlo_variance_reduction.rs`](../tests/alg/alg_127_sobol_quasi_monte_carlo_variance_reduction.rs) · [`solutions/alg/alg_127_sobol_quasi_monte_carlo_variance_reduction.rs`](../solutions/alg/alg_127_sobol_quasi_monte_carlo_variance_reduction.rs)

### Exercises

1. Verify Sobol point discrepancy versus pseudo-random points on smooth and discontinuous integrands.
2. Measure variance reduction of antithetic and control variates on an option-like payoff.
3. Add scrambled Sobol via random digital shifts for unbiased error estimation.
4. Compare convergence rates O(1/N) versus O(1/sqrt(N)) on a 2D test function.

### Progressive Hints

<details><summary>Hint 1</summary>

Sobol recurrence: index n uses Gray code n XOR (n >> 1) and XORs direction numbers for set bits.

</details>
<details><summary>Hint 2</summary>

Antithetic variance reduction pairs U and 1-U to induce negative correlation.

</details>
<details><summary>Hint 3</summary>

Control-variate estimate = mean(g) - beta * (mean(h) - known_h_mean), where beta = Cov(g,h)/Var(h).

</details>

### References

- I. M. Sobol, On the Distribution of Points in a Cube and the Approximate Evaluation of Integrals (USSR Computational Mathematics and Mathematical Physics, 1967)
- P. Boyle, M. Broadie & P. Glasserman, Monte Carlo Methods for Security Pricing (Journal of Economic Dynamics and Control, 1997)
- P. Glasserman, Monte Carlo Methods in Financial Engineering (Springer, 2003)

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-127 && ./catalogue/project_grader/pgrade grade --project ALG-127`

---
<a id="alg-128-crank-nicolson-heat-equation-solver"></a>

## ALG-128 — Crank-Nicolson Heat Equation Solver

**ID:** `alg_128_crank_nicolson_heat_equation` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Solve the 1D heat equation with Crank-Nicolson time stepping, assembling tridiagonal systems and solving them with the Thomas algorithm.

- **Core Concepts:** Heat equation, finite differences, Crank-Nicolson implicit scheme, tridiagonal solve, Thomas algorithm, Dirichlet boundaries.
- **Stretch:** Add variable diffusivity, Neumann boundaries, 2D ADI schemes, and convergence-order tests.
- **Architecture:** thomas solves tridiagonal linear systems in O(n). Heat1D stores grid values, spacing, and diffusivity; step builds the Crank-Nicolson tridiagonal coefficients for interior nodes and solves for the next time level, applying Dirichlet boundary values at both ends. run advances multiple steps, while max_value and l2_norm expose diagnostics.
- **Starter / Tests / Reference:** [`templates/alg/alg_128_crank_nicolson_heat_equation.rs`](../templates/alg/alg_128_crank_nicolson_heat_equation.rs) · [`tests/alg/alg_128_crank_nicolson_heat_equation.rs`](../tests/alg/alg_128_crank_nicolson_heat_equation.rs) · [`solutions/alg/alg_128_crank_nicolson_heat_equation.rs`](../solutions/alg/alg_128_crank_nicolson_heat_equation.rs)

### Exercises

1. Verify second-order convergence in dt and dx on a sine-wave exact solution.
2. Add Neumann (insulated) boundary conditions and tests for heat conservation.
3. Implement 2D ADI Crank-Nicolson and compare against explicit stability limits.
4. Benchmark Thomas solve against naive Gaussian elimination for larger grids.

### Progressive Hints

<details><summary>Hint 1</summary>

Crank-Nicolson averages explicit and implicit spatial operators: (I - r/2 A) u^{n+1} = (I + r/2 A) u^n with r = alpha*dt/dx^2.

</details>
<details><summary>Hint 2</summary>

Tridiagonal entries are lower=-r/2, diag=1+r, upper=-r/2 for interior nodes.

</details>
<details><summary>Hint 3</summary>

Thomas algorithm forward-eliminates modified coefficients, then back-substitutes.

</details>

### References

- J. Crank & P. Nicolson, A Practical Method for Numerical Evaluation of Solutions of Partial Differential Equations of the Heat-Conduction Type (Proceedings of the Cambridge Philosophical Society, 1947)
- R. L. Burden & J. D. Faires, Numerical Analysis (Cengage)
- W. H. Press, S. A. Teukolsky, W. T. Vetterling & B. P. Flannery, Numerical Recipes (Cambridge University Press)

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-128 && ./catalogue/project_grader/pgrade grade --project ALG-128`

---
<a id="alg-129-exact-rationals-symbolic-differentiation"></a>

## ALG-129 — Exact Rationals & Symbolic Differentiation

**ID:** `alg_129_exact_rational_symbolic_differentiation` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Implement exact rational arithmetic with normalization and a symbolic expression type with simplification, formal differentiation, and rational evaluation.

- **Core Concepts:** Exact rational arithmetic, gcd normalization, expression trees, simplification rules, symbolic differentiation, chain/product rules.
- **Stretch:** Add polynomial canonicalization, trig/exp functions with chain rule, and pretty-printed expression output.
- **Architecture:** Rational keeps reduced num/den with positive denominator and supports add/sub/mul/div/pow via gcd reduction. Expr represents constants, variables, sums, products, and powers; simplify applies constant folding and zero/one identities; diff applies sum, product, and power rules recursively; eval evaluates the expression under a rational assignment.
- **Starter / Tests / Reference:** [`templates/alg/alg_129_exact_rational_symbolic_differentiation.rs`](../templates/alg/alg_129_exact_rational_symbolic_differentiation.rs) · [`tests/alg/alg_129_exact_rational_symbolic_differentiation.rs`](../tests/alg/alg_129_exact_rational_symbolic_differentiation.rs) · [`solutions/alg/alg_129_exact_rational_symbolic_differentiation.rs`](../solutions/alg/alg_129_exact_rational_symbolic_differentiation.rs)

### Exercises

1. Differentiate polynomials and check against known derivatives via random rational evaluations.
2. Add trig, exp, and log functions with chain-rule differentiation.
3. Implement canonical polynomial simplification and compare coefficient vectors.
4. Write a pretty-printer that inserts minimal parentheses while preserving precedence.

### Progressive Hints

<details><summary>Hint 1</summary>

Normalize every Rational through gcd and sign adjustment so equal values become identical representations.

</details>
<details><summary>Hint 2</summary>

Differentiate Sum as a sum of derivatives, Product as f'g + fg', and Pow(base, n) as n * base^(n-1) * base'.

</details>
<details><summary>Hint 3</summary>

Simplify bottom-up after each derivative to keep expression trees manageable.

</details>

### References

- J. H. Davenport, Y. Siret & E. Tournier, Computer Algebra: Systems and Algorithms for Algebraic Computation (Academic Press, 1993)
- D. E. Knuth, The Art of Computer Programming, Volume 2: Seminumerical Algorithms (Addison-Wesley)
- S. Wolfram, The Mathematica Book (Cambridge University Press)

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-129 && ./catalogue/project_grader/pgrade grade --project ALG-129`

---
<a id="alg-130-smiles-parser-morgan-fingerprints"></a>

## ALG-130 — SMILES Parser & Morgan Fingerprints

**ID:** `alg_130_smiles_parser_morgan_fingerprints` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Parse a practical subset of SMILES strings into molecular graphs and compute Morgan/ECFP-style circular fingerprints.

- **Core Concepts:** SMILES grammar, atom/bond parsing, ring closures, branches, molecular graph, Morgan invariants, circular fingerprints.
- **Stretch:** Add aromaticity, stereochemistry, ring-closure validation, and Tanimoto similarity.
- **Architecture:** parse_smiles scans tokens for atoms (organic subset, bracket atoms), bonds (-, =, #), branches, and ring closures, maintaining a current atom and pending ring slots to build Molecule { atoms, bonds }. morgan_fingerprint iteratively hashes atom invariants combined with sorted neighbor hashes per radius, folding the hashes into a bit vector of u64 words; fingerprint_popcount counts set bits.
- **Starter / Tests / Reference:** [`templates/alg/alg_130_smiles_parser_morgan_fingerprints.rs`](../templates/alg/alg_130_smiles_parser_morgan_fingerprints.rs) · [`tests/alg/alg_130_smiles_parser_morgan_fingerprints.rs`](../tests/alg/alg_130_smiles_parser_morgan_fingerprints.rs) · [`solutions/alg/alg_130_smiles_parser_morgan_fingerprints.rs`](../solutions/alg/alg_130_smiles_parser_morgan_fingerprints.rs)

### Exercises

1. Parse diverse SMILES strings (benzene, ethanol, caffeine) and verify formulas and bond counts.
2. Compute Tanimoto similarity between fingerprints of similar and dissimilar molecules.
3. Add aromatic lowercase atoms and kekulization checks.
4. Compare radius-1, radius-2, and radius-3 fingerprint collisions on a small molecule dataset.

### Progressive Hints

<details><summary>Hint 1</summary>

Keep a current atom; handle '(' and ')' for branches by saving/restoring the branch point, and ring digits by remembering the atom for each open ring number.

</details>
<details><summary>Hint 2</summary>

Track bond order: default single, '-' single, '=' double, '#' triple; apply it to the next bond or ring closure.

</details>
<details><summary>Hint 3</summary>

For each Morgan iteration, new_hash = hash(atom_invariant, radius, sorted list of (bond, neighbor_prev_hash)).

</details>

### References

- D. Weininger, SMILES, a Chemical Language and Information System. 1. Introduction to Methodology and Encoding Rules (Journal of Chemical Information and Computer Sciences, 1988)
- D. Rogers & M. Hahn, Extended-Connectivity Fingerprints (Journal of Chemical Information and Modeling, 2010)
- J. Gasteiger (ed.), Handbook of Chemoinformatics (Wiley-VCH, 2003)

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-130 && ./catalogue/project_grader/pgrade grade --project ALG-130`

---
<a id="alg-131-fitch-parsimony-bootstrap-phylogenetics"></a>

## ALG-131 — Fitch Parsimony & Bootstrap Phylogenetics

**ID:** `alg_131_fitch_parsimony_bootstrap_phylogenetics` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Score rooted phylogenetic trees with Fitch parsimony, compute split sets, and evaluate clade support with bootstrap site resampling.

- **Core Concepts:** Fitch algorithm, parsimony score, set intersection/union, split bipartitions, bootstrap resampling, phylogenetic trees.
- **Stretch:** Add Sankoff scoring with explicit substitution matrices and build consensus trees from bootstrap replicates.
- **Architecture:** Clade is a rooted binary tree of leaf labels. fitch_rec walks bottom-up returning a state set: intersecting child sets when they overlap, otherwise unioning them and adding one to the score. fitch_score returns the site score, parsimony_score sums over an alignment, fitch_split_sets extracts leaf bipartitions, and bootstrap_parsimony_scores resamples site columns with an LCG.
- **Starter / Tests / Reference:** [`templates/alg/alg_131_fitch_parsimony_bootstrap_phylogenetics.rs`](../templates/alg/alg_131_fitch_parsimony_bootstrap_phylogenetics.rs) · [`tests/alg/alg_131_fitch_parsimony_bootstrap_phylogenetics.rs`](../tests/alg/alg_131_fitch_parsimony_bootstrap_phylogenetics.rs) · [`solutions/alg/alg_131_fitch_parsimony_bootstrap_phylogenetics.rs`](../solutions/alg/alg_131_fitch_parsimony_bootstrap_phylogenetics.rs)

### Exercises

1. Verify parsimony scores against hand-computed examples on small trees.
2. Implement consensus tree construction from bootstrap splits and compute support percentages.
3. Add Sankoff dynamic programming with weighted substitution costs.
4. Test gaps and ambiguous states (e.g., N) in alignments.

### Progressive Hints

<details><summary>Hint 1</summary>

At a leaf the state set is the observed state; at an internal node intersect child sets and, if empty, take the union and add one to the score.

</details>
<details><summary>Hint 2</summary>

Represent an alignment as Vec<Vec<u8>> of sites by leaves; transpose as needed.

</details>
<details><summary>Hint 3</summary>

Bootstrap samples sites with replacement using a deterministic RNG and recomputes the score per replicate.

</details>

### References

- W. M. Fitch, Toward Defining the Course of Evolution: Minimum Change for a Specific Tree Topology (Systematic Zoology, 1971)
- J. Felsenstein, Inferring Phylogenies (Sinauer Associates, 2004)
- P. H. A. Sneath & R. R. Sokal, Numerical Taxonomy (W. H. Freeman, 1973)

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-131 && ./catalogue/project_grader/pgrade grade --project ALG-131`

---
<a id="alg-132-price-time-limit-order-book-matching-engine"></a>

## ALG-132 — Price-Time Limit Order Book Matching Engine

**ID:** `alg_132_limit_order_book_matching_engine` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Implement a price-time-priority limit order book supporting limit and market orders, partial fills, cancellations, best bid/ask quotes, and trade printing.

- **Core Concepts:** Limit order book, price-time priority, FIFO queues, market orders, partial fills, spread, cancellation.
- **Stretch:** Add order modification, self-trade prevention, auction uncrossing, and deterministic feed replay.
- **Architecture:** OrderBook keeps BTreeMap price levels for bids and asks, each holding a VecDeque of orders in time priority; best_bid/best_ask read level extremes. limit_order crosses the opposite side while prices match, printing trades at the resting order's price and partially filling orders before resting remaining quantity; market_order crosses any available price; cancel removes a resting order by id.
- **Starter / Tests / Reference:** [`templates/alg/alg_132_limit_order_book_matching_engine.rs`](../templates/alg/alg_132_limit_order_book_matching_engine.rs) · [`tests/alg/alg_132_limit_order_book_matching_engine.rs`](../tests/alg/alg_132_limit_order_book_matching_engine.rs) · [`solutions/alg/alg_132_limit_order_book_matching_engine.rs`](../solutions/alg/alg_132_limit_order_book_matching_engine.rs)

### Exercises

1. Test crossing orders, partial fills, multi-level sweeps, and cancels by id.
2. Add modify/cancel-replace and document queue-position rules.
3. Replay a deterministic order feed and verify invariants (no crossed book, non-negative quantities).
4. Implement a call auction uncrossing at market open.

### Progressive Hints

<details><summary>Hint 1</summary>

Match incoming orders against the best opposite price while prices cross; the trade price is the resting order's price.

</details>
<details><summary>Hint 2</summary>

Use BTreeMap for ordered price levels and VecDeque per level for FIFO time priority.

</details>
<details><summary>Hint 3</summary>

A partially filled incoming order rests with its remaining quantity; a market order remainder is discarded.

</details>

### References

- L. Harris, Trading and Exchanges: Market Microstructure for Practitioners (Oxford University Press, 2003)
- B. Biais, L. Glosten & C. Spatt, Market Microstructure: A Survey of Microfoundations, Empirical Results, and Policy Implications (Journal of Financial Markets, 2005)
- R. Cont, S. Stoikov & R. Talreja, A Stochastic Model for Order Book Dynamics (Operations Research, 2010)

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-132 && ./catalogue/project_grader/pgrade grade --project ALG-132`

---
<a id="alg-133-monte-carlo-options-with-antithetic-control-variates"></a>

## ALG-133 — Monte Carlo Options with Antithetic & Control Variates

**ID:** `alg_133_monte_carlo_options_antithetic_control_variates` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Price European call options with Black-Scholes, plain Monte Carlo, antithetic variates, and stock-price control variates, reporting estimate and standard error.

- **Core Concepts:** Geometric Brownian motion, Black-Scholes formula, Monte Carlo standard error, antithetic variates, control variates, LCG and Box-Muller normals.
- **Stretch:** Add Brownian-bridge path simulation, importance sampling, and variance-reduction comparisons across strikes.
- **Architecture:** Lcg provides deterministic uniform and Box-Muller normal draws. black_scholes_call computes the analytic price via a normal CDF approximation. mc_call simulates discounted terminal payoffs and returns mean/standard error; mc_call_antithetic averages paired plus/minus z paths; mc_call_control_variate regresses out the terminal stock price against its known expectation and returns the adjusted mean/SE.
- **Starter / Tests / Reference:** [`templates/alg/alg_133_monte_carlo_options_antithetic_control_variates.rs`](../templates/alg/alg_133_monte_carlo_options_antithetic_control_variates.rs) · [`tests/alg/alg_133_monte_carlo_options_antithetic_control_variates.rs`](../tests/alg/alg_133_monte_carlo_options_antithetic_control_variates.rs) · [`solutions/alg/alg_133_monte_carlo_options_antithetic_control_variates.rs`](../solutions/alg/alg_133_monte_carlo_options_antithetic_control_variates.rs)

### Exercises

1. Verify Black-Scholes against put-call parity and known textbook values.
2. Quantify variance reduction as a function of sample size for both methods.
3. Add importance sampling for deep out-of-the-money options.
4. Compare convergence to the analytic closed form for 1k to 1M simulated paths.

### Progressive Hints

<details><summary>Hint 1</summary>

Terminal GBM price: S_T = S * exp((r - 0.5*sigma^2)*T + sigma*sqrt(T)*Z).

</details>
<details><summary>Hint 2</summary>

Antithetic pairs use Z and -Z; compute standard error on the pair averages.

</details>
<details><summary>Hint 3</summary>

Control-variate coefficient beta = Cov(Y, X)/Var(X); adjusted Y' = Y - beta*(X - E[X]).

</details>

### References

- J. C. Hull, Options, Futures, and Other Derivatives (Pearson)
- P. Glasserman, Monte Carlo Methods in Financial Engineering (Springer, 2003)
- A. B. Owen, Monte Carlo Theory, Methods and Examples (open textbook, 2013)

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-133 && ./catalogue/project_grader/pgrade grade --project ALG-133`

---
<a id="alg-134-cart-decision-trees-random-forests"></a>

## ALG-134 — CART Decision Trees & Random Forests

**ID:** `alg_134_cart_decision_tree_random_forest` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Train CART classification trees with Gini impurity and minimum-leaf-constrained threshold splits, then build bootstrap and feature-bagged random forests with majority voting.

- **Core Concepts:** CART, Gini impurity, recursive partitioning, threshold search, bootstrap sampling, feature bagging, ensemble voting.
- **Stretch:** Add regression trees, cost-complexity pruning, out-of-bag error, and feature importance.
- **Architecture:** TreeNode is a Leaf or Split(feature, threshold, left, right). build sorts candidate thresholds per feature and picks the split maximizing Gini decrease subject to min_leaf on each side, recursing until max_depth or purity. RandomForest fits n_trees trees on bootstrap samples with a random subset of about sqrt(d) features using a seeded LCG for determinism, and predicts by majority vote.
- **Starter / Tests / Reference:** [`templates/alg/alg_134_cart_decision_tree_random_forest.rs`](../templates/alg/alg_134_cart_decision_tree_random_forest.rs) · [`tests/alg/alg_134_cart_decision_tree_random_forest.rs`](../tests/alg/alg_134_cart_decision_tree_random_forest.rs) · [`solutions/alg/alg_134_cart_decision_tree_random_forest.rs`](../solutions/alg/alg_134_cart_decision_tree_random_forest.rs)

### Exercises

1. Add regression trees using MSE and compare with classification trees on synthetic data.
2. Implement out-of-bag accuracy estimation.
3. Test pruning strategies to reduce overfitting on noisy datasets.
4. Draw decision boundaries for 2D datasets and verify feature subsampling behavior.

### Progressive Hints

<details><summary>Hint 1</summary>

For each feature, sort unique values and test midpoints between adjacent values.

</details>
<details><summary>Hint 2</summary>

Split gain = parent_gini - weighted_average(child_gini); require at least min_leaf samples on both sides.

</details>
<details><summary>Hint 3</summary>

Random forest uses bootstrap row sampling plus per-tree feature subsampling; aggregate with majority vote.

</details>

### References

- L. Breiman, J. H. Friedman, R. A. Olshen & C. J. Stone, Classification and Regression Trees (Wadsworth, 1984)
- L. Breiman, Random Forests (Machine Learning, 2001)
- T. Hastie, R. Tibshirani & J. Friedman, The Elements of Statistical Learning (Springer)

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-134 && ./catalogue/project_grader/pgrade grade --project ALG-134`

---
<a id="alg-135-logisticsoftmax-regression-classification-metrics"></a>

## ALG-135 — Logistic/Softmax Regression & Classification Metrics

**ID:** `alg_135_softmax_logistic_regression_metrics` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Fit binary logistic regression and multiclass softmax regression by gradient descent with L2 regularization, and compute accuracy, log loss, ROC AUC, and confusion matrices.

- **Core Concepts:** Sigmoid, softmax, cross-entropy, gradient descent, L2 regularization, log loss, ROC AUC, confusion matrix.
- **Stretch:** Add precision/recall/F1, one-vs-rest AUC, and Newton/IRLS optimization.
- **Architecture:** LogisticRegression stores weights and bias and fits via full-batch gradient descent on binary cross-entropy with L2 penalty; predict_proba applies the sigmoid. SoftmaxRegression stores per-class weight vectors and biases and fits with softmax cross-entropy gradients. Metrics include accuracy, clipped log_loss, pairwise ROC AUC with ties counted as 0.5, and a classes by classes confusion matrix.
- **Starter / Tests / Reference:** [`templates/alg/alg_135_softmax_logistic_regression_metrics.rs`](../templates/alg/alg_135_softmax_logistic_regression_metrics.rs) · [`tests/alg/alg_135_softmax_logistic_regression_metrics.rs`](../tests/alg/alg_135_softmax_logistic_regression_metrics.rs) · [`solutions/alg/alg_135_softmax_logistic_regression_metrics.rs`](../solutions/alg/alg_135_softmax_logistic_regression_metrics.rs)

### Exercises

1. Generate linearly separable and noisy datasets and track accuracy over epochs.
2. Add mini-batch SGD and compare convergence with full-batch gradient descent.
3. Implement precision, recall, F1, and per-class one-vs-rest AUC.
4. Use Newton's method (IRLS) for logistic regression and compare iterations to gradient descent.

### Progressive Hints

<details><summary>Hint 1</summary>

Sigmoid gradient for logistic regression is (sigmoid(z) - y) * x; average gradients over samples.

</details>
<details><summary>Hint 2</summary>

Stabilize softmax by subtracting max(logits) before exponentiating.

</details>
<details><summary>Hint 3</summary>

ROC AUC is the fraction of (positive, negative) pairs where score_pos > score_neg, with ties contributing 0.5.

</details>

### References

- D. W. Hosmer, S. Lemeshow & R. X. Sturdivant, Applied Logistic Regression (Wiley)
- C. M. Bishop, Pattern Recognition and Machine Learning (Springer, 2006)
- T. Fawcett, An Introduction to ROC Analysis (Pattern Recognition Letters, 2006)

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-135 && ./catalogue/project_grader/pgrade grade --project ALG-135`

---
<a id="alg-136-pca-whitening-via-jacobi-eigendecomposition"></a>

## ALG-136 — PCA & Whitening via Jacobi Eigendecomposition

**ID:** `alg_136_pca_whitening_eigendecomposition` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Compute principal components from a mean-centered covariance matrix with Jacobi rotations, project and reconstruct data, and produce whitened features.

- **Core Concepts:** Covariance matrix, Jacobi eigenvalue algorithm, eigenvectors, explained variance, projection, reconstruction, whitening.
- **Stretch:** Add probabilistic PCA, robust covariance estimation, and ZCA sphering comparison.
- **Architecture:** Pca::fit computes the centered covariance matrix, runs cyclic Jacobi rotations on the symmetric matrix to obtain eigenvalues and eigenvectors sorted descending, and keeps the top n_components. transform projects centered rows onto components; inverse_transform reconstructs; whitened_transform divides component scores by sqrt(explained_variance); explained_variance_ratio normalizes by total variance.
- **Starter / Tests / Reference:** [`templates/alg/alg_136_pca_whitening_eigendecomposition.rs`](../templates/alg/alg_136_pca_whitening_eigendecomposition.rs) · [`tests/alg/alg_136_pca_whitening_eigendecomposition.rs`](../tests/alg/alg_136_pca_whitening_eigendecomposition.rs) · [`solutions/alg/alg_136_pca_whitening_eigendecomposition.rs`](../solutions/alg/alg_136_pca_whitening_eigendecomposition.rs)

### Exercises

1. Verify reconstruction error decreases as components increase and reaches zero with all components.
2. Compare Jacobi eigendecomposition against power iteration and QR on small matrices.
3. Test PCA on correlated 2D Gaussian data and check the whitened covariance is identity.
4. Add a streaming/incremental covariance update variant.

### Progressive Hints

<details><summary>Hint 1</summary>

Compute covariance as the sum of centered outer products divided by n-1.

</details>
<details><summary>Hint 2</summary>

Jacobi rotation for a symmetric matrix: theta from atan2(2*a_pq, a_qq - a_pp); apply the Givens rotation to rows/columns and accumulate into V.

</details>
<details><summary>Hint 3</summary>

Whiten by dividing each projected coordinate by sqrt(lambda_i).

</details>

### References

- I. T. Jolliffe, Principal Component Analysis (Springer, 2002)
- G. H. Golub & C. F. Van Loan, Matrix Computations (Johns Hopkins University Press, 2013)
- C. M. Bishop, Pattern Recognition and Machine Learning (Springer, 2006)

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-136 && ./catalogue/project_grader/pgrade grade --project ALG-136`

---
<a id="alg-137-value-iteration-q-learning-sarsa"></a>

## ALG-137 — Value Iteration, Q-Learning & SARSA

**ID:** `alg_137_q_learning_sarsa_value_iteration` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Solve deterministic gridworld MDPs with value iteration and tabular Q-learning/SARSA, evaluating greedy policies and comparing them to shortest paths.

- **Core Concepts:** Markov decision processes, Bellman optimality, value iteration, Q-learning, SARSA, epsilon-greedy exploration, greedy policy.
- **Stretch:** Add stochastic transitions, eligibility traces (Q(lambda)/SARSA(lambda)), and function approximation.
- **Architecture:** GridWorld defines deterministic moves with walls, a goal state, -1 step reward, and gamma. value_iteration sweeps Bellman backups to convergence; best_policy greedily selects actions from values and greedy_rollout executes a policy; shortest_path_len provides a BFS baseline. q_learning updates toward r + gamma*max Q(s', .), while sarsa updates toward r + gamma*Q(s', a') using the next epsilon-greedy action with deterministic LCG exploration.
- **Starter / Tests / Reference:** [`templates/alg/alg_137_q_learning_sarsa_value_iteration.rs`](../templates/alg/alg_137_q_learning_sarsa_value_iteration.rs) · [`tests/alg/alg_137_q_learning_sarsa_value_iteration.rs`](../tests/alg/alg_137_q_learning_sarsa_value_iteration.rs) · [`solutions/alg/alg_137_q_learning_sarsa_value_iteration.rs`](../solutions/alg/alg_137_q_learning_sarsa_value_iteration.rs)

### Exercises

1. Plot learning curves across episodes and compare Q-learning and SARSA on a cliff-like grid.
2. Add stochastic wind/slip transitions and verify convergence to the optimal policy.
3. Implement expected SARSA and double Q-learning.
4. Visualize value functions and greedy policies for multiple gamma values.

### Progressive Hints

<details><summary>Hint 1</summary>

Bellman backup: V(s) = max_a [r + gamma * V(s')] with V(goal) = 0.

</details>
<details><summary>Hint 2</summary>

Q-learning is off-policy: its target uses max over next actions; SARSA is on-policy: its target uses the next action actually selected.

</details>
<details><summary>Hint 3</summary>

Use epsilon-greedy selection with a seeded LCG so runs are reproducible.

</details>

### References

- R. S. Sutton & A. G. Barto, Reinforcement Learning: An Introduction (MIT Press, 2nd ed., 2018)
- R. Bellman, Dynamic Programming (Princeton University Press, 1957)
- C. J. C. H. Watkins & P. Dayan, Q-learning (Machine Learning, 1992)

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-137 && ./catalogue/project_grader/pgrade grade --project ALG-137`

---
<a id="alg-138-gaussian-mixture-models-with-expectation-maximization"></a>

## ALG-138 — Gaussian Mixture Models with Expectation-Maximization

**ID:** `alg_138_gaussian_mixture_em` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Fit diagonal-covariance Gaussian mixture models with the EM algorithm, compute per-component responsibilities, predict cluster assignments, and evaluate log-likelihood.

- **Core Concepts:** Mixture of Gaussians, expectation-maximization, log-sum-exp responsibilities, M-step parameter updates, likelihood monotonicity.
- **Stretch:** Add full covariance matrices, K-means++ initialization, and model selection via BIC/AIC.
- **Architecture:** GaussianMixture stores mixing weights, component means, and diagonal variances. fit initializes means from spaced samples and global variances, then alternates E-step responsibilities computed in log space via log-sum-exp and M-step updates of weights, means, and variances with variance floors; empty components are re-seeded. predict returns the highest-responsibility component and log_likelihood sums marginal log densities.
- **Starter / Tests / Reference:** [`templates/alg/alg_138_gaussian_mixture_em.rs`](../templates/alg/alg_138_gaussian_mixture_em.rs) · [`tests/alg/alg_138_gaussian_mixture_em.rs`](../tests/alg/alg_138_gaussian_mixture_em.rs) · [`solutions/alg/alg_138_gaussian_mixture_em.rs`](../solutions/alg/alg_138_gaussian_mixture_em.rs)

### Exercises

1. Verify log-likelihood is non-decreasing across EM iterations on synthetic clusters.
2. Compare random initialization versus K-means++ initialization convergence.
3. Add full covariance support and test on elongated clusters.
4. Use BIC/AIC to select the number of components on generated datasets.

### Progressive Hints

<details><summary>Hint 1</summary>

E-step responsibility for component k is proportional to pi_k * N(x | mu_k, var_k); compute in log space to avoid underflow.

</details>
<details><summary>Hint 2</summary>

M-step: pi_k = sum_i r_ik / N, mu_k = sum_i r_ik x_i / sum_i r_ik, var_k = sum_i r_ik (x_i - mu_k)^2 / sum_i r_ik.

</details>
<details><summary>Hint 3</summary>

Clamp variances to a small floor to prevent collapse onto single points.

</details>

### References

- A. P. Dempster, N. M. Laird & D. B. Rubin, Maximum Likelihood from Incomplete Data via the EM Algorithm (Journal of the Royal Statistical Society B, 1977)
- C. M. Bishop, Pattern Recognition and Machine Learning, Ch. 9 (Springer, 2006)
- K. P. Murphy, Machine Learning: A Probabilistic Perspective (MIT Press, 2012)

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-138 && ./catalogue/project_grader/pgrade grade --project ALG-138`

---
<a id="alg-139-held-karp-tsp-2-opt-local-search"></a>

## ALG-139 — Held-Karp TSP & 2-Opt Local Search

**ID:** `alg_139_held_karp_tsp_two_opt` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Solve small TSP instances exactly with Held-Karp dynamic programming, construct nearest-neighbor tours, and improve tours with 2-opt reversals.

- **Core Concepts:** Traveling salesman problem, Held-Karp bitmask DP, path reconstruction, nearest-neighbor heuristic, 2-opt local search.
- **Stretch:** Add 3-opt/Lin-Kernighan moves, integer metrics, and Held-Karp pruning or memory reduction.
- **Architecture:** held_karp uses bitmask DP over subsets of vertices excluding vertex 0, storing minimal path cost ending at j plus parent pointers, then closes the tour and reconstructs the cycle. tour_length computes cyclic distance. nearest_neighbor_tour greedily visits the closest unvisited city. two_opt repeatedly tests segment reversals and accepts improving moves until no negative delta remains, keeping vertex 0 fixed.
- **Starter / Tests / Reference:** [`templates/alg/alg_139_held_karp_tsp_two_opt.rs`](../templates/alg/alg_139_held_karp_tsp_two_opt.rs) · [`tests/alg/alg_139_held_karp_tsp_two_opt.rs`](../tests/alg/alg_139_held_karp_tsp_two_opt.rs) · [`solutions/alg/alg_139_held_karp_tsp_two_opt.rs`](../solutions/alg/alg_139_held_karp_tsp_two_opt.rs)

### Exercises

1. Compare Held-Karp against brute-force permutations for n <= 8.
2. Measure the gap between nearest-neighbor+2-opt and exact optima on random Euclidean instances.
3. Add capacity constraints for a small VRP or multiple-TSP variant.
4. Implement Held-Karp with rolling subset layers to reduce memory.

### Progressive Hints

<details><summary>Hint 1</summary>

DP state dp[mask][j] = minimum cost to start at 0, visit exactly mask, and end at j; transition to unvisited k with +dist[j][k].

</details>
<details><summary>Hint 2</summary>

Answer = min_j dp[(1<<n)-2][j] + dist[j][0]; mask excludes vertex 0 to halve states.

</details>
<details><summary>Hint 3</summary>

2-opt delta for reversing order[i..=j]: d(a,c) + d(b,d) - d(a,b) - d(c,d).

</details>

### References

- M. Held & R. M. Karp, A Dynamic Programming Approach to Sequencing Problems (Journal of the Society for Industrial and Applied Mathematics, 1962)
- G. A. Croes, A Method for Solving Traveling-Salesman Problems (Operations Research, 1958)
- D. L. Applegate, R. E. Bixby, V. Chvátal & W. J. Cook, The Traveling Salesman Problem: A Computational Study (Princeton University Press, 2006)

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-139 && ./catalogue/project_grader/pgrade grade --project ALG-139`

---
<a id="alg-140-sweep-line-segment-intersection-reporting"></a>

## ALG-140 — Sweep-Line Segment Intersection Reporting

**ID:** `alg_140_sweep_line_segment_intersections` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Detect general segment intersections with a robust orientation predicate and report all orthogonal horizontal/vertical intersections with a sweep line and active interval structure.

- **Core Concepts:** Computational geometry, orientation predicate, segment intersection, sweep line, event ordering, active interval queries.
- **Stretch:** Add Bentley-Ottmann general sweep reporting and handle collinear overlaps and duplicate events robustly.
- **Architecture:** segments_intersect uses orientation tests with epsilon tolerance and on-segment bounding checks to handle proper crossings, endpoint touches, and collinear overlap. orthogonal_intersections creates Add/Remove events for horizontal segments and Query events for verticals, sorts by x with Add before Query before Remove, maintains active horizontal y coordinates in a BTreeMap keyed by scaled y, and range-queries vertical spans; results are sorted and deduped.
- **Starter / Tests / Reference:** [`templates/alg/alg_140_sweep_line_segment_intersections.rs`](../templates/alg/alg_140_sweep_line_segment_intersections.rs) · [`tests/alg/alg_140_sweep_line_segment_intersections.rs`](../tests/alg/alg_140_sweep_line_segment_intersections.rs) · [`solutions/alg/alg_140_sweep_line_segment_intersections.rs`](../solutions/alg/alg_140_sweep_line_segment_intersections.rs)

### Exercises

1. Fuzz-test segments_intersect against an exact rational orientation implementation.
2. Extend orthogonal_intersections to report intersection coordinates and handle duplicates.
3. Implement full Bentley-Ottmann for arbitrary segment orientations and compare with brute force.
4. Benchmark sweep-line versus brute force on 10k orthogonal segments.

### Progressive Hints

<details><summary>Hint 1</summary>

Two segments intersect properly when orientation signs are opposite on both pairs; also test endpoint/collinear cases with on-segment bounding boxes.

</details>
<details><summary>Hint 2</summary>

Event order at equal x must be Add, then Query, then Remove so endpoint touches are reported.

</details>
<details><summary>Hint 3</summary>

The sweep-line active set stores horizontal segments by y; each vertical reports active segments with y in [y1, y2].

</details>

### References

- J. L. Bentley & T. A. Ottmann, Algorithms for Reporting and Counting Geometric Intersections (IEEE Transactions on Computers, 1979)
- M. de Berg, O. Cheong, M. van Kreveld & M. Overmars, Computational Geometry: Algorithms and Applications (Springer)
- T. H. Cormen, C. E. Leiserson, R. L. Rivest & C. Stein, Introduction to Algorithms, Ch. 33 (MIT Press)

**Try it:** `./catalogue/project_grader/pgrade init --project ALG-140 && ./catalogue/project_grader/pgrade grade --project ALG-140`

---
