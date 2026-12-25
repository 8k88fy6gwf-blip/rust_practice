//! Lightweight terminal Markdown renderer for primers, project specs, and cards.
//!
//! Converts Markdown into styled `ratatui::text::Line<'static>` values honoring
//! the active semantic `Theme` (including genuinely color-free `NO_COLOR` mode).

use crate::theme::Theme;
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};

/// Render full Markdown document text (headings, code blocks, lists, quotes,
/// tables, horizontal rules, inline `` `code` `` and `**bold**`).
pub fn render_markdown(md: &str, width: usize, theme: &Theme) -> Vec<Line<'static>> {
    let mut lines = Vec::new();
    let mut in_code = false;
    let mut code_lang = String::new();
    let rule_w = width.clamp(12, 84);

    for raw in md.lines() {
        let trimmed = raw.trim();

        // Fenced code blocks.
        if let Some(rest) = trimmed.strip_prefix("```") {
            if !in_code {
                in_code = true;
                code_lang = rest.trim().to_string();
                let label = if code_lang.is_empty() {
                    "code".to_string()
                } else {
                    code_lang.clone()
                };
                let dash = rule_w.saturating_sub(label.chars().count() + 4);
                lines.push(Line::from(vec![
                    Span::styled("┌─ ", theme.fg(theme.border)),
                    Span::styled(label, theme.muted_style().add_modifier(Modifier::ITALIC)),
                    Span::styled(format!(" {}", "─".repeat(dash)), theme.fg(theme.border)),
                ]));
            } else {
                in_code = false;
                code_lang.clear();
                lines.push(Line::from(Span::styled(
                    format!("└{}", "─".repeat(rule_w.saturating_sub(1))),
                    theme.fg(theme.border),
                )));
            }
            continue;
        }

        if in_code {
            lines.push(Line::from(vec![
                Span::styled("│ ", theme.fg(theme.border)),
                Span::styled(raw.to_string(), code_line_style(theme)),
            ]));
            continue;
        }

        // Blank line.
        if trimmed.is_empty() {
            lines.push(Line::from(""));
            continue;
        }

        // Horizontal rule.
        if is_horizontal_rule(trimmed) {
            lines.push(Line::from(Span::styled(
                "─".repeat(rule_w),
                theme.fg(theme.border),
            )));
            continue;
        }

        // Headings.
        if let Some(h) = trimmed.strip_prefix("# ") {
            if !lines.is_empty() {
                lines.push(Line::from(""));
            }
            lines.push(Line::from(Span::styled(
                h.trim().to_string(),
                theme.bold(theme.brand),
            )));
            lines.push(Line::from(Span::styled(
                "═".repeat(h.trim().chars().count().clamp(8, rule_w)),
                theme.fg(theme.brand),
            )));
            continue;
        }
        if let Some(h) = trimmed.strip_prefix("## ") {
            if !lines.is_empty() {
                lines.push(Line::from(""));
            }
            let title = h.trim();
            let used = title.chars().count() + 1;
            let dash = rule_w.saturating_sub(used);
            lines.push(Line::from(vec![
                Span::styled(title.to_string(), theme.bold(theme.accent)),
                Span::raw(" "),
                Span::styled("─".repeat(dash), theme.fg(theme.border)),
            ]));
            continue;
        }
        if let Some(h) = trimmed.strip_prefix("### ") {
            lines.push(Line::from(Span::styled(
                format!("▸ {}", h.trim()),
                theme.bold(theme.info),
            )));
            continue;
        }
        if let Some(h) = trimmed.strip_prefix("#### ") {
            lines.push(Line::from(Span::styled(
                h.trim().to_string(),
                theme.bold(theme.text),
            )));
            continue;
        }

        // Blockquotes.
        if let Some(q) = trimmed.strip_prefix('>') {
            let mut spans = vec![Span::styled("│ ", theme.bold(theme.accent))];
            spans.extend(parse_inline(
                q.trim_start(),
                theme,
                theme.muted_style().add_modifier(Modifier::ITALIC),
            ));
            lines.push(Line::from(spans));
            continue;
        }

        // Table rows.
        if trimmed.starts_with('|') && trimmed.ends_with('|') {
            if is_table_separator(trimmed) {
                lines.push(Line::from(Span::styled(
                    "─".repeat(trimmed.chars().count().clamp(8, rule_w)),
                    theme.fg(theme.border),
                )));
            } else {
                let cells: Vec<&str> = trimmed
                    .trim_matches('|')
                    .split('|')
                    .map(str::trim)
                    .collect();
                let mut spans = vec![Span::styled("│ ", theme.fg(theme.border))];
                for (idx, cell) in cells.iter().enumerate() {
                    if idx > 0 {
                        spans.push(Span::styled(" │ ", theme.fg(theme.border)));
                    }
                    spans.extend(parse_inline(cell, theme, theme.primary()));
                }
                spans.push(Span::styled(" │", theme.fg(theme.border)));
                lines.push(Line::from(spans));
            }
            continue;
        }

        // Unordered bullet list (preserving shallow indentation).
        let indent_len = raw.chars().take_while(|c| *c == ' ').count();
        if let Some(item) = trimmed
            .strip_prefix("- ")
            .or_else(|| trimmed.strip_prefix("* "))
        {
            let pad = " ".repeat((indent_len / 2).min(4) * 2);
            let mut spans = vec![Span::styled(format!("{pad}• "), theme.bold(theme.accent))];
            spans.extend(parse_inline(item, theme, theme.primary()));
            lines.push(Line::from(spans));
            continue;
        }

        // Numbered list.
        if let Some((num, rest)) = split_numbered(trimmed) {
            let pad = " ".repeat((indent_len / 2).min(4) * 2);
            let mut spans = vec![Span::styled(
                format!("{pad}{num}. "),
                theme.bold(theme.brand),
            )];
            spans.extend(parse_inline(rest, theme, theme.primary()));
            lines.push(Line::from(spans));
            continue;
        }

        // Normal paragraph line with inline markdown spans.
        lines.push(Line::from(parse_inline(trimmed, theme, theme.primary())));
    }

    lines
}

