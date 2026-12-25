//! Project 0.06: Markdown Link Extractor & Plaintext Stripper — Reference Solution.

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

pub fn extract_links<'a>(markdown: &'a str) -> Vec<Link<'a>> {
    let mut links = Vec::new();
    let mut rest = markdown;

    while let Some(open_bracket) = rest.find('[') {
        let is_image = open_bracket > 0 && rest.as_bytes()[open_bracket - 1] == b'!';
        let after_open = &rest[open_bracket + 1..];
        let Some(close_bracket) = after_open.find(']') else {
            break;
        };
        let label = &after_open[..close_bracket];
        if let Some(nested) = label.find('[') {
            rest = &after_open[nested..];
            continue;
        }
        let after_close = &after_open[close_bracket + 1..];

        if !is_image && after_close.starts_with('(') {
            if let Some(close_paren) = after_close[1..].find(')') {
                let url = after_close[1..1 + close_paren].trim();
                if !url.is_empty() {
                    links.push(Link { label, url });
                }
                rest = &after_close[1 + close_paren + 1..];
                continue;
            }
        }
        rest = after_close;
    }
    links
}

pub fn extract_headings<'a>(markdown: &'a str) -> Vec<Heading<'a>> {
    let mut headings = Vec::new();
    for line in markdown.lines() {
        let trimmed = line.trim_start();
        let level = trimmed.bytes().take_while(|&b| b == b'#').count();
        if (1..=6).contains(&level) {
            let after_hashes = &trimmed[level..];
            if let Some(text) = after_hashes.strip_prefix(' ') {
                headings.push(Heading {
                    level,
                    text: text.trim(),
                });
            }
        }
    }
    headings
}

fn strip_links_in_line(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut rest = line;
    while let Some(open) = rest.find('[') {
        out.push_str(&rest[..open]);
        let after_open = &rest[open + 1..];
        if let Some(close_b) = after_open.find(']') {
            let label = &after_open[..close_b];
            let after_b = &after_open[close_b + 1..];
            if let Some(paren_rest) = after_b.strip_prefix('(') {
                if let Some(close_p) = paren_rest.find(')') {
                    out.push_str(label);
                    rest = &paren_rest[close_p + 1..];
                    continue;
                }
            }
        }
        out.push('[');
        rest = after_open;
    }
    out.push_str(rest);
    out
}

pub fn strip_to_plaintext(markdown: &str) -> String {
    let mut lines_out = Vec::new();
    for line in markdown.lines() {
        let trimmed = line.trim_start();
        let level = trimmed.bytes().take_while(|&b| b == b'#').count();
        let body = if (1..=6).contains(&level) && trimmed[level..].starts_with(' ') {
            trimmed[level + 1..].trim()
        } else {
            line
        };
        let without_links = strip_links_in_line(body);
        let cleaned = without_links
            .replace("**", "")
            .replace(['*', '`'], "");
        lines_out.push(cleaned);
    }
    lines_out.join("\n")
}
