//! WebAssembly core for the rust_practice web studio.
//!
//! Embeds the same 300-project catalogue, templates, tests, reference solutions,
//! 60 primers/articles, 40 study banks, the lab crates, and the reference
//! list that power the studio and `tools/quiz_cli`. The browser calls [`api_call`]
//! with a UTF-8 JSON request and reads back a UTF-8 JSON response from linear memory.

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::cell::RefCell;
use std::sync::OnceLock;

include!(concat!(env!("OUT_DIR"), "/embedded_assets.rs"));

const PROJECTS_JSON: &str = include_str!("../../../catalogue/projects-data.json");
const REFERENCES_MD: &str = include_str!("../../../RUST_REFERENCES.md");
const INTERVIEW_QUESTIONS_MD: &str = include_str!("../../../interview/QUESTIONS.md");
const LEETCODE_FLASHCARDS_MD: &str = include_str!("../../../leetcode/FLASHCARDS.md");
const EMBEDDED_QUESTIONS_MD: &str = include_str!("../../../embedded/QUESTIONS.md");
const EMBEDDED_FLASHCARDS_MD: &str = include_str!("../../../embedded/FLASHCARDS.md");
const CATALOGUE_QUESTIONS_MD: &str = include_str!("../../../catalogue/QUESTIONS.md");
const CATALOGUE_FLASHCARDS_MD: &str = include_str!("../../../catalogue/FLASHCARDS.md");
const STUDY_FOUNDATIONS_MD: &str = include_str!("../../../study/RUST_FOUNDATIONS.md");
const STUDY_CONCURRENCY_MD: &str = include_str!("../../../study/RUST_CONCURRENCY_ASYNC.md");
const STUDY_UNSAFE_MD: &str = include_str!("../../../study/RUST_UNSAFE_FFI.md");
const STUDY_CRAFT_MD: &str = include_str!("../../../study/RUST_CRAFT.md");
const STUDY_LOW_LEVEL_MD: &str = include_str!("../../../study/STUDY_LOW_LEVEL.md");
const STUDY_GPU_MD: &str = include_str!("../../../study/GPU_KERNELS.md");
const STUDY_ML_LLM_MD: &str = include_str!("../../../study/STUDY_ML_LLM.md");
const STUDY_DEEPSEEK_MD: &str = include_str!("../../../study/STUDY_DEEPSEEK.md");
const STUDY_AI_CRASH_MD: &str = include_str!("../../../study/AI_CRASH.md");
const STUDY_NETWORKING_MD: &str = include_str!("../../../study/NETWORKING.md");
const STUDY_COMPILERS_MD: &str = include_str!("../../../study/COMPILERS.md");
const STUDY_OS_MD: &str = include_str!("../../../study/OPERATING_SYSTEMS.md");
const STUDY_DISTRIBUTED_MD: &str = include_str!("../../../study/DISTRIBUTED_SYSTEMS.md");
const STUDY_DATABASES_MD: &str = include_str!("../../../study/DATABASES.md");
const STUDY_SECURITY_MD: &str = include_str!("../../../study/CRYPTOGRAPHY_SECURITY.md");
const STUDY_TESTING_MD: &str = include_str!("../../../study/TESTING_VERIFICATION.md");
const STUDY_FINANCE_MD: &str = include_str!("../../../study/FINANCE.md");
const STUDY_PHYSICS_MD: &str = include_str!("../../../study/PHYSICS.md");
const STUDY_MATH_MD: &str = include_str!("../../../study/MATH.md");
const STUDY_BIOINFORMATICS_MD: &str = include_str!("../../../study/BIOINFORMATICS.md");
const STUDY_CLOUD_DEVOPS_MD: &str = include_str!("../../../study/CLOUD_DEVOPS.md");
const STUDY_DATA_ENGINEERING_MD: &str = include_str!("../../../study/DATA_ENGINEERING.md");
const STUDY_GRAPHICS_AUDIO_MD: &str = include_str!("../../../study/GRAPHICS_AUDIO.md");
const STUDY_HARDWARE_EDA_MD: &str = include_str!("../../../study/HARDWARE_EDA.md");
const STUDY_AEROSPACE_CONTROL_MD: &str = include_str!("../../../study/AEROSPACE_CONTROL.md");
const STUDY_ENERGY_GEOSPATIAL_MD: &str = include_str!("../../../study/ENERGY_GEOSPATIAL.md");
const STUDY_HEALTH_INFORMATICS_MD: &str = include_str!("../../../study/HEALTH_INFORMATICS.md");
const STUDY_EDUCATION_HCI_MD: &str = include_str!("../../../study/EDUCATION_HCI.md");
const STUDY_ARCHITECTURE_PERFORMANCE_MD: &str = include_str!("../../../study/ARCHITECTURE_PERFORMANCE.md");
const STUDY_POST_QUANTUM_CRYPTO_MD: &str = include_str!("../../../study/POST_QUANTUM_CRYPTO.md");
const STUDY_FORMAL_METHODS_MD: &str = include_str!("../../../study/FORMAL_METHODS.md");
const STUDY_CHEMISTRY_MATERIALS_MD: &str = include_str!("../../../study/CHEMISTRY_MATERIALS.md");
const STUDY_ECONOMICS_GAME_THEORY_MD: &str = include_str!("../../../study/ECONOMICS_GAME_THEORY.md");
const STUDY_NLP_KNOWLEDGE_MD: &str = include_str!("../../../study/NLP_KNOWLEDGE.md");
const STUDY_NEUROSCIENCE_BCI_MD: &str = include_str!("../../../study/NEUROSCIENCE_BCI.md");
const STUDY_LAW_ETHICS_PRIVACY_MD: &str = include_str!("../../../study/LAW_ETHICS_PRIVACY.md");
const STUDY_OPERATIONS_RESEARCH_MD: &str = include_str!("../../../study/OPERATIONS_RESEARCH.md");


const LABS_JSON: &str = include_str!("../../../ml-labs/labs.json");
const LABS_CRASH_JSON: &str = include_str!("../../../labs/labs.json");

// ---------------------------------------------------------------------------
// Catalogue projects
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Deserialize)]
pub struct Project {
    pub id: String,
    pub code: String,
    pub tier: String,
    #[serde(default)]
    pub sub_tier: Option<String>,
    pub title: String,
    pub summary: String,
    pub concepts: String,
    pub stack: String,
    pub stretch_label: String,
    pub stretch: String,
    pub submission: String,
    pub template: String,
    pub tests: String,
    pub solution: String,
    pub tier_doc: String,
    pub time_limit_ms: u64,
    pub architecture: String,
    pub hints: Vec<String>,
    pub exercises: Vec<String>,
    pub references: Vec<String>,
}

#[derive(Deserialize)]
struct ProjectsEnvelope {
    projects: Vec<Project>,
}

pub fn projects() -> &'static [Project] {
    static PROJECTS: OnceLock<Vec<Project>> = OnceLock::new();
    PROJECTS.get_or_init(|| {
        let env: ProjectsEnvelope =
            serde_json::from_str(PROJECTS_JSON).expect("embedded projects-data.json is valid");
        env.projects
    })
}

fn embedded_file(path: &str) -> Option<&'static str> {
    EMBEDDED_FILES
        .binary_search_by(|(key, _)| key.cmp(&path))
        .ok()
        .map(|idx| EMBEDDED_FILES[idx].1)
}

pub fn find_project(query: &str) -> Option<&'static Project> {
    let q = query.trim().to_ascii_lowercase();
    if q.is_empty() {
        return None;
    }
    projects().iter().find(|p| {
        p.code.eq_ignore_ascii_case(&q)
            || p.id.eq_ignore_ascii_case(&q)
            || p.id.to_ascii_lowercase().ends_with(&format!("_{q}"))
    })
}

fn test_count(test_src: &str) -> usize {
    test_src.matches("#[test]").count()
}

#[derive(Serialize)]
struct ProjectMeta {
    id: String,
    code: String,
    tier: String,
    sub_tier: Option<String>,
    title: String,
    summary: String,
    concepts: String,
    stack: String,
    stretch_label: String,
    stretch: String,
    submission: String,
    tier_doc: String,
    time_limit_ms: u64,
    architecture: String,
    hints: Vec<String>,
    exercises: Vec<String>,
    references: Vec<String>,
    test_count: usize,
}

