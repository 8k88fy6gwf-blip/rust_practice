//! Project 08 — Static Site Generator & Markdown Compiler
//!
//! Zero-copy frontmatter parser (`---` delimited key: value headers) and a
//! lightweight pure-`std` Markdown-to-HTML renderer with HTML escaping.

use std::collections::BTreeMap;

/// Parsed document borrowing frontmatter keys/values and body directly from input.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Document<'a> {
    pub frontmatter: BTreeMap<&'a str, &'a str>,
    pub body: &'a str,
}

/// Errors returned when parsing frontmatter.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FrontmatterError {
    Unterminated,
    InvalidLine(String),
}

/// Parses optional `---` frontmatter at the start of `input`.
/// If `input` does not start with `---\n` (or `---\r\n`), returns an empty map
/// and the entire input as `body`.
pub fn parse_frontmatter<'a>(input: &'a str) -> Result<Document<'a>, FrontmatterError> {
    todo!("parse key: value pairs between opening and closing --- lines")
}

/// Renders a subset of Markdown (headings `#..###`, `- ` lists, paragraphs,
/// inline `**bold**` and `` `code` ``) into HTML with basic HTML escaping.
pub fn render_markdown(md: &str) -> String {
    todo!("convert markdown blocks and inline spans to HTML")
}
