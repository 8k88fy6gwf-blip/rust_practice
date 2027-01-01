//! Embedded library of in-depth CS, LeetCode, Puzzle, Data Structure, Systems,
//! Crypto, and Rust articles & primers readable directly inside the TUI.

use std::sync::OnceLock;

pub const ARTICLE_CATEGORIES: &[&str] = &[
    "all",
    "primers",
    "leetcode",
    "puzzles",
    "cs-theory",
    "systems",
    "rust",
    "neuroscience",
    "law-ethics",
    "operations-research",
];

#[derive(Debug, Clone)]
pub struct Article {
    pub id: &'static str,
    pub category: &'static str,
    pub title: &'static str,
    pub subtitle: &'static str,
    pub tags: &'static [&'static str],
    pub content: &'static str,
}

impl Article {
    pub fn est_minutes(&self) -> usize {
        let words = self.content.split_whitespace().count();
        (words / 200).max(1)
    }

    pub fn line_count(&self) -> usize {
        self.content.lines().count()
    }

    pub fn matches(&self, query_lower: &str) -> bool {
        if query_lower.is_empty() {
            return true;
        }
        self.title.to_ascii_lowercase().contains(query_lower)
            || self.subtitle.to_ascii_lowercase().contains(query_lower)
            || self.category.to_ascii_lowercase().contains(query_lower)
            || self
                .tags
                .iter()
                .any(|t| t.to_ascii_lowercase().contains(query_lower))
            || self.content.to_ascii_lowercase().contains(query_lower)
    }

    /// Count lines containing `query_lower` (case-insensitive) for search badges.
    pub fn content_match_count(&self, query_lower: &str) -> usize {
        if query_lower.is_empty() {
            return 0;
        }
        self.content
            .lines()
            .filter(|l| l.to_ascii_lowercase().contains(query_lower))
            .count()
    }
}

pub fn category_label(cat: &str) -> &'static str {
    match cat {
        "all" => "All Articles",
        "primers" => "Core Primers",
        "leetcode" => "LeetCode Deep Dives",
        "puzzles" => "Puzzles & Games",
        "cs-theory" => "CS Theory & Math",
        "systems" => "Systems & Crypto",
        "rust" => "Rust & Perf",
        "neuroscience" => "Neuroscience & BCI",
        "law-ethics" => "Law, Ethics & Privacy",
        "operations-research" => "Operations Research",
        _ => "Other",
    }
}

pub fn articles() -> &'static [Article] {
    static ARTICLES: OnceLock<Vec<Article>> = OnceLock::new();
    ARTICLES.get_or_init(|| {
        vec![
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

/// Filter articles by category key (`"all"` or one of `ARTICLE_CATEGORIES`) and query.
pub fn filter_articles<'a>(category: &str, query: &str) -> Vec<&'a Article> {
    let q = query.trim().to_ascii_lowercase();
    articles()
        .iter()
        .filter(|a| category == "all" || a.category == category)
        .filter(|a| a.matches(&q))
        .collect()
}

/// Return 0-indexed line numbers in `article` matching `query_lower`.
pub fn find_match_lines(article: &Article, query_lower: &str) -> Vec<usize> {
    if query_lower.is_empty() {
        return Vec::new();
    }
    article
        .content
        .lines()
        .enumerate()
        .filter_map(|(i, l)| {
            if l.to_ascii_lowercase().contains(query_lower) {
                Some(i)
            } else {
                None
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn articles_load_and_all_categories_match() {
        let all = articles();
        assert_eq!(all.len(), 21);
        for a in all {
            assert!(!a.title.is_empty());
            assert!(
                a.content.lines().count() >= 50,
                "article {} too short",
                a.id
            );
            assert!(a.est_minutes() >= 1);
            assert!(ARTICLE_CATEGORIES.contains(&a.category));
        }
    }

    #[test]
    fn filter_and_search_find_primers_and_puzzles() {
        let hits = filter_articles("all", "sprague-grundy");
        assert!(hits.iter().any(|a| a.id == "primer-puzzles-games"));
        let lines = find_match_lines(hits[0], "nim");
        assert!(!lines.is_empty());
        let theory = filter_articles("cs-theory", "");
        assert!(theory.len() >= 3);
    }
}