impl ProjectMeta {
    fn from_project(p: &Project) -> Self {
        let tests = embedded_file(&p.tests).unwrap_or("");
        Self {
            id: p.id.clone(),
            code: p.code.clone(),
            tier: p.tier.clone(),
            sub_tier: p.sub_tier.clone(),
            title: p.title.clone(),
            summary: p.summary.clone(),
            concepts: p.concepts.clone(),
            stack: p.stack.clone(),
            stretch_label: p.stretch_label.clone(),
            stretch: p.stretch.clone(),
            submission: p.submission.clone(),
            tier_doc: p.tier_doc.clone(),
            time_limit_ms: p.time_limit_ms,
            architecture: p.architecture.clone(),
            hints: p.hints.clone(),
            exercises: p.exercises.clone(),
            references: p.references.clone(),
            test_count: test_count(tests),
        }
    }
}

// ---------------------------------------------------------------------------
// Articles / primers
// ---------------------------------------------------------------------------

const ARTICLE_CATEGORIES: &[&str] = &[
    "all",
    "foundations",
    "low-level",
    "gpu",
    "ml",
    "deepseek",
    "ai",
    "networking",
    "compilers",
    "os",
    "distributed",
    "databases",
    "security",
    "testing",
    "primers",
    "leetcode",
    "puzzles",
    "cs-theory",
    "systems",
    "rust",
    "finance",
    "physics",
    "math",
    "bioinformatics",
    "cloud",
    "data-engineering",
    "graphics",
    "hardware",
    "aerospace",
    "energy",
    "health",
    "education",
    "architecture",
    "pqc",
    "formal-methods",
    "chemistry",
    "economics",
    "nlp",
    "neuroscience",
    "law-ethics",
    "operations-research",
];

pub struct Article {
    pub id: &'static str,
    pub category: &'static str,
    pub title: &'static str,
    pub subtitle: &'static str,
    pub tags: &'static [&'static str],
    pub content: &'static str,
}

