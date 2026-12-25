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

/// Computes the CSS specificity of a selector string.
/// Handles `#id`, `.class`, `[attr]`, `:pseudo-class`, `::pseudo-element`,
/// element names, universal `*`, and combinators (` `, `>`, `+`, `~`).
pub fn parse_specificity(selector: &str) -> Specificity {
    let _ = selector;
    todo!("scan selector tokens and tally ids, classes, and elements")
}

/// Given matched rules in source order as `(selector, value)`, returns the winning value
/// according to highest specificity (breaking ties by later source order).
pub fn cascade_winner<'a>(rules: &[(&str, &'a str)]) -> Option<&'a str> {
    let _ = rules;
    todo!("pick rule with highest (specificity, source_index)")
}
