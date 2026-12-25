//! Project 89: Browser HTML/CSS Layout & GPU Paint Engine
//!
//! Pure-`std` CSS selector specificity calculator and cascade winner resolver.

/// CSS specificity tuple `(ids, classes_attrs_pseudoclasses, elements_pseudoelements)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct Specificity {
    pub ids: u32,
    pub classes: u32,
    pub elements: u32,
}

fn is_ident_char(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'-' || b == b'_'
}

/// Computes the CSS specificity of a selector string.
/// Handles `#id`, `.class`, `[attr]`, `:pseudo-class`, `::pseudo-element`,
/// element names, universal `*`, and combinators (` `, `>`, `+`, `~`).
pub fn parse_specificity(selector: &str) -> Specificity {
    let bytes = selector.as_bytes();
    let mut spec = Specificity::default();
    let mut i = 0;

    while i < bytes.len() {
        match bytes[i] {
            b' ' | b'\t' | b'\n' | b'>' | b'+' | b'~' | b'*' => {
                i += 1;
            }
            b'#' => {
                i += 1;
                while i < bytes.len() && is_ident_char(bytes[i]) {
                    i += 1;
                }
                spec.ids += 1;
            }
            b'.' => {
                i += 1;
                while i < bytes.len() && is_ident_char(bytes[i]) {
                    i += 1;
                }
                spec.classes += 1;
            }
            b'[' => {
                i += 1;
                while i < bytes.len() && bytes[i] != b']' {
                    i += 1;
                }
                if i < bytes.len() {
                    i += 1;
                }
                spec.classes += 1;
            }
            b':' => {
                let is_pseudo_elem = i + 1 < bytes.len() && bytes[i + 1] == b':';
                i += if is_pseudo_elem { 2 } else { 1 };
                while i < bytes.len() && is_ident_char(bytes[i]) {
                    i += 1;
                }
                if is_pseudo_elem {
                    spec.elements += 1;
                } else {
                    spec.classes += 1;
                }
            }
            b if is_ident_char(b) => {
                while i < bytes.len() && is_ident_char(bytes[i]) {
                    i += 1;
                }
                spec.elements += 1;
            }
            _ => {
                i += 1;
            }
        }
    }
    spec
}

/// Given matched rules in source order as `(selector, value)`, returns the winning value
/// according to highest specificity (breaking ties by later source order).
pub fn cascade_winner<'a>(rules: &[(&str, &'a str)]) -> Option<&'a str> {
    rules
        .iter()
        .enumerate()
        .max_by_key(|(idx, (sel, _))| (parse_specificity(sel), *idx))
        .map(|(_, (_, val))| *val)
}