pub fn articles() -> &'static [Article] {
    static ARTICLES: OnceLock<Vec<Article>> = OnceLock::new();
    ARTICLES.get_or_init(|| {
        vec![
            Article {
                id: "rust-self-study-path",
                category: "foundations",
                title: "Self-Study Path: Rust from First Principles",
                subtitle: "A guided route through ownership, types, errors, concurrency, unsafe, and real projects",
                tags: &["rust", "self-study", "roadmap", "first-principles", "practice"],
                content: include_str!("../../../catalogue/primers/08_rust_self_study_path.md"),
            },
            Article {
                id: "rust-first-principles",
                category: "foundations",
                title: "Rust from First Principles: Values, Ownership & Borrowing",
                subtitle: "Mental models for moves, copies, borrows, slices, drops, and the stack/heap",
                tags: &["rust", "ownership", "borrowing", "memory", "first-principles"],
                content: include_str!("../../../catalogue/primers/09_rust_values_ownership_borrowing.md"),
            },
            Article {
                id: "rust-types-traits",
                category: "foundations",
                title: "Types, Traits & Generics: Designing with the Compiler",
                subtitle: "Enums, pattern matching, traits, dispatch, associated types, closures, and iterators",
                tags: &["rust", "types", "traits", "generics", "iterators"],
                content: include_str!("../../../catalogue/primers/10_rust_types_traits_generics.md"),
            },
            Article {
                id: "rust-errors-raii",
                category: "foundations",
                title: "Errors, Resources & RAII: Writing Robust Rust",
                subtitle: "Option/Result, the ? operator, custom errors, Drop, panics, and invariants",
                tags: &["rust", "errors", "result", "raii", "drop"],
                content: include_str!("../../../catalogue/primers/11_rust_errors_resources_raii.md"),
            },
            Article {
                id: "rust-lifetimes-pointers",
                category: "foundations",
                title: "Lifetimes, Smart Pointers & Interior Mutability",
                subtitle: "Borrow checker contracts, Box/Rc/Arc/Weak, Cell/RefCell, Cow, and Pin",
                tags: &["rust", "lifetimes", "smart-pointers", "refcell", "interior-mutability"],
                content: include_str!("../../../catalogue/primers/12_rust_lifetimes_smart_pointers.md"),
            },
            Article {
                id: "rust-concurrency-async",
                category: "foundations",
                title: "Concurrency & Async from First Principles",
                subtitle: "Threads, Send/Sync, locks, channels, Futures, executors, Tokio, and cancellation",
                tags: &["rust", "concurrency", "async", "tokio", "futures"],
                content: include_str!("../../../catalogue/primers/13_rust_concurrency_async.md"),
            },
            Article {
                id: "rust-unsafe-ffi",
                category: "foundations",
                title: "Unsafe Rust & FFI: Contracts and Soundness",
                subtitle: "Raw pointers, MaybeUninit, layout, aliasing, Send/Sync, C interop, and Miri",
                tags: &["rust", "unsafe", "ffi", "soundness", "miri"],
                content: include_str!("../../../catalogue/primers/14_rust_unsafe_ffi.md"),
            },
            Article {
                id: "rust-project-craft",
                category: "foundations",
                title: "Cargo, Modules & Project Craft: From File to Crate",
                subtitle: "Modules, visibility, Cargo workspaces, tests, docs, feature flags, lints, and API design",
                tags: &["rust", "cargo", "modules", "testing", "project"],
                content: include_str!("../../../catalogue/primers/15_rust_cargo_modules_craft.md"),
            },
            Article {
                id: "rust-low-level-systems",
                category: "low-level",
                title: "Low-Level Rust Systems: Memory, ABI, Concurrent Data Structures & Profiling",
                subtitle: "Layout, allocation, atomics, memory ordering, intrusive lists, lock-free stacks, SIMD and perf",
                tags: &["rust", "low-level", "systems", "atomics", "simd", "allocator", "memory-ordering"],
                content: include_str!("../../../catalogue/primers/16_low_level_rust_systems.md"),
            },
            Article {
                id: "gpu-kernel-programming",
                category: "gpu",
                title: "GPU Kernel Programming: From CUDA/WGSL to Warp-Specialized GEMM & FlashAttention",
                subtitle: "Execution model, memory hierarchy, tiling, bank conflicts, WGSL/wgpu, Triton and roofline reasoning",
                tags: &["gpu", "cuda", "wgpu", "wgsl", "triton", "kernels", "flashattention"],
                content: include_str!("../../../catalogue/primers/17_gpu_kernel_programming.md"),
            },
            Article {
                id: "frontier-ml-llm",
                category: "ml",
                title: "Frontier ML & LLM Research: Transformers, Attention Variants, RLHF & Reasoning",
                subtitle: "Architecture frontier, FlashAttention, LoRA/QLoRA, speculative decoding, DPO/GRPO, test-time compute",
                tags: &["ml", "llm", "transformers", "rlhf", "grpo", "speculative-decoding", "quantization"],
                content: include_str!("../../../catalogue/primers/18_frontier_ml_llm.md"),
            },
            Article {
                id: "deepseek-innovations",
                category: "deepseek",
                title: "DeepSeek Innovations: MLA, DeepSeekMoE, MTP, FP8 and R1's GRPO-Reasoning Recipe",
                subtitle: "V2/V3/R1 architecture, aux-loss-free balancing, GRPO, R1-Zero distillation and DSA sparse attention",
                tags: &["deepseek", "mla", "moe", "grpo", "mtp", "fp8", "reasoning", "dsa"],
                content: include_str!("../../../catalogue/primers/19_deepseek_innovations.md"),
            },
            Article {
                id: "rust-ml-candle-burn",
                category: "ml",
                title: "Rust ML with Candle & Burn: Tensors, Autograd, GPU Backends and Production Inference",
                subtitle: "Candle and Burn architecture, custom ops, quantized inference, WGSL kernels, and porting ML labs",
                tags: &["rust", "candle", "burn", "ml", "wgpu", "tensors", "autograd", "inference"],
                content: include_str!("../../../catalogue/primers/20_rust_ml_candle_burn.md"),
            },
            Article {
                id: "primer-leetcode-patterns",
                category: "primers",
                title: "LeetCode & Problem-Solving Pattern Playbook",
                subtitle: "Constraints-to-complexity map, 15 core patterns, Rust traps & dry-run protocol",
                tags: &["leetcode", "patterns", "constraints", "rust", "interviews"],
                content: include_str!("../../../catalogue/primers/01_leetcode_pattern_playbook.md"),
            },
            Article {
                id: "primer-puzzles-games",
                category: "puzzles",
                title: "Puzzles, Invariants, Brainteasers & Game Theory",
                subtitle: "Invariants, monovariants, Nim/Sprague-Grundy, probability & 10 worked puzzles",
                tags: &["puzzles", "brainteasers", "game-theory", "nim", "probability", "proofs"],
                content: include_str!("../../../catalogue/primers/02_puzzles_invariants_and_games.md"),
            },
            Article {
                id: "primer-data-structures",
                category: "cs-theory",
                title: "Core Data Structures Deep Primer",
                subtitle: "Arrays, SwissTable, arenas, B+Trees, tries, DSU, BIT, segtrees, Bloom & HLL",
                tags: &["data-structures", "cache", "trees", "hashing", "probabilistic"],
                content: include_str!("../../../catalogue/primers/03_data_structures_primer.md"),
            },
            Article {
                id: "primer-cs-theory",
                category: "cs-theory",
                title: "CS Theory, Complexity & Distributed Systems",
                subtitle: "Master Theorem, amortized analysis, P/NP, automata, entropy, FLP/CAP/Raft/BFT",
                tags: &["theory", "complexity", "automata", "information-theory", "distributed"],
                content: include_str!("../../../catalogue/primers/04_cs_theory_and_complexity.md"),
            },
            Article {
                id: "primer-algorithms-math",
                category: "cs-theory",
                title: "Algorithms, Strings, Math & Geometry Intuition",
                subtitle: "Greedy proofs, DP recipe, FFT/NTT, number theory, KMP/Z/SAM/BWT, i128 geometry",
                tags: &["algorithms", "strings", "fft", "ntt", "number-theory", "geometry"],
                content: include_str!("../../../catalogue/primers/05_algorithms_strings_and_math.md"),
            },
            Article {
                id: "primer-systems-concurrency",
                category: "systems",
                title: "Systems, Hardware, Concurrency & Rust Memory Model",
                subtitle: "Caches, SIMD, page tables, io_uring, atomics/orderings, Pin/Waker, Sans-I/O",
                tags: &["systems", "caches", "atomics", "async", "unsafe", "sans-io"],
                content: include_str!("../../../catalogue/primers/06_systems_memory_and_concurrency.md"),
            },
            Article {
                id: "primer-crypto-frontier",
                category: "systems",
                title: "Cryptography, Compression, AI Kernels & Frontier CS",
                subtitle: "Constant-time, SHA-256/ChaCha20/X25519, GF(2^8), tANS/Zstd, FlashAttention, ZK",
                tags: &["crypto", "compression", "zstd", "flashattention", "e-graphs", "zk"],
                content: include_str!("../../../catalogue/primers/07_crypto_compression_and_frontier.md"),
            },
            Article {
                id: "lc-dp",
                category: "leetcode",
                title: "Dynamic Programming Deep Dive",
                subtitle: "State design, rolling arrays, interval, bitmask, digit, and tree DP",
                tags: &["leetcode", "dp", "memoization", "bitmask"],
                content: include_str!("../../../leetcode/docs/dynamic_programming.md"),
            },
            Article {
                id: "lc-graphs",
                category: "leetcode",
                title: "Graphs & Search Deep Dive",
                subtitle: "BFS/DFS, Dijkstra, 0-1 BFS, SCC, bridges, topological sort, flow",
                tags: &["leetcode", "graphs", "dijkstra", "bfs", "dfs"],
                content: include_str!("../../../leetcode/docs/graphs_and_search.md"),
            },
            Article {
                id: "lc-search-monotonic",
                category: "leetcode",
                title: "Search, Two Pointers & Monotonic Structures",
                subtitle: "Sliding window, binary search on answer, monotonic stack & deque",
                tags: &["leetcode", "two-pointers", "binary-search", "monotonic"],
                content: include_str!("../../../leetcode/docs/search_two_pointers_monotonic.md"),
            },
            Article {
                id: "lc-ds-design",
                category: "leetcode",
                title: "Data Structures & Design Deep Dive",
                subtitle: "LRU, LFU, All-O(1), Fenwick, Segment Tree, sweep & design patterns",
                tags: &["leetcode", "design", "lru", "segtree"],
                content: include_str!("../../../leetcode/docs/data_structures_and_design.md"),
            },
            Article {
                id: "lc-strings",
                category: "leetcode",
                title: "Strings, Tries & Automata Deep Dive",
                subtitle: "KMP, Z-algo, rolling hash, Manacher, Trie, Aho-Corasick, SAM",
                tags: &["leetcode", "strings", "trie", "automata"],
                content: include_str!("../../../leetcode/docs/strings_tries_automata.md"),
            },
            Article {
                id: "lc-bitmask-math",
                category: "leetcode",
                title: "Bitmask, Digit DP & Number Theory",
                subtitle: "Submask enumeration, digit tight bounds, modular math, combinatorics",
                tags: &["leetcode", "bitmask", "digit-dp", "math"],
                content: include_str!("../../../leetcode/docs/bitmask_digit_math.md"),
            },
            Article {
                id: "lc-geometry",
                category: "leetcode",
                title: "Geometry, Sweep-Line & Order Statistics",
                subtitle: "Convex hull, cross products, event sweeps, coordinate compression",
                tags: &["leetcode", "geometry", "sweep-line"],
                content: include_str!("../../../leetcode/docs/geometry_sweep_orders.md"),
            },
            Article {
                id: "lc-backtrack-games",
                category: "leetcode",
                title: "Backtracking, Greedy & Game Theory",
                subtitle: "Pruning, bitboard N-Queens/Sudoku, greedy exchange, minimax & Nim",
                tags: &["leetcode", "backtracking", "greedy", "puzzles", "games"],
                content: include_str!("../../../leetcode/docs/backtracking_greedy_games.md"),
            },
            Article {
                id: "lc-rust-patterns",
                category: "rust",
                title: "Rust Competitive & Interview Idioms",
                subtitle: "Arenas, split borrows, Reverse heaps, entry API, slice tricks, zero-clone",
                tags: &["rust", "idioms", "ownership", "arena"],
                content: include_str!("../../../leetcode/docs/rust_patterns.md"),
            },
            Article {
                id: "rust-language-guide",
                category: "rust",
                title: "Rust Language & Systems Study Guide",
                subtitle: "Ownership, lifetimes, traits, smart pointers, errors, concurrency, async, unsafe",
                tags: &["rust", "ownership", "lifetimes", "traits", "async", "unsafe"],
                content: include_str!("../../../interview/RUST_LANGUAGE_GUIDE.md"),
            },
            Article {
                id: "perf-optimizations",
                category: "rust",
                title: "CPU, Memory, SIMD & Performance Course",
                subtitle: "Pipelines, caches, measurement rigor, profiling, NEON SIMD & LLVM codegen",
                tags: &["rust", "performance", "simd", "cache", "profiling"],
                content: include_str!("../../../sort-bench/OPTIMIZATIONS.md"),
            },
            Article {
                id: "llm-ai-crash-course",
                category: "ai",
                title: "LLM & AI Crash Course: From Search to Frontier Models",
                subtitle: "Search, perceptron, backprop, n-gram LMs, attention, a tiny GPT, LoRA, DPO/GRPO, scaling laws and diffusion",
                tags: &["ai", "llm", "ml", "transformer", "backprop", "lora", "alignment", "scaling"],
                content: include_str!("../../../catalogue/primers/21_llm_ai_crash_course.md"),
            },
            Article {
                id: "networking-crash-course",
                category: "networking",
                title: "Networking Crash Course: From Bits to QUIC and BBR",
                subtitle: "Wire encodings, checksums, IPv4/UDP/TCP, routing, ARQ, Reno/RTO, HTTP/2 HPACK, DNS, QUIC and BBR",
                tags: &["networking", "tcp", "ip", "http", "dns", "quic", "congestion-control", "systems"],
                content: include_str!("../../../catalogue/primers/22_networking_crash_course.md"),
            },
            Article {
                id: "primer-compilers",
                category: "compilers",
                title: "Compilers, Interpreters & Virtual Machines: From Source to Semantics",
                subtitle: "Lexing, Pratt parsing, type checking, IR/SSA, bytecode VMs, closures, GC, JITs and WebAssembly",
                tags: &["compilers", "parsers", "type-checking", "ssa", "bytecode", "jit", "wasm", "programming-languages"],
                content: include_str!("../../../catalogue/primers/23_compilers_interpreters_vms.md"),
            },
            Article {
                id: "primer-os",
                category: "os",
                title: "Operating Systems Internals: Processes, Virtual Memory, Filesystems & Isolation",
                subtitle: "Syscalls, page tables, scheduling, futexes, IPC, VFS, interrupts, containers, eBPF and Rust kernels",
                tags: &["os", "kernel", "syscalls", "virtual-memory", "scheduling", "filesystems", "containers", "ebpf"],
                content: include_str!("../../../catalogue/primers/24_operating_systems_internals.md"),
            },
            Article {
                id: "primer-distributed",
                category: "distributed",
                title: "Distributed Systems: Replication, Consensus, Consistency & Failure",
                subtitle: "RPC semantics, linearizability, quorums, Raft/Paxos, clocks, sagas, CRDTs, sharding and fault testing",
                tags: &["distributed", "consensus", "raft", "paxos", "replication", "crdt", "linearizability", "fault-tolerance"],
                content: include_str!("../../../catalogue/primers/25_distributed_systems_consensus.md"),
            },
            Article {
                id: "primer-databases",
                category: "databases",
                title: "Database Internals: Storage Engines, Indexes, Transactions & Query Planning",
                subtitle: "Pages, buffer pools, B+ trees, LSM trees, WAL/ARIES, MVCC, isolation levels, joins and columnar engines",
                tags: &["databases", "storage-engines", "b-tree", "lsm-tree", "mvcc", "transactions", "query-planner", "sql"],
                content: include_str!("../../../catalogue/primers/26_database_internals.md"),
            },
            Article {
                id: "primer-security",
                category: "security",
                title: "Cryptography & Security: Building Blocks, Protocols & Real-World Defenses",
                subtitle: "Threat modeling, AEAD, hashes/KDFs, X25519/Ed25519, TLS 1.3, PKI, constant-time code and supply-chain safety",
                tags: &["security", "cryptography", "aead", "tls", "pki", "appsec", "supply-chain", "rust"],
                content: include_str!("../../../catalogue/primers/27_cryptography_security.md"),
            },
            Article {
                id: "primer-testing",
                category: "testing",
                title: "Testing, Fuzzing & Verification: Engineering Confidence in Correct Software",
                subtitle: "Property-based tests, snapshots, coverage-guided fuzzing, loom, deterministic simulation, mutation and formal methods",
                tags: &["testing", "fuzzing", "property-based", "verification", "tla-plus", "kani", "loom", "ci"],
                content: include_str!("../../../catalogue/primers/28_testing_and_verification.md"),
            },
            Article {
                id: "primer-finance",
                category: "finance",
                title: "Finance & Quantitative Systems: Market Microstructure, Derivatives & Risk Engineering",
                subtitle: "Order books, matching engines, fixed income, option pricing, portfolio optimization, VaR and optimal execution in Rust",
                tags: &["finance", "quant", "trading", "derivatives", "risk", "market-microstructure", "rust"],
                content: include_str!("../../../catalogue/primers/29_finance_quantitative_systems.md"),
            },
            Article {
                id: "primer-physics",
                category: "physics",
                title: "Physics & Scientific Simulation: Numerical Methods, Mechanics & Quantum Computing",
                subtitle: "From ODE integrators and N-body/MD to PDEs, Monte Carlo, spectral methods and quantum circuit simulation",
                tags: &["physics", "simulation", "numerics", "pde", "monte-carlo", "quantum", "rust"],
                content: include_str!("../../../catalogue/primers/30_physics_scientific_simulation.md"),
            },
            Article {
                id: "primer-math",
                category: "math",
                title: "Mathematics & Numerical Computing: Linear Algebra, Number Theory & Optimization",
                subtitle: "Floating-point numerics, matrix factorizations, Krylov methods, FFT/NTT, factorization, optimization and verifying math software",
                tags: &["math", "numerics", "linear-algebra", "number-theory", "optimization", "fft", "rust"],
                content: include_str!("../../../catalogue/primers/31_mathematics_numerical_computing.md"),
            },
            Article {
                id: "primer-bioinformatics",
                category: "bioinformatics",
                title: "Bioinformatics & Computational Biology: Sequences, Genomics & Biological Data",
                subtitle: "Alignment, indexes, assembly, variants, phylogenetics, omics data formats and performant Rust pipelines",
                tags: &["bioinformatics", "genomics", "sequences", "alignment", "rust", "data"],
                content: include_str!("../../../catalogue/primers/32_bioinformatics_computational_biology.md"),
            },
            Article {
                id: "primer-cloud",
                category: "cloud",
                title: "Cloud, DevOps & Platform Engineering: Infrastructure, Observability & Reliability",
                subtitle: "Containers, Kubernetes, IaC, CI/CD, SLOs, telemetry, supply-chain security and Rust-based platform tooling",
                tags: &["cloud", "devops", "sre", "kubernetes", "observability", "ci-cd", "rust"],
                content: include_str!("../../../catalogue/primers/33_cloud_devops_platform_engineering.md"),
            },
            Article {
                id: "primer-data-engineering",
                category: "data-engineering",
                title: "Data Engineering & Analytics: Pipelines, Warehouses, Streams & Query Engines",
                subtitle: "Batch and stream processing, columnar formats, lakehouses, CDC, query planning, data quality and Rust engines",
                tags: &["data-engineering", "analytics", "parquet", "arrow", "streaming", "sql", "rust"],
                content: include_str!("../../../catalogue/primers/34_data_engineering_analytics.md"),
            },
            Article {
                id: "primer-graphics-audio",
                category: "graphics",
                title: "Graphics, Game Development & Audio: Rendering, Simulation & Real-Time Creative Coding",
                subtitle: "Transforms, rasterization and ray tracing, wgpu/WASM, ECS game loops, physics, animation, DSP and synthesis",
                tags: &["graphics", "gamedev", "audio", "dsp", "wgpu", "wasm", "rust"],
                content: include_str!("../../../catalogue/primers/35_graphics_game_audio_creative.md"),
            },
            Article {
                id: "primer-hardware-eda",
                category: "hardware",
                title: "Hardware, EDA & Chip Design: From RTL and Verification to Embedded Silicon",
                subtitle: "Digital logic, RTL/HDL, simulation and verification, FPGA/ASIC flow, timing/power, RISC-V and hardware DSLs in Rust",
                tags: &["hardware", "eda", "chip-design", "rtl", "fpga", "verification", "rust"],
                content: include_str!("../../../catalogue/primers/36_hardware_eda_chip_design.md"),
            },
            Article {
                id: "primer-aerospace-control",
                category: "aerospace",
                title: "Aerospace, Automotive & Control Systems: Dynamics, Estimation, Guidance & Safety-Critical Software",
                subtitle: "Rigid-body dynamics, PID/LQR/MPC, Kalman filtering, sensor fusion, ROS 2, ISO 26262, DO-178C and Rust safety",
                tags: &["aerospace", "automotive", "control", "robotics", "estimation", "safety-critical", "rust"],
                content: include_str!("../../../catalogue/primers/37_aerospace_automotive_control.md"),
            },
            Article {
                id: "primer-energy-geospatial",
                category: "energy",
                title: "Energy, Climate & Geospatial Computing: Grids, Weather, GIS & Sustainability",
                subtitle: "Power flow and grid optimization, energy storage, climate and weather data, raster/vector GIS, spatial indexes and Rust tooling",
                tags: &["energy", "climate", "geospatial", "gis", "weather", "optimization", "rust"],
                content: include_str!("../../../catalogue/primers/38_energy_climate_geospatial.md"),
            },
            Article {
                id: "primer-health-informatics",
                category: "health",
                title: "Healthcare, Medicine & Health Informatics: Clinical Data, Imaging, Signals & Safer Software",
                subtitle: "FHIR/HL7, DICOM imaging, EHR pipelines, ECG/EEG signal processing, privacy, medical-device standards and validated Rust software",
                tags: &["health", "medical", "informatics", "fhir", "dicom", "privacy", "rust"],
                content: include_str!("../../../catalogue/primers/39_healthcare_medical_informatics.md"),
            },
            Article {
                id: "primer-education-hci",
                category: "education",
                title: "Education, Accessibility & Human-Computer Interaction: Learning Systems, Assistive Tech & Ethical Interfaces",
                subtitle: "Learning science, spaced repetition, item response theory, WCAG/ARIA, i18n, interface design, evaluation methods and Rust UI tooling",
                tags: &["education", "accessibility", "a11y", "hci", "wcag", "i18n", "rust"],
                content: include_str!("../../../catalogue/primers/40_education_accessibility_hci.md"),
            },
            Article {
                id: "primer-architecture",
                category: "architecture",
                title: "Computer Architecture & Systems Performance: From Transistors to Profiling",
                subtitle: "Pipelines, caches, memory models, profiling, benchmarking, and performance engineering in Rust",
                tags: &["architecture", "performance", "cpu", "caches", "profiling", "benchmarking", "rust"],
                content: include_str!("../../../catalogue/primers/41_computer_architecture_performance.md"),
            },
            Article {
                id: "primer-pqc",
                category: "pqc",
                title: "Post-Quantum Cryptography & Cryptographic Engineering: Lattices, Hashes, Codes & Migration",
                subtitle: "Quantum threats, ML-KEM/ML-DSA/SLH-DSA, hybrid protocols, constant-time Rust and crypto-agility",
                tags: &["pqc", "cryptography", "lattice", "ml-kem", "ml-dsa", "side-channel", "rust"],
                content: include_str!("../../../catalogue/primers/42_post_quantum_cryptography.md"),
            },
            Article {
                id: "primer-formal-methods",
                category: "formal-methods",
                title: "Formal Methods & Programming Language Theory: Proofs, Types, Model Checking & Verified Rust",
                subtitle: "Semantics, types, SAT/SMT, temporal logic, abstract interpretation, Kani, Verus, TLA+ and proof assistants",
                tags: &["formal-methods", "types", "smt", "model-checking", "verification", "rust"],
                content: include_str!("../../../catalogue/primers/43_formal_methods_pl_theory.md"),
            },
            Article {
                id: "primer-chemistry",
                category: "chemistry",
                title: "Chemistry, Materials & Molecular Computing: Simulation, Cheminformatics & Discovery",
                subtitle: "Quantum chemistry, MD, thermodynamics, kinetics, cheminformatics, crystallography and materials informatics",
                tags: &["chemistry", "materials", "quantum-chemistry", "molecular-dynamics", "cheminformatics", "rust"],
                content: include_str!("../../../catalogue/primers/44_chemistry_materials_molecular.md"),
            },
            Article {
                id: "primer-economics",
                category: "economics",
                title: "Economics, Game Theory & Mechanism Design: Markets, Incentives & Computational Economics",
                subtitle: "Microeconomics, Nash equilibria, auctions, matching, mechanism design, econometrics and simulations",
                tags: &["economics", "game-theory", "mechanism-design", "auctions", "causal-inference", "rust"],
                content: include_str!("../../../catalogue/primers/45_economics_game_theory_mechanism.md"),
            },
            Article {
                id: "primer-nlp",
                category: "nlp",
                title: "Linguistics, NLP & Knowledge Systems: Language, Retrieval, Parsing & Graphs",
                subtitle: "Linguistics foundations, tokenization, IR/BM25, parsing, embeddings, knowledge graphs and Rust NLP tooling",
                tags: &["nlp", "linguistics", "information-retrieval", "bm25", "knowledge-graph", "rdf", "rust"],
                content: include_str!("../../../catalogue/primers/46_linguistics_nlp_knowledge.md"),
            },
            Article {
                id: "primer-neuroscience-bci",
                category: "neuroscience",
                title: "Neuroscience, Cognition & Brain-Computer Interfaces: Signals, Models & Neurotechnology",
                subtitle: "Neurons, neural coding, cognitive models, EEG/ECoG/spikes, BCI decoding, neuroethics and Rust for real-time neural signals",
                tags: &["neuroscience", "bci", "eeg", "ecog", "cognition", "neural-decoding", "rust"],
                content: include_str!("../../../catalogue/primers/47_neuroscience_cognition_bci.md"),
            },
            Article {
                id: "primer-law-ethics-privacy",
                category: "law-ethics",
                title: "Law, Ethics, Privacy & Technology Policy: Building Accountable Software",
                subtitle: "Ethics frameworks, GDPR/CCPA privacy engineering, sector regulation, IP/licensing, AI governance and Rust compliance tooling",
                tags: &["law", "ethics", "privacy", "gdpr", "ai-act", "policy", "licensing", "rust"],
                content: include_str!("../../../catalogue/primers/48_law_ethics_privacy_policy.md"),
            },
            Article {
                id: "primer-operations-research",
                category: "operations-research",
                title: "Operations Research, Supply Chain & Logistics: Optimization Under Constraints",
                subtitle: "LP/MIP/convex optimization, network flow, scheduling, routing, inventory, queueing, simulation and Rust optimization tooling",
                tags: &["operations-research", "optimization", "supply-chain", "logistics", "scheduling", "routing", "rust"],
                content: include_str!("../../../catalogue/primers/49_operations_research_supply_chain.md"),
            },
        ]
    })
}

