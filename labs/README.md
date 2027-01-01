# Rust labs — offline, dependency-free learning ladders

Hands-on Rust labs that accompany the catalogue primers and power the Web Studio
**Labs** view. Every crate in this folder uses **stable Rust and pure `std`**:
no network, no third-party crates, no hidden setup. Each module is a small,
self-contained exercise whose `#[cfg(test)]` suite doubles as the contract.

This folder contains **15 crates, 9 tracks and 44 labs (129 unit tests)**.
[`labs.json`](labs.json) turns every module into a lab card with a summary,
concepts, run command, challenge and hints. The studio merges it with
[`ml-labs/labs.json`](../ml-labs/labs.json), adding 3 crates, 4 tracks and 16
labs for a total of **18 crates, 13 tracks and 60 labs**; the companion ML/LLM
systems track lives in [`ml-labs/README.md`](../ml-labs/README.md).

Newer tracks 12–13 cover [`systems-emulation-lab/`](systems-emulation-lab/),
[`distributed-systems-lab/`](distributed-systems-lab/),
[`databases-lab/`](databases-lab/) and
[`ml-finance-lab/`](ml-finance-lab/) — from a mini RV32I/ELF toolchain and
CRDTs to B+ trees, WAL recovery, decision trees and a limit order book.

## Crates at a glance

| Crate | Directory | Tests | Modules (labs) | What it teaches | Companion primer |
| :--- | :--- | :---: | :--- | :--- | :--- |
| `llm-ai-crash-lab` | [`llm-ai-crash/`](llm-ai-crash/) | 35 | `search`, `perceptron`, `mlp`, `ngram`, `attention`, `transformer`, `lora`, `alignment`, `frontier` | BFS/A*/minimax → perceptron → backprop XOR → bigram LM → causal attention → tiny GPT → LoRA → DPO/GRPO/PPO → scaling laws, pass@k, diffusion | [21 — LLM & AI crash course](../catalogue/primers/21_llm_ai_crash_course.md) |
| `networking-crash-lab` | [`networking-crash/`](networking-crash/) | 36 | `encoding`, `checksum`, `packet`, `routing`, `reliability`, `congestion`, `http`, `dns`, `frontier` | IPv4/CIDR/varints → checksums → IPv4/UDP/TCP headers → LPM trie + Dijkstra → ARQ → Reno/RTO → HTTP/1.1 + HPACK → DNS compression → QUIC/BBR/HRW | [22 — Networking crash course](../catalogue/primers/22_networking_crash_course.md) |
| `quant-finance-lab` | [`quant-finance-lab/`](quant-finance-lab/) | 4 | `options`, `risk` | Black-Scholes call/put parity, CRR American puts; historical VaR/ES, drawdown, portfolio variance | [29 — Finance & quantitative systems](../catalogue/primers/29_finance_quantitative_systems.md) |
| `physics-sim-lab` | [`physics-sim-lab/`](physics-sim-lab/) | 4 | `integrators`, `quantum` | Velocity Verlet + harmonic energy, Lennard-Jones potential/force; real-amplitude statevector, H/X/CNOT, Bell state | [30 — Physics & scientific simulation](../catalogue/primers/30_physics_scientific_simulation.md) |
| `math-numeric-lab` | [`math-numeric-lab/`](math-numeric-lab/) | 4 | `linalg`, `number` | Dense matmul and partial-pivoting Gaussian solve; Euclidean GCD, mod-pow, trial primality and factorization | [31 — Mathematics & numerical computing](../catalogue/primers/31_mathematics_numerical_computing.md) |
| `arch-sim-lab` | [`arch-sim-lab/`](arch-sim-lab/) | 4 | `cache`, `branch` | Set-associative LRU cache simulator; 2-bit bimodal branch predictor and accuracy tracking | [41 — Computer architecture & performance](../catalogue/primers/41_computer_architecture_performance.md) |
| `pqc-lab` | [`pqc-lab/`](pqc-lab/) | 5 | `lwe`, `merkle` | Toy Regev-style LWE over q = 97; hash-based Merkle trees, authentication paths and tamper/index rejection (toy parameters, not secure) | [42 — Post-quantum cryptography](../catalogue/primers/42_post_quantum_cryptography.md) |
| `chem-mol-lab` | [`chem-mol-lab/`](chem-mol-lab/) | 4 | `formula`, `thermo` | Recursive-descent chemical formula parser + molar mass; ideal gas, Gibbs energy, equilibrium and Arrhenius kinetics | [44 — Chemistry, materials & molecular](../catalogue/primers/44_chemistry_materials_molecular.md) |
| `econ-game-lab` | [`econ-game-lab/`](econ-game-lab/) | 4 | `games`, `auctions` | 2×2 pure/mixed Nash equilibria; Vickrey second-price auction with reserve and truthful-bidding utility | [45 — Economics, game theory & mechanism design](../catalogue/primers/45_economics_game_theory_mechanism.md) |
| `mvcc-txn-lab` | [`mvcc-txn-lab/`](mvcc-txn-lab/) | 4 | `mvcc`, `scheduler` | Snapshot-isolated versioned key-value store; conflict graph, cycle detection and serialization order | [26 — Database internals](../catalogue/primers/26_database_internals.md) |
| `nlp-search-lab` | [`nlp-search-lab/`](nlp-search-lab/) | 4 | `bm25`, `kg` | Tokenization, inverted index and BM25 ranking; RDF-style triple store, pattern queries and cycle-safe transitive closure | [46 — Linguistics, NLP & knowledge](../catalogue/primers/46_linguistics_nlp_knowledge.md) |
| `systems-emulation-lab` | [`systems-emulation-lab/`](systems-emulation-lab/) | 5 | `riscv`, `elf` | Mini RV32I subset executor (ADDI/ADD/SUB/BNE/JAL/LW/SW/ECALL); bounds-checked ELF64 header/table-range parser | [41 — Computer architecture & performance](../catalogue/primers/41_computer_architecture_performance.md) |
| `distributed-systems-lab` | [`distributed-systems-lab/`](distributed-systems-lab/) | 4 | `crdt`, `vector_clock` | G-Counter and LWW-Register CRDT merges; vector clocks, happens-before and concurrency detection | [25 — Distributed systems & consensus](../catalogue/primers/25_distributed_systems_consensus.md) |
| `databases-lab` | [`databases-lab/`](databases-lab/) | 6 | `bptree`, `wal` | Split-capable B+ tree with linked-leaf range scans; ARIES-style WAL redo/undo with CLRs and undo chains | [26 — Database internals](../catalogue/primers/26_database_internals.md) |
| `ml-finance-lab` | [`ml-finance-lab/`](ml-finance-lab/) | 6 | `cart`, `orderbook` | CART classification tree + bootstrap/feature-bagged random forest; price-time priority limit order book | [34 — Data engineering & analytics](../catalogue/primers/34_data_engineering_analytics.md) and [29 — Finance & quantitative systems](../catalogue/primers/29_finance_quantitative_systems.md) |

