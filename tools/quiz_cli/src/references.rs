//! Curated Rust references loaded from the repository's `RUST_REFERENCES.md`
//! and embedded into the TUI Library screen.

use std::sync::OnceLock;

const REFERENCES_MD: &str = include_str!("../../../RUST_REFERENCES.md");

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reference {
    pub title: String,
    pub url: String,
    pub description: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReferenceCategory {
    pub title: String,
    pub entries: Vec<Reference>,
}

/// Parse a Markdown reference list: `## Category` headings with
/// `- [Title](URL) — description` entries. Malformed lines are ignored.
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

/// Standard RFC 4648 base64 (used for OSC 52 clipboard sequences).
pub fn base64_encode(input: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(input.len().div_ceil(3) * 4);
    for chunk in input.chunks(3) {
        let b0 = u32::from(chunk[0]);
        let b1 = chunk.get(1).map_or(0, |&b| u32::from(b));
        let b2 = chunk.get(2).map_or(0, |&b| u32::from(b));
        let n = (b0 << 16) | (b1 << 8) | b2;
        out.push(TABLE[((n >> 18) & 63) as usize] as char);
        out.push(TABLE[((n >> 12) & 63) as usize] as char);
        if chunk.len() > 1 {
            out.push(TABLE[((n >> 6) & 63) as usize] as char);
        } else {
            out.push('=');
        }
        if chunk.len() > 2 {
            out.push(TABLE[(n & 63) as usize] as char);
        } else {
            out.push('=');
        }
    }
    out
}

/// All reference categories parsed once from the embedded Markdown file.
pub fn categories() -> &'static [ReferenceCategory] {
    static CATEGORIES: OnceLock<Vec<ReferenceCategory>> = OnceLock::new();
    CATEGORIES.get_or_init(|| parse_references(REFERENCES_MD))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_categories_entries_and_descriptions() {
        let md = r#"
# Title

## First cat

- [Alpha](https://example.com/a) — first description
- [Beta](https://example.com/b) - second description
- [Gamma](https://example.com/c)
malformed line ignored
- [](https://example.com/empty-title) — ignored
- [NoUrl]() — ignored

## Second cat

- [Local](ROADMAP.md) — local repo doc
"#;
        let cats = parse_references(md);
        assert_eq!(cats.len(), 2);
        assert_eq!(cats[0].title, "First cat");
        assert_eq!(cats[0].entries.len(), 3);
        assert_eq!(cats[0].entries[0].title, "Alpha");
        assert_eq!(cats[0].entries[0].url, "https://example.com/a");
        assert_eq!(cats[0].entries[0].description, "first description");
        assert_eq!(cats[0].entries[1].description, "second description");
        assert_eq!(cats[0].entries[2].description, "");
        assert_eq!(cats[1].title, "Second cat");
        assert_eq!(cats[1].entries[0].url, "ROADMAP.md");
    }

    #[test]
    fn base64_rfc4648_vectors() {
        let cases = [
            ("", ""),
            ("f", "Zg=="),
            ("fo", "Zm8="),
            ("foo", "Zm9v"),
            ("foob", "Zm9vYg=="),
            ("fooba", "Zm9vYmE="),
            ("foobar", "Zm9vYmFy"),
        ];
        for (text, expected) in cases {
            assert_eq!(base64_encode(text.as_bytes()), expected, "text={text}");
        }
        assert_eq!(
            base64_encode(b"https://docs.rs/tokio"),
            "aHR0cHM6Ly9kb2NzLnJzL3Rva2lv"
        );
    }

    #[test]
    fn real_reference_file_is_comprehensive_and_well_formed() {
        let cats = categories();
        assert!(cats.len() >= 10, "only {} categories", cats.len());
        let total: usize = cats.iter().map(|c| c.entries.len()).sum();
        assert!(total >= 180, "only {} entries", total);
        assert!(cats.iter().all(|c| !c.entries.is_empty()));
        assert!(cats.iter().all(|c| !c.title.is_empty()));
        for cat in cats {
            for entry in &cat.entries {
                assert!(!entry.title.is_empty());
                assert!(!entry.url.is_empty(), "missing url for {}", entry.title);
                assert!(
                    !entry.description.is_empty(),
                    "missing description for {}",
                    entry.title
                );
            }
        }
        let repo = cats
            .iter()
            .find(|c| c.title == "This repository")
            .expect("repo category");
        assert!(repo.entries.iter().any(|e| e.url == "embedded/README.md"));
        let embedded = cats
            .iter()
            .find(|c| c.title.contains("Embedded"))
            .expect("embedded category");
        assert!(embedded
            .entries
            .iter()
            .any(|e| e.title.contains("Embedded Rust Book")));
    }
}
