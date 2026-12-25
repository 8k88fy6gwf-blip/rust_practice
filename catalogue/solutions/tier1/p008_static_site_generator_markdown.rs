//! Project 08 — Static Site Generator & Markdown Compiler — Reference Solution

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
pub fn parse_frontmatter<'a>(input: &'a str) -> Result<Document<'a>, FrontmatterError> {
    let after_open = if let Some(rest) = input.strip_prefix("---\n") {
        rest
    } else if let Some(rest) = input.strip_prefix("---\r\n") {
        rest
    } else {
        return Ok(Document {
            frontmatter: BTreeMap::new(),
            body: input,
        });
    };

    let mut frontmatter = BTreeMap::new();
    let mut offset = 0;

    while offset < after_open.len() {
        let rest = &after_open[offset..];
        let (raw_line, next_offset) = match rest.find('\n') {
            Some(pos) => (&rest[..pos], offset + pos + 1),
            None => (rest, after_open.len()),
        };
        let line = raw_line.strip_suffix('\r').unwrap_or(raw_line);
        if line == "---" {
            return Ok(Document {
                frontmatter,
                body: &after_open[next_offset..],
            });
        }
        if !line.trim().is_empty() {
            let (k, v) = line
                .split_once(':')
                .ok_or_else(|| FrontmatterError::InvalidLine(line.to_string()))?;
            frontmatter.insert(k.trim(), v.trim().trim_matches('"'));
        }
        offset = next_offset;
    }

    Err(FrontmatterError::Unterminated)
}

fn escape_html(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            _ => out.push(ch),
        }
    }
    out
}

fn render_inline(s: &str) -> String {
    let mut out = String::new();
    let mut rest = s;
    while !rest.is_empty() {
        if let Some(after) = rest.strip_prefix("`") {
            if let Some(end) = after.find('`') {
                out.push_str("<code>");
                out.push_str(&escape_html(&after[..end]));
                out.push_str("</code>");
                rest = &after[end + 1..];
                continue;
            }
        }
        if let Some(after) = rest.strip_prefix("**") {
            if let Some(end) = after.find("**") {
                out.push_str("<strong>");
                out.push_str(&escape_html(&after[..end]));
                out.push_str("</strong>");
                rest = &after[end + 2..];
                continue;
            }
        }
        let ch = rest.chars().next().unwrap();
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            _ => out.push(ch),
        }
        rest = &rest[ch.len_utf8()..];
    }
    out
}

/// Renders a subset of Markdown into HTML with basic HTML escaping.
pub fn render_markdown(md: &str) -> String {
    let mut out = String::new();
    let mut in_list = false;

    for raw in md.lines() {
        let line = raw.trim();
        if line.is_empty() {
            if in_list {
                out.push_str("</ul>\n");
                in_list = false;
            }
            continue;
        }
        if let Some(item) = line.strip_prefix("- ") {
            if !in_list {
                out.push_str("<ul>\n");
                in_list = true;
            }
            out.push_str(&format!("<li>{}</li>\n", render_inline(item)));
            continue;
        }
        if in_list {
            out.push_str("</ul>\n");
            in_list = false;
        }
        if let Some(h) = line.strip_prefix("### ") {
            out.push_str(&format!("<h3>{}</h3>\n", render_inline(h)));
        } else if let Some(h) = line.strip_prefix("## ") {
            out.push_str(&format!("<h2>{}</h2>\n", render_inline(h)));
        } else if let Some(h) = line.strip_prefix("# ") {
            out.push_str(&format!("<h1>{}</h1>\n", render_inline(h)));
        } else {
            out.push_str(&format!("<p>{}</p>\n", render_inline(line)));
        }
    }

    if in_list {
        out.push_str("</ul>\n");
    }
    out
}
