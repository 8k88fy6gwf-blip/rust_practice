//! Embedded 300-Project Must-Do Rust Projects Master Catalogue.
//!
//! Loaded once from `catalogue/projects-data.json` via `include_str!` so the
//! TUI works from any directory without needing runtime file lookups.

use serde::Deserialize;
use std::collections::BTreeSet;
use std::path::Path;
use std::sync::OnceLock;

const PROJECTS_JSON: &str = include_str!("../../../catalogue/projects-data.json");

pub const TIER_ORDER: &[&str] = &[
    "all", "tier0", "tier1", "tier2", "tier3", "tier4", "tier5", "tier_god", "lc", "alg",
];

#[derive(Debug, Clone, Deserialize)]
pub struct CatalogueProject {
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

impl CatalogueProject {
    pub fn grader_init_cmd(&self) -> String {
        format!(
            "./catalogue/project_grader/pgrade init --project {}",
            self.code
        )
    }

    pub fn grader_grade_cmd(&self) -> String {
        format!(
            "./catalogue/project_grader/pgrade grade --project {}",
            self.code
        )
    }

    pub fn matches(&self, query_lower: &str) -> bool {
        if query_lower.is_empty() {
            return true;
        }
        self.id.to_ascii_lowercase().contains(query_lower)
            || self.code.to_ascii_lowercase().contains(query_lower)
            || self.title.to_ascii_lowercase().contains(query_lower)
            || self.concepts.to_ascii_lowercase().contains(query_lower)
            || self.summary.to_ascii_lowercase().contains(query_lower)
            || self.stack.to_ascii_lowercase().contains(query_lower)
    }
}

#[derive(Debug, Deserialize)]
struct CatalogueEnvelope {
    projects: Vec<CatalogueProject>,
}

pub fn tier_label(tier: &str) -> &'static str {
    match tier {
        "all" => "All (300)",
        "tier0" => "Tier 0 · Ramp",
        "tier1" => "Tier 1 · Found.",
        "tier2" => "Tier 2 · Prod.",
        "tier3" => "Tier 3 · Domain",
        "tier4" => "Tier 4 · Unsafe",
        "tier5" => "Tier 5 · Grand",
        "tier_god" => "Tier God",
        "lc" => "LeetCode",
        "alg" => "Alg HoF",
        _ => "Other",
    }
}

pub fn tier_full_name(tier: &str) -> &'static str {
    match tier {
        "all" => "All Tiers (300 projects)",
        "tier0" => "Tier 0 — Absolute Beginner & Fluency Ramp",
        "tier1" => "Tier 1 — Educational Foundations",
        "tier2" => "Tier 2 — Production Architecture & Async",
        "tier3" => "Tier 3 — Interop, WASM, Data, Embedded & Security",
        "tier4" => "Tier 4 — Advanced Systems, unsafe & Internals",
        "tier5" => "Tier 5 — Grandmaster Challenges",
        "tier_god" => "Tier God — Frontier of Technology & Knowledge",
        "lc" => "LeetCode Tier — Competitive Mastery",
        "alg" => "Algorithms Hall of Fame — 140 Landmarks",
        _ => "Unknown Tier",
    }
}

/// All 300 catalogue projects parsed once from the embedded JSON dataset.
pub fn projects() -> &'static [CatalogueProject] {
    static PROJECTS: OnceLock<Vec<CatalogueProject>> = OnceLock::new();
    PROJECTS.get_or_init(|| {
        let env: CatalogueEnvelope =
            serde_json::from_str(PROJECTS_JSON).expect("embedded projects-data.json is valid");
        env.projects
    })
}

/// Filter projects by tier key (`"all"` or `"tier0"`..`"alg"`) and search query.
pub fn filter_projects<'a>(tier: &str, query: &str) -> Vec<&'a CatalogueProject> {
    let q = query.trim().to_ascii_lowercase();
    projects()
        .iter()
        .filter(|p| tier == "all" || p.tier == tier)
        .filter(|p| p.matches(&q))
        .collect()
}

/// Count projects in a given tier.
pub fn tier_count(tier: &str) -> usize {
    if tier == "all" {
        projects().len()
    } else {
        projects().iter().filter(|p| p.tier == tier).count()
    }
}

/// Best-effort scan of `submissions/catalogue/` to mark submitted projects in the TUI.
pub fn scan_submitted_projects(repo_root: &Path) -> BTreeSet<String> {
    let base = repo_root.join("submissions").join("catalogue");
    let mut found = BTreeSet::new();
    for p in projects() {
        if base.join(&p.submission).exists() {
            found.insert(p.id.clone());
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_catalogue_has_all_200_projects_and_9_tiers() {
        let all = projects();
        assert_eq!(all.len(), 300);
        assert_eq!(tier_count("tier0"), 20);
        assert_eq!(tier_count("tier1"), 20);
        assert_eq!(tier_count("tier2"), 20);
        assert_eq!(tier_count("tier3"), 20);
        assert_eq!(tier_count("tier4"), 20);
        assert_eq!(tier_count("tier5"), 20);
        assert_eq!(tier_count("tier_god"), 20);
        assert_eq!(tier_count("lc"), 20);
        assert_eq!(tier_count("alg"), 140);
        for p in all {
            assert_eq!(p.hints.len(), 3, "project {} hints", p.id);
            assert!(p.exercises.len() >= 3, "project {} exercises", p.id);
            assert!(!p.references.is_empty(), "project {} refs", p.id);
        }
    }

    #[test]
    fn filter_by_tier_and_query() {
        let hits = filter_projects("alg", "sha-256");
        assert!(!hits.is_empty());
        assert!(hits.iter().any(|p| p.code == "ALG-13"));
        let raft = filter_projects("all", "raft");
        assert!(raft.iter().any(|p| p.code == "63"));
    }
}