## Test commands

Run a crate's whole suite from the repository root:

```bash
# Crash-course ladders
cargo test --offline --manifest-path labs/llm-ai-crash/Cargo.toml
cargo test --offline --manifest-path labs/networking-crash/Cargo.toml

# Applied finance, science and math
cargo test --offline --manifest-path labs/quant-finance-lab/Cargo.toml
cargo test --offline --manifest-path labs/physics-sim-lab/Cargo.toml
cargo test --offline --manifest-path labs/math-numeric-lab/Cargo.toml
cargo test --offline --manifest-path labs/chem-mol-lab/Cargo.toml
cargo test --offline --manifest-path labs/econ-game-lab/Cargo.toml
cargo test --offline --manifest-path labs/nlp-search-lab/Cargo.toml

# Architecture, systems and security
cargo test --offline --manifest-path labs/arch-sim-lab/Cargo.toml
cargo test --offline --manifest-path labs/pqc-lab/Cargo.toml
cargo test --offline --manifest-path labs/systems-emulation-lab/Cargo.toml

# Distributed systems, databases and applied ML/finance
cargo test --offline --manifest-path labs/distributed-systems-lab/Cargo.toml
cargo test --offline --manifest-path labs/mvcc-txn-lab/Cargo.toml
cargo test --offline --manifest-path labs/databases-lab/Cargo.toml
cargo test --offline --manifest-path labs/ml-finance-lab/Cargo.toml
```

Each module/lab can be run on its own by passing the module name as a test
filter (matching the command stored in [`labs.json`](labs.json)):

```bash
cargo test --offline --manifest-path labs/llm-ai-crash/Cargo.toml perceptron
cargo test --offline --manifest-path labs/networking-crash/Cargo.toml congestion
cargo test --offline --manifest-path labs/databases-lab/Cargo.toml bptree
cargo test --offline --manifest-path labs/systems-emulation-lab/Cargo.toml elf
cargo test --offline --manifest-path labs/pqc-lab/Cargo.toml merkle
cargo test --offline --manifest-path labs/ml-finance-lab/Cargo.toml orderbook
```

## Tracks and lab map

The 44 local labs are grouped into 9 tracks (merged studio numbering starts at
track 5 because `ml-labs` contributes tracks 1–4). Every lab ID below is the
card ID in [`labs.json`](labs.json).

