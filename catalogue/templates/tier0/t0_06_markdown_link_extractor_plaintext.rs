//! Project 0.06: Markdown Link Extractor & Plaintext Stripper.
//!
//! Extract Markdown `[label](url)` links and headings using safe `&str`
//! borrowing, and strip simple inline/heading markup to plaintext.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Link<'a> {
    pub label: &'a str,
    pub url: &'a str,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Heading<'a> {
    pub level: usize,
    pub text: &'a str,
}

/// Extract all non-image `[label](url)` links in document order.
pub fn extract_links<'a>(markdown: &'a str) -> Vec<Link<'a>> {
    let _ = markdown;
    todo!()
}

/// Extract ATX headings (`# Heading` through `###### Heading`).
pub fn extract_headings<'a>(markdown: &'a str) -> Vec<Heading<'a>> {
    let _ = markdown;
    todo!()
}

/// Strip ATX heading markers, `[label](url)` syntax (keeping `label`),
/// and inline emphasis markers (`**`, `*`, `` ` ``).
pub fn strip_to_plaintext(markdown: &str) -> String {
    let _ = markdown;
    todo!()
}
