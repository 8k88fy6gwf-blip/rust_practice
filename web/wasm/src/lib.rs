//! WebAssembly core for the rust_practice web studio.
//!
//! Embeds the same 200-project catalogue, templates, tests, reference solutions,
//! 18 primers/articles, 189-entry reference list, and Q&A/flashcard banks that
//! power `tools/quiz_cli`. The browser calls [`api_call`] with a UTF-8 JSON
//! request and reads back a UTF-8 JSON response from linear memory.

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
    "primers",
    "leetcode",
    "puzzles",
    "cs-theory",
    "systems",
    "rust",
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
            id: "catalogue",
            label: "200-Project Catalogue",
            description: "Q&A + flashcards from the 200-project master catalogue",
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
    fn catalogue_embeds_all_200_projects_and_files() {
        let all = projects();
        assert_eq!(all.len(), 200);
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
        assert_eq!(projects["projects"].as_array().unwrap().len(), 200);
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
        assert_eq!(articles["articles"].as_array().unwrap().len(), 18);
        let cards = call(json!({"action":"cards"}));
        let banks = cards["banks"].as_array().unwrap();
        assert_eq!(banks.len(), 3);
        assert!(banks
            .iter()
            .all(|b| !b["cards"].as_array().unwrap().is_empty()));
        let refs = call(json!({"action":"references"}));
        let cats = refs["categories"].as_array().unwrap();
        let total: usize = cats
            .iter()
            .map(|c| c["entries"].as_array().unwrap().len())
            .sum();
        assert!(total >= 180, "only {total} references");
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