### Track 5 · AI & LLM crash course — `llm-crash` (9 labs)

| Lab ID | Module | Exercise |
| :--- | :--- | :--- |
| `ai-search` | `search` | BFS shortest paths, A* on a grid, minimax + alpha-beta tic-tac-toe |
| `ai-perceptron` | `perceptron` | Step activation, mistake-driven update, AND/OR learned, XOR impossible |
| `ai-mlp` | `mlp` | 2-2-1 forward pass, chain-rule gradients, SGD and finite-difference check on XOR |
| `ai-ngram` | `ngram` | Laplace-smoothed bigram LM, perplexity, greedy and temperature sampling |
| `ai-attention` | `attention` | Numerically stable softmax, scaled dot products, causal mask, weighted values |
| `ai-transformer` | `transformer` | Embeddings, RMSNorm, causal attention residual, SwiGLU MLP, LM head, greedy decode |
| `ai-lora` | `lora` | Low-rank ΔW = (α/r)BA, forward, merge/unmerge, trainable parameter savings |
| `ai-alignment` | `alignment` | Cross-entropy, DPO loss/margin, GRPO advantages, PPO clipping, k3 KL objective |
| `ai-frontier` | `frontier` | Chinchilla allocation, pass@k, DDPM schedule/reverse mean, majority-vote self-consistency |

### Track 6 · Networking crash course — `networking` (9 labs)

| Lab ID | Module | Exercise |
| :--- | :--- | :--- |
| `net-encoding` | `encoding` | IPv4 parse/format, CIDR prefix match, hex, unsigned LEB128 varints |
| `net-checksum` | `checksum` | RFC 1071 Internet checksum, CRC-32 and CRC-32C check values |
| `net-packet` | `packet` | IPv4/UDP/TCP headers, pseudo-header checksums, tamper rejection |
| `net-routing` | `routing` | Longest-prefix-match binary trie, Dijkstra link-state distances |
| `net-reliability` | `reliability` | Go-Back-N lossy-channel simulator, selective-repeat receive buffer |
| `net-congestion` | `congestion` | TCP Reno slow start/avoidance/fast recovery/timeout, Jacobson/Karels RTO |
| `net-http` | `http` | HTTP/1.1 request parser, chunked transfer + trailers, HPACK integers/static table |
| `net-dns` | `dns` | Wire names, compression pointers with loop guard, query/response packets |
| `net-frontier` | `frontier` | QUIC packet-number reconstruction, BBR max-bw/pacing/cwnd, rendezvous hashing |

### Track 7 · Quantitative finance — `quant` (2 labs)

| Lab ID | Module | Exercise |
| :--- | :--- | :--- |
| `quant-options` | `options` | Normal CDF, Black-Scholes call/put + parity, CRR American put |
| `quant-risk` | `risk` | Historical VaR/Expected Shortfall, max drawdown, portfolio variance |

### Track 8 · Physics & math numeric — `physics-math` (4 labs)

| Lab ID | Module | Exercise |
| :--- | :--- | :--- |
| `phys-integrators` | `integrators` | Symplectic velocity Verlet, harmonic energy, Lennard-Jones potential/force |
| `phys-quantum` | `quantum` | Real-amplitude statevector, H/X/CNOT gates, Bell-state correlations |
| `math-linalg` | `linalg` | Dense matrix multiplication, partial-pivoting Gaussian solve, singular detection |
| `math-number` | `number` | Euclidean GCD, modular exponentiation with u128 safety, primality, factorization |

### Track 9 · Architecture, performance & PQC — `arch-pqc` (4 labs)

| Lab ID | Module | Exercise |
| :--- | :--- | :--- |
| `arch-cache` | `cache` | Set-associative cache with block alignment, true LRU eviction, hit rate |
| `arch-branch` | `branch` | 2-bit saturating-counter bimodal branch predictor and accuracy tracker |
| `pqc-lwe` | `lwe` | Toy Regev LWE keygen/encrypt/decrypt over q = 97, noise tolerance |
| `pqc-merkle` | `merkle` | Merkle tree root, authentication paths, tamper and index-range rejection |

### Track 10 · Chemistry, economics & markets — `science-markets` (4 labs)

| Lab ID | Module | Exercise |
| :--- | :--- | :--- |
| `chem-formula` | `formula` | Recursive-descent formula parser with groups, molar mass, malformed input rejection |
| `chem-thermo` | `thermo` | Ideal gas law, Gibbs free energy, equilibrium constant, Arrhenius rate |
| `econ-games` | `games` | Pure Nash search and mixed-strategy indifference for 2×2 games |
| `econ-auctions` | `auctions` | Second-price Vickrey auction with reserve; truthful bidding maximizes utility |