// ---------------------------------------------------------------------------
// Flashcard / Q&A banks
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize)]
pub struct Card {
    pub front: String,
    pub back: String,
    pub source: String,
}

pub fn parse_questions(md: &str, source: &str) -> Vec<Card> {
    let mut cards = Vec::new();
    let mut lines = md.lines().peekable();
    while let Some(line) = lines.next() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("<details><summary>") {
            let front = rest
                .split("</summary>")
                .next()
                .unwrap_or("")
                .trim()
                .to_string();
            let mut answer = String::new();
            for ans_line in lines.by_ref() {
                if let Some(stripped) = ans_line.trim().strip_suffix("</details>") {
                    if !stripped.trim().is_empty() {
                        if !answer.is_empty() {
                            answer.push(' ');
                        }
                        answer.push_str(stripped.trim());
                    }
                    break;
                }
                let t = ans_line.trim();
                if !t.is_empty() {
                    if !answer.is_empty() {
                        answer.push(' ');
                    }
                    answer.push_str(t);
                }
            }
            if !front.is_empty() && !answer.is_empty() {
                cards.push(Card {
                    front,
                    back: answer,
                    source: source.to_string(),
                });
            }
        }
    }
    cards
}

pub fn parse_table_cards(md: &str, source: &str) -> Vec<Card> {
    let mut out = Vec::new();
    for line in md.lines() {
        let trimmed = line.trim();
        if !trimmed.starts_with('|') || !trimmed.ends_with('|') {
            continue;
        }
        let cells: Vec<&str> = trimmed
            .trim_matches('|')
            .split('|')
            .map(str::trim)
            .collect();
        if cells.len() < 2 {
            continue;
        }
        let front = cells[0];
        let back = cells[1];
        if front.is_empty()
            || back.is_empty()
            || front == "Front"
            || front.chars().all(|c| c == '-' || c == ':')
        {
            continue;
        }
        if front.eq_ignore_ascii_case("question") || back.eq_ignore_ascii_case("answer") {
            continue;
        }
        out.push(Card {
            front: front.to_string(),
            back: back.to_string(),
            source: source.to_string(),
        });
    }
    out
}