/// Render a single line of inline Markdown (`` `code` `` and `**bold**`).
pub fn render_inline_line(text: &str, theme: &Theme, base: Style) -> Line<'static> {
    Line::from(parse_inline(text, theme, base))
}

fn code_line_style(theme: &Theme) -> Style {
    if theme.colorized {
        Style::default().fg(theme.answer)
    } else {
        Style::default().add_modifier(Modifier::DIM)
    }
}

fn inline_code_style(theme: &Theme) -> Style {
    if theme.colorized {
        Style::default()
            .fg(theme.brand)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default().add_modifier(Modifier::UNDERLINED)
    }
}

fn is_horizontal_rule(s: &str) -> bool {
    s.len() >= 3 && s.chars().all(|c| c == '-' || c == '*' || c == '_')
}

fn is_table_separator(row: &str) -> bool {
    row.trim_matches('|')
        .split('|')
        .map(str::trim)
        .all(|c| !c.is_empty() && c.chars().all(|ch| ch == '-' || ch == ':' || ch == ' '))
}

fn split_numbered(s: &str) -> Option<(&str, &str)> {
    let dot = s.find(". ")?;
    let num = &s[..dot];
    if !num.is_empty() && num.chars().all(|c| c.is_ascii_digit()) {
        Some((num, &s[dot + 2..]))
    } else {
        None
    }
}

/// Parse `` `code` `` and `**bold**` inline tokens safely without panicking on
/// unmatched delimiters or multi-byte UTF-8.
pub fn parse_inline(text: &str, theme: &Theme, base: Style) -> Vec<Span<'static>> {
    let mut spans = Vec::new();
    let mut buf = String::new();
    let chars: Vec<char> = text.chars().collect();
    let mut i = 0;

    let flush = |buf: &mut String, spans: &mut Vec<Span<'static>>, style: Style| {
        if !buf.is_empty() {
            spans.push(Span::styled(std::mem::take(buf), style));
        }
    };

    while i < chars.len() {
        // Inline code span.
        if chars[i] == '`' {
            if let Some(rel_end) = chars[i + 1..].iter().position(|&c| c == '`') {
                flush(&mut buf, &mut spans, base);
                let code: String = chars[i + 1..i + 1 + rel_end].iter().collect();
                spans.push(Span::styled(code, inline_code_style(theme)));
                i += rel_end + 2;
                continue;
            }
        }
        // Bold span `**...**`.
        if chars[i] == '*' && i + 1 < chars.len() && chars[i + 1] == '*' {
            if let Some(end) = find_double_star(&chars, i + 2) {
                flush(&mut buf, &mut spans, base);
                let bold: String = chars[i + 2..end].iter().collect();
                spans.push(Span::styled(bold, base.add_modifier(Modifier::BOLD)));
                i = end + 2;
                continue;
            }
        }
        buf.push(chars[i]);
        i += 1;
    }
    flush(&mut buf, &mut spans, base);
    if spans.is_empty() {
        spans.push(Span::raw(String::new()));
    }
    spans
}

fn find_double_star(chars: &[char], start: usize) -> Option<usize> {
    let mut j = start;
    while j + 1 < chars.len() {
        if chars[j] == '*' && chars[j + 1] == '*' {
            return Some(j);
        }
        j += 1;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_headings_code_lists_and_tables() {
        let md = "\
# Main Title
## Section
### Subhead
- item with `code` and **bold**
1. numbered item
> quote text
| A | B |
|---|---|
| 1 | 2 |
```rust
fn main() {}
```
";
        let lines = render_markdown(md, 60, &Theme::true_color());
        let plain: String = lines
            .iter()
            .map(|l| {
                l.spans
                    .iter()
                    .map(|s| s.content.as_ref())
                    .collect::<String>()
            })
            .collect::<Vec<_>>()
            .join("\n");
        assert!(plain.contains("Main Title"));
        assert!(plain.contains("Section"));
        assert!(plain.contains("▸ Subhead"));
        assert!(plain.contains("• item with code and bold"));
        assert!(plain.contains("1. numbered item"));
        assert!(plain.contains("│ quote text"));
        assert!(plain.contains("fn main() {}"));
    }

    #[test]
    fn unmatched_delimiters_and_utf8_do_not_panic() {
        let spans = parse_inline(
            "unmatched `tick **star — café🦀",
            &Theme::no_color(),
            Style::default(),
        );
        let joined: String = spans.iter().map(|s| s.content.as_ref()).collect();
        assert!(joined.contains("café🦀"));
    }
}