### Track 11 · Transactions & language — `transactions-language` (4 labs)

| Lab ID | Module | Exercise |
| :--- | :--- | :--- |
| `mvcc-snapshot` | `mvcc` | Versioned store with fixed snapshot reads that hide later commits |
| `txn-scheduler` | `scheduler` | Conflict graph from read/write conflicts, cycle detection, Kahn serial order |
| `nlp-bm25` | `bm25` | Tokenizer, inverted index with term frequencies, BM25 ranking |
| `nlp-kg` | `kg` | RDF-style triple store, wildcard pattern queries, cycle-safe transitive closure |

### Track 12 · Systems emulation & distributed — `systems-dist` (4 labs)

| Lab ID | Module | Exercise |
| :--- | :--- | :--- |
| `sys-riscv` | `riscv` | Encode/execute RV32I subset with little-endian memory and x0 hardwired to zero |
| `sys-elf` | `elf` | Parse/validate ELF64 header + program/section table ranges with checked arithmetic |
| `dist-crdt` | `crdt` | G-Counter and LWW-Register state merges (commutative, associative, idempotent) |
| `dist-clock` | `vector_clock` | Tick, merge, happens-before and concurrent-event detection |

### Track 13 · Databases & applied ML/finance — `db-ml-fin` (4 labs)

| Lab ID | Module | Exercise |
| :--- | :--- | :--- |
| `db-bptree` | `bptree` | B+ tree splits, duplicate-key updates, linked-leaf range scans and counts |
| `db-wal` | `wal` | Analysis/redo/undo over a WAL, CLRs and undo_next chains, page LSN checks |
| `ml-cart` | `cart` | Gini CART splits, depth/min-leaf controls, deterministic random forest |
| `ml-orderbook` | `orderbook` | Price-time FIFO matching, limit/market orders, partial fills, cancellations |

## How these labs connect to primers and learning paths

- **Start with the map.** [Primer 08 — Rust self-study path](../catalogue/primers/08_rust_self_study_path.md)
  and [`ROADMAP.md`](../ROADMAP.md) place these crates next to the wider Rust
  curriculum. Each crate's `src/lib.rs` doc comment also names its companion
  primer, and every lab card in [`labs.json`](labs.json) carries a `primer` slug
  linking to that article in the Web Studio.
- **Crash-course ladders.** Read [Primer 21](../catalogue/primers/21_llm_ai_crash_course.md)
  or [Primer 22](../catalogue/primers/22_networking_crash_course.md) one section
  at a time and complete the matching stage. After Primer 21, continue into
  [ml-labs](../ml-labs/README.md) and Primers
  [18](../catalogue/primers/18_frontier_ml_llm.md),
  [19](../catalogue/primers/19_deepseek_innovations.md) and
  [20](../catalogue/primers/20_rust_ml_candle_burn.md).
- **Systems path.** Pair
  [Primer 41 — architecture](../catalogue/primers/41_computer_architecture_performance.md)
  with `arch-sim-lab` and `systems-emulation-lab`, then
  [Primer 25 — distributed systems](../catalogue/primers/25_distributed_systems_consensus.md)
  with `distributed-systems-lab`, and
  [Primer 26 — database internals](../catalogue/primers/26_database_internals.md)
  with `mvcc-txn-lab` and `databases-lab`.
- **Science, math and markets path.** Use
  [Primer 31](../catalogue/primers/31_mathematics_numerical_computing.md) with
  `math-numeric-lab`, [Primer 30](../catalogue/primers/30_physics_scientific_simulation.md)
  with `physics-sim-lab`, [Primer 44](../catalogue/primers/44_chemistry_materials_molecular.md)
  with `chem-mol-lab`, [Primer 45](../catalogue/primers/45_economics_game_theory_mechanism.md)
  with `econ-game-lab`, [Primer 42](../catalogue/primers/42_post_quantum_cryptography.md)
  with `pqc-lab`, [Primer 46](../catalogue/primers/46_linguistics_nlp_knowledge.md)
  with `nlp-search-lab`, and Primers
  [29](../catalogue/primers/29_finance_quantitative_systems.md) +
  [34](../catalogue/primers/34_data_engineering_analytics.md) with
  `quant-finance-lab` and `ml-finance-lab`.

### Study loop

1. Read the primer section for the module or lab card.
2. Open the module and read its doc comment and test names before the bodies.
3. Run the module's tests to see the contract.
4. Re-implement the exercise from scratch, or extend it with the lab card's
   **Challenge** (each stage is also a card in the Web Studio **Labs** view).
5. Only then move to the next module.

The studio's Labs view renders every card from the merged
`labs.json` + `ml-labs/labs.json` dataset, including copyable run commands,
hints and direct links back to the companion primer.