struct StudyBank {
    id: &'static str,
    label: &'static str,
    description: &'static str,
    cards: Vec<Card>,
}

fn study_banks() -> Vec<StudyBank> {
    vec![
        StudyBank {
            id: "foundations",
            label: "Rust Foundations",
            description: "Ownership, types, traits, errors, lifetimes, and iterators — the concepts used everywhere",
            cards: parse_questions(STUDY_FOUNDATIONS_MD, "foundations-questions"),
        },
        StudyBank {
            id: "concurrency",
            label: "Concurrency & Async",
            description: "Threads, Send/Sync, shared state, futures, Tokio, and cancellation",
            cards: parse_questions(STUDY_CONCURRENCY_MD, "concurrency-questions"),
        },
        StudyBank {
            id: "unsafe-ffi",
            label: "Unsafe & FFI",
            description: "Soundness contracts, raw pointers, layout, interior mutability, and C interop",
            cards: parse_questions(STUDY_UNSAFE_MD, "unsafe-questions"),
        },
        StudyBank {
            id: "craft",
            label: "Cargo & Project Craft",
            description: "Modules, Cargo, testing, docs, lints, feature flags, and API design",
            cards: parse_questions(STUDY_CRAFT_MD, "craft-questions"),
        },
        StudyBank {
            id: "low-level",
            label: "Low-Level & Systems Rust",
            description: "Layout, allocators, memory ordering, lock-free structures, SIMD, kernels, and profiling",
            cards: parse_questions(STUDY_LOW_LEVEL_MD, "low-level-questions"),
        },
        StudyBank {
            id: "gpu",
            label: "GPU Kernel Programming",
            description: "Execution model, memory hierarchy, tiling, bank conflicts, WGSL/wgpu, warp specialization, and FlashAttention",
            cards: parse_questions(STUDY_GPU_MD, "gpu-questions"),
        },
        StudyBank {
            id: "ml-llm",
            label: "Frontier ML & LLM",
            description: "Transformers, attention variants, LoRA, RLHF/DPO/GRPO, quantization, speculative decoding, and scaling",
            cards: parse_questions(STUDY_ML_LLM_MD, "ml-llm-questions"),
        },
        StudyBank {
            id: "deepseek",
            label: "DeepSeek Innovations",
            description: "MLA, DeepSeekMoE, MTP, FP8 training, R1 GRPO reasoning, DSA sparse attention, and open weights",
            cards: parse_questions(STUDY_DEEPSEEK_MD, "deepseek-questions"),
        },
        StudyBank {
            id: "ai-crash",
            label: "AI & LLM Crash Course",
            description: "AI/ML fundamentals, search, backprop, language models, transformers, LoRA, alignment, scaling laws and diffusion",
            cards: parse_questions(STUDY_AI_CRASH_MD, "ai-crash-questions"),
        },
        StudyBank {
            id: "networking",
            label: "Networking Crash Course",
            description: "Layering, encodings, checksums, IPv4/UDP/TCP, routing, ARQ, congestion control, HTTP/2, DNS, QUIC and BBR",
            cards: parse_questions(STUDY_NETWORKING_MD, "networking-questions"),
        },
        StudyBank {
            id: "compilers",
            label: "Compilers, Interpreters & VMs",
            description: "Lexing, parsing, type checking, IR/SSA, bytecode VMs, closures, GC, JIT and WebAssembly",
            cards: parse_questions(STUDY_COMPILERS_MD, "compilers-questions"),
        },
        StudyBank {
            id: "os",
            label: "Operating Systems Internals",
            description: "Processes, syscalls, virtual memory, scheduling, futexes, VFS, interrupts, containers and eBPF",
            cards: parse_questions(STUDY_OS_MD, "os-questions"),
        },
        StudyBank {
            id: "distributed",
            label: "Distributed Systems",
            description: "Failure models, consistency, replication, Raft/Paxos, clocks, transactions, CRDTs and fault testing",
            cards: parse_questions(STUDY_DISTRIBUTED_MD, "distributed-questions"),
        },
        StudyBank {
            id: "databases",
            label: "Database Internals",
            description: "Pages, buffer pools, B+ trees, LSM trees, WAL/ARIES, MVCC, isolation, query execution and planning",
            cards: parse_questions(STUDY_DATABASES_MD, "databases-questions"),
        },
        StudyBank {
            id: "security",
            label: "Cryptography & Security",
            description: "Threat modeling, AEAD, hashes/KDFs, TLS/PKI, constant-time code, web security and supply chain",
            cards: parse_questions(STUDY_SECURITY_MD, "security-questions"),
        },
        StudyBank {
            id: "testing",
            label: "Testing & Verification",
            description: "Test design, property tests, fuzzing, loom, deterministic simulation, mutation testing and formal methods",
            cards: parse_questions(STUDY_TESTING_MD, "testing-questions"),
        },

        StudyBank {
            id: "finance",
            label: "Finance & Quantitative Systems",
            description: "Order books, derivatives, fixed income, portfolio optimization, VaR/ES, GARCH and optimal execution",
            cards: parse_questions(STUDY_FINANCE_MD, "finance-cards"),
        },
        StudyBank {
            id: "physics",
            label: "Physics & Scientific Simulation",
            description: "Integrators, N-body/MD, Ising Monte Carlo, lattice Boltzmann, spectral Schrödinger and quantum circuits",
            cards: parse_questions(STUDY_PHYSICS_MD, "physics-cards"),
        },
        StudyBank {
            id: "math",
            label: "Mathematics & Numerical Computing",
            description: "Floating point, factorizations, Krylov solvers, FFT/NTT, number theory, optimization and geometry",
            cards: parse_questions(STUDY_MATH_MD, "math-cards"),
        },
        StudyBank {
            id: "bioinformatics",
            label: "Bioinformatics & Computational Biology",
            description: "Sequence formats, alignment, FM-index, de Bruijn assembly, variants, phylogenetics and omics",
            cards: parse_questions(STUDY_BIOINFORMATICS_MD, "bioinformatics-cards"),
        },
        StudyBank {
            id: "cloud-devops",
            label: "Cloud, DevOps & Platform Engineering",
            description: "Containers, Kubernetes, IaC, progressive delivery, SRE, observability and supply-chain security",
            cards: parse_questions(STUDY_CLOUD_DEVOPS_MD, "cloud-devops-cards"),
        },
        StudyBank {
            id: "data-engineering",
            label: "Data Engineering & Analytics",
            description: "Columnar formats, lakehouses, streaming semantics, CDC, query planning and data quality",
            cards: parse_questions(STUDY_DATA_ENGINEERING_MD, "data-engineering-cards"),
        },
        StudyBank {
            id: "graphics-audio",
            label: "Graphics, Game Development & Audio",
            description: "Transforms, rasterization/ray tracing, wgpu/WASM, ECS, physics, animation and DSP",
            cards: parse_questions(STUDY_GRAPHICS_AUDIO_MD, "graphics-audio-cards"),
        },
        StudyBank {
            id: "hardware-eda",
            label: "Hardware, EDA & Chip Design",
            description: "Logic, RTL, verification, synthesis/P&R, timing/power, FPGA/ASIC, RISC-V and Rust HDLs",
            cards: parse_questions(STUDY_HARDWARE_EDA_MD, "hardware-eda-cards"),
        },
        StudyBank {
            id: "aerospace-control",
            label: "Aerospace, Automotive & Control Systems",
            description: "Dynamics, PID/LQR/MPC, Kalman filtering, ROS 2, functional safety and embedded Rust",
            cards: parse_questions(STUDY_AEROSPACE_CONTROL_MD, "aerospace-control-cards"),
        },
        StudyBank {
            id: "energy-geospatial",
            label: "Energy, Climate & Geospatial Computing",
            description: "Power flow and OPF, unit commitment, climate data, GIS/CRS, spatial indexes and remote sensing",
            cards: parse_questions(STUDY_ENERGY_GEOSPATIAL_MD, "energy-geospatial-cards"),
        },
        StudyBank {
            id: "health-informatics",
            label: "Healthcare, Medicine & Health Informatics",
            description: "FHIR/HL7, DICOM imaging, biosignals, privacy/de-identification, medical-device standards and Rust crates",
            cards: parse_questions(STUDY_HEALTH_INFORMATICS_MD, "health-informatics-cards"),
        },
        StudyBank {
            id: "education-hci",
            label: "Education, Accessibility & HCI",
            description: "Learning science, spaced repetition, IRT, WCAG/ARIA, i18n, usability evaluation and Rust UI tooling",
            cards: parse_questions(STUDY_EDUCATION_HCI_MD, "education-hci-cards"),
        },

        StudyBank {
            id: "architecture",
            label: "Computer Architecture & Performance",
            description: "Pipelines, caches, memory ordering, profiling, benchmarks, and Rust optimization",
            cards: parse_questions(STUDY_ARCHITECTURE_PERFORMANCE_MD, "architecture-cards"),
        },
        StudyBank {
            id: "pqc",
            label: "Post-Quantum Cryptography",
            description: "Quantum threats, LWE/lattices, ML-KEM/ML-DSA/SLH-DSA, hybrid migration and constant-time Rust",
            cards: parse_questions(STUDY_POST_QUANTUM_CRYPTO_MD, "pqc-cards"),
        },
        StudyBank {
            id: "formal-methods",
            label: "Formal Methods & PL Theory",
            description: "Semantics, types, SAT/SMT, temporal logic, Kani, Verus, TLA+ and proof assistants",
            cards: parse_questions(STUDY_FORMAL_METHODS_MD, "formal-methods-cards"),
        },
        StudyBank {
            id: "chemistry",
            label: "Chemistry, Materials & Molecular Computing",
            description: "Stoichiometry, quantum chemistry, MD, thermodynamics, kinetics, cheminformatics and materials",
            cards: parse_questions(STUDY_CHEMISTRY_MATERIALS_MD, "chemistry-cards"),
        },
        StudyBank {
            id: "economics",
            label: "Economics, Game Theory & Mechanism Design",
            description: "Microeconomics, Nash equilibria, auctions, matching, mechanism design, causality and simulations",
            cards: parse_questions(STUDY_ECONOMICS_GAME_THEORY_MD, "economics-cards"),
        },
        StudyBank {
            id: "nlp",
            label: "Linguistics, NLP & Knowledge Graphs",
            description: "Linguistics, tokenization, BM25/IR, parsing, embeddings, RDF/SPARQL and knowledge graphs",
            cards: parse_questions(STUDY_NLP_KNOWLEDGE_MD, "nlp-cards"),
        },
        StudyBank {
            id: "neuroscience",
            label: "Neuroscience, Cognition & BCI",
            description: "Neurons, neural coding, cognitive models, EEG/ECoG/spikes, BCI decoding, neuroethics and Rust signal tooling",
            cards: parse_questions(STUDY_NEUROSCIENCE_BCI_MD, "neuroscience-cards"),
        },
        StudyBank {
            id: "law-ethics",
            label: "Law, Ethics, Privacy & Technology Policy",
            description: "Ethics frameworks, GDPR/CCPA privacy engineering, sector regulation, licensing, AI governance and compliance tooling",
            cards: parse_questions(STUDY_LAW_ETHICS_PRIVACY_MD, "law-ethics-cards"),
        },
        StudyBank {
            id: "operations-research",
            label: "Operations Research, Supply Chain & Logistics",
            description: "LP/MIP, network flow, scheduling, routing, inventory, queueing, simulation and optimization tooling",
            cards: parse_questions(STUDY_OPERATIONS_RESEARCH_MD, "operations-research-cards"),
        },
        StudyBank {
            id: "catalogue",
            label: "300-Project Catalogue",
            description: "Q&A + flashcards from the 300-project master catalogue",
            cards: {
                let mut c = parse_questions(CATALOGUE_QUESTIONS_MD, "catalogue-questions");
                c.extend(parse_table_cards(
                    CATALOGUE_FLASHCARDS_MD,
                    "catalogue-cards",
                ));
                c
            },
        },
        StudyBank {
            id: "interview",
            label: "Rust Interview",
            description: "Rust language & interview questions and flashcards",
            cards: {
                let mut c = parse_questions(INTERVIEW_QUESTIONS_MD, "questions");
                c.extend(parse_table_cards(LEETCODE_FLASHCARDS_MD, "cards"));
                c
            },
        },
        StudyBank {
            id: "embedded",
            label: "Embedded & Robotics",
            description: "Embedded Rust and robotics Q&A + flashcards",
            cards: {
                let mut c = parse_questions(EMBEDDED_QUESTIONS_MD, "embedded-questions");
                c.extend(parse_table_cards(EMBEDDED_FLASHCARDS_MD, "embedded-cards"));
                c
            },
        },
    ]
}

// ---------------------------------------------------------------------------
// ML labs dataset
// ---------------------------------------------------------------------------

pub fn labs() -> &'static Value {
    static LABS: OnceLock<Value> = OnceLock::new();
    LABS.get_or_init(|| {
        let mut value: Value =
            serde_json::from_str(LABS_JSON).expect("embedded ml-labs/labs.json is valid");
        let crash: Value =
            serde_json::from_str(LABS_CRASH_JSON).expect("embedded labs/labs.json is valid");
        for key in ["crates", "tracks", "labs"] {
            let extra = crash[key]
                .as_array()
                .cloned()
                .unwrap_or_default();
            let base = value[key]
                .as_array_mut()
                .unwrap_or_else(|| panic!("labs dataset missing array {key:?}"));
            base.extend(extra);
        }
        assert!(
            value["labs"].as_array().map(|a| !a.is_empty()).unwrap_or(false),
            "labs.json must contain at least one lab"
        );
        value
    })
}

// ---------------------------------------------------------------------------
// References
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize)]
pub struct Reference {
    pub title: String,
    pub url: String,
    pub description: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct ReferenceCategory {
    pub title: String,
    pub entries: Vec<Reference>,
}

pub fn parse_references(md: &str) -> Vec<ReferenceCategory> {
    let mut categories: Vec<ReferenceCategory> = Vec::new();
    let mut current: Option<ReferenceCategory> = None;

    for line in md.lines() {
        let trimmed = line.trim();
        if let Some(title) = trimmed.strip_prefix("## ") {
            if let Some(cat) = current.take() {
                if !cat.entries.is_empty() {
                    categories.push(cat);
                }
            }
            current = Some(ReferenceCategory {
                title: title.trim().to_string(),
                entries: Vec::new(),
            });
            continue;
        }
        let Some(rest) = trimmed.strip_prefix("- [") else {
            continue;
        };
        let Some(close_title) = rest.find("](") else {
            continue;
        };
        let title = rest[..close_title].trim();
        let after = &rest[close_title + 2..];
        let Some(close_url) = after.find(')') else {
            continue;
        };
        let url = after[..close_url].trim();
        if title.is_empty() || url.is_empty() {
            continue;
        }
        let description = after[close_url + 1..]
            .trim()
            .trim_start_matches(['—', '-', ':'])
            .trim()
            .to_string();
        if let Some(cat) = current.as_mut() {
            cat.entries.push(Reference {
                title: title.to_string(),
                url: url.to_string(),
                description,
            });
        }
    }
    if let Some(cat) = current.take() {
        if !cat.entries.is_empty() {
            categories.push(cat);
        }
    }
    categories
}

// ---------------------------------------------------------------------------
// Test harness builder
// ---------------------------------------------------------------------------

pub fn build_harness(user_src: &str, test_src: &str) -> String {
    format!(
        "{user_src}\n\n#[cfg(test)]\nmod __catalogue_grader_tests {{\n    use super::*;\n{test_src}\n}}\n"
    )
}

// ---------------------------------------------------------------------------
// JSON API
// ---------------------------------------------------------------------------

#[derive(Deserialize)]
struct ApiRequest {
    action: String,
    #[serde(default)]
    code: Option<String>,
    #[serde(default)]
    source: Option<String>,
    #[serde(default)]
    project: Option<String>,
}

fn json_str(v: &Value) -> String {
    serde_json::to_string(v).unwrap_or_else(|e| format!("{{\"error\":\"serialization: {e}\"}}"))
}

fn handle_api(request: Value) -> String {
    let req: ApiRequest = match serde_json::from_value(request) {
        Ok(r) => r,
        Err(e) => return json_str(&json!({ "error": format!("invalid request: {e}") })),
    };

    match req.action.as_str() {
        "meta" => json_str(&json!({
            "name": "rust_practice web studio",
            "project_count": projects().len(),
            "article_count": articles().len(),
            "article_categories": ARTICLE_CATEGORIES,
            "study_banks": study_banks().iter().map(|b| json!({
                "id": b.id,
                "label": b.label,
                "description": b.description,
                "count": b.cards.len(),
            })).collect::<Vec<_>>(),
            "reference_count": parse_references(REFERENCES_MD).iter().map(|c| c.entries.len()).sum::<usize>(),
            "lab_count": labs()["labs"].as_array().map(|a| a.len()).unwrap_or(0),
            "labs_available": true,
        })),

        "projects" => {
            let metas: Vec<ProjectMeta> =
                projects().iter().map(ProjectMeta::from_project).collect();
            json_str(&json!({ "projects": metas }))
        }

        "project" => {
            let code = req.code.as_deref().or(req.project.as_deref()).unwrap_or("");
            let Some(p) = find_project(code) else {
                return json_str(&json!({ "error": format!("unknown project {code:?}") }));
            };
            let mut meta = serde_json::to_value(ProjectMeta::from_project(p)).unwrap();
            let template = embedded_file(&p.template).unwrap_or("");
            let tests = embedded_file(&p.tests).unwrap_or("");
            let solution = embedded_file(&p.solution).unwrap_or("");
            meta["template"] = json!(template);
            meta["tests"] = json!(tests);
            meta["solution"] = json!(solution);
            json_str(&json!({ "project": meta }))
        }

        "articles" => {
            let list: Vec<Value> = articles()
                .iter()
                .map(|a| {
                    let words = a.content.split_whitespace().count();
                    json!({
                        "id": a.id,
                        "category": a.category,
                        "title": a.title,
                        "subtitle": a.subtitle,
                        "tags": a.tags,
                        "content": a.content,
                        "est_minutes": (words / 200).max(1),
                        "line_count": a.content.lines().count(),
                    })
                })
                .collect();
            json_str(&json!({
                "articles": list,
                "categories": ARTICLE_CATEGORIES,
            }))
        }

        "cards" => {
            let banks: Vec<Value> = study_banks()
                .iter()
                .map(|b| {
                    json!({
                        "id": b.id,
                        "label": b.label,
                        "description": b.description,
                        "cards": b.cards,
                    })
                })
                .collect();
            json_str(&json!({ "banks": banks }))
        }

        "references" => {
            let cats = parse_references(REFERENCES_MD);
            json_str(&json!({ "categories": cats }))
        }

        "labs" => {
            let mut out = labs().clone();
            if let Some(obj) = out.as_object_mut() {
                obj.insert("lab_count".to_string(), json!(labs()["labs"].as_array().map(|a| a.len()).unwrap_or(0)));
            }
            json_str(&out)
        }

        "harness" => {
            let code = req.code.as_deref().or(req.project.as_deref()).unwrap_or("");
            let Some(p) = find_project(code) else {
                return json_str(&json!({ "error": format!("unknown project {code:?}") }));
            };
            let Some(test_src) = embedded_file(&p.tests) else {
                return json_str(&json!({ "error": format!("missing tests for {}", p.code) }));
            };
            let user_src = req.source.as_deref().unwrap_or("");
            json_str(&json!({
                "source": build_harness(user_src, test_src),
                "test_count": test_count(test_src),
                "edition": "2021",
            }))
        }

        other => json_str(&json!({ "error": format!("unknown action {other:?}") })),
    }
}

thread_local! {
    static RESULT: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
}

#[no_mangle]
pub extern "C" fn wasm_alloc(len: usize) -> *mut u8 {
    let mut buf = Vec::<u8>::with_capacity(len);
    let ptr = buf.as_mut_ptr();
    std::mem::forget(buf);
    ptr
}

/// # Safety
/// `ptr` must come from [`wasm_alloc`] with the same `len`.
#[no_mangle]
pub unsafe extern "C" fn wasm_dealloc(ptr: *mut u8, len: usize) {
    if !ptr.is_null() && len > 0 {
        drop(Vec::from_raw_parts(ptr, 0, len));
    }
}

#[no_mangle]
/// # Safety
/// `ptr` must be readable for `len` bytes for the duration of this call.
pub unsafe extern "C" fn api_call(ptr: *const u8, len: usize) -> *const u8 {
    let input = if ptr.is_null() || len == 0 {
        &b"{}"[..]
    } else {
        unsafe { std::slice::from_raw_parts(ptr, len) }
    };
    let response = match serde_json::from_slice::<Value>(input) {
        Ok(v) => handle_api(v),
        Err(e) => json_str(&json!({ "error": format!("invalid JSON: {e}") })),
    };
    RESULT.with(|cell| {
        let mut buf = cell.borrow_mut();
        *buf = response.into_bytes();
        buf.as_ptr()
    })
}

#[no_mangle]
pub extern "C" fn api_result_len() -> usize {
    RESULT.with(|cell| cell.borrow().len())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn call(v: Value) -> Value {
        serde_json::from_str(&handle_api(v)).unwrap()
    }

    #[test]
    fn catalogue_embeds_all_300_projects_and_files() {
        let all = projects();
        assert_eq!(all.len(), 300);
        for p in all {
            assert!(
                !embedded_file(&p.template).unwrap_or("").is_empty(),
                "template {}",
                p.id
            );
            assert!(
                !embedded_file(&p.tests).unwrap_or("").is_empty(),
                "tests {}",
                p.id
            );
            assert!(
                !embedded_file(&p.solution).unwrap_or("").is_empty(),
                "solution {}",
                p.id
            );
        }
    }

    #[test]
    fn project_api_returns_metadata_and_files() {
        let projects = call(json!({"action":"projects"}));
        assert_eq!(projects["projects"].as_array().unwrap().len(), 300);
        let detail = call(json!({"action":"project","code":"0.01"}));
        let p = &detail["project"];
        assert_eq!(p["code"], "0.01");
        assert!(p["template"].as_str().unwrap().contains("convert_temp"));
        assert!(p["tests"].as_str().unwrap().contains("#[test]"));
        assert!(p["solution"].as_str().unwrap().contains("convert_temp"));
        assert!(p["test_count"].as_u64().unwrap() >= 3);
    }

    #[test]
    fn articles_cards_and_references_are_embedded() {
        let articles = call(json!({"action":"articles"}));
        assert_eq!(articles["articles"].as_array().unwrap().len(), 60);
        let foundations = articles["articles"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|a| a["category"] == "foundations")
            .count();
        assert_eq!(foundations, 8);
        for cat in [
            "low-level",
            "gpu",
            "ml",
            "deepseek",
            "ai",
            "networking",
            "compilers",
            "os",
            "distributed",
            "databases",
            "security",
            "testing",
            "finance",
            "physics",
            "math",
            "bioinformatics",
            "cloud",
            "data-engineering",
            "graphics",
            "hardware",
            "aerospace",
            "energy",
            "health",
            "education",
            "architecture",
            "pqc",
            "formal-methods",
            "chemistry",
            "economics",
            "nlp",
            "neuroscience",
            "law-ethics",
            "operations-research",
        ] {
            assert!(
                articles["articles"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|a| a["category"] == cat),
                "missing article category {cat}"
            );
            assert!(articles["categories"]
                .as_array()
                .unwrap()
                .iter()
                .any(|c| c == cat));
        }
        let cards = call(json!({"action":"cards"}));
        let banks = cards["banks"].as_array().unwrap();
        assert_eq!(banks.len(), 40);
        assert!(banks
            .iter()
            .all(|b| !b["cards"].as_array().unwrap().is_empty()));
        assert!(banks.iter().any(|b| b["id"] == "foundations"));
        assert!(banks.iter().any(|b| b["id"] == "concurrency"));
        for id in [
            "low-level",
            "gpu",
            "ml-llm",
            "deepseek",
            "ai-crash",
            "networking",
            "compilers",
            "os",
            "distributed",
            "databases",
            "security",
            "testing",
            "finance",
            "physics",
            "math",
            "bioinformatics",
            "cloud-devops",
            "data-engineering",
            "graphics-audio",
            "hardware-eda",
            "aerospace-control",
            "energy-geospatial",
            "health-informatics",
            "education-hci",
            "architecture",
            "pqc",
            "formal-methods",
            "chemistry",
            "economics",
            "nlp",
            "neuroscience",
            "law-ethics",
            "operations-research",
        ] {
            assert!(banks.iter().any(|b| b["id"] == id), "missing bank {id}");
        }
        let meta = call(json!({"action":"meta"}));
        assert_eq!(meta["article_count"], 60);
        assert_eq!(meta["lab_count"], 60);
        let total_cards: usize = meta["study_banks"]
            .as_array()
            .unwrap()
            .iter()
            .map(|b| b["count"].as_u64().unwrap() as usize)
            .sum();
        assert_eq!(total_cards, 1330);
        let labs = call(json!({"action":"labs"}));
        assert_eq!(labs["labs"].as_array().unwrap().len(), 60);
        assert_eq!(labs["tracks"].as_array().unwrap().len(), 13);
        assert_eq!(labs["crates"].as_array().unwrap().len(), 18);
        assert!(labs["labs"]
            .as_array()
            .unwrap()
            .iter()
            .any(|l| l["id"] == "ai-attention"));
        assert!(labs["labs"]
            .as_array()
            .unwrap()
            .iter()
            .any(|l| l["id"] == "net-congestion"));
        let refs = call(json!({"action":"references"}));
        let cats = refs["categories"].as_array().unwrap();
        let total: usize = cats
            .iter()
            .map(|c| c["entries"].as_array().unwrap().len())
            .sum();
        assert_eq!(total, 600, "expected 600 references, got {total}");
    }

    #[test]
    fn harness_wraps_user_code_with_hidden_tests() {
        let r = call(json!({"action":"harness","code":"0.01","source":"fn convert_temp() {}"}));
        let src = r["source"].as_str().unwrap();
        assert!(src.starts_with("fn convert_temp() {}"));
        assert!(src.contains("mod __catalogue_grader_tests"));
        assert!(src.contains("use super::*;"));
        assert!(r["test_count"].as_u64().unwrap() >= 3);
    }

    #[test]
    fn unknown_project_and_action_return_errors() {
        let err = call(json!({"action":"project","code":"nope"}));
        assert!(err["error"].is_string());
        let err = call(json!({"action":"wat"}));
        assert!(err["error"].is_string());
    }
}
