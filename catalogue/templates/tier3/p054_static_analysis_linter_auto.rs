//! Project 54: Static Analysis Linter & Auto-Formatter
//!
//! Classic Wadler-Lindig document pretty-printing algebra supporting
//! `Text`, `Line`, `HardLine`, `Concat`, `Nest`, and `Group`.

#[derive(Debug, Clone)]
pub enum Doc {
    Nil,
    Text(String),
    Line,
    HardLine,
    Concat(Box<Doc>, Box<Doc>),
    Nest(usize, Box<Doc>),
    Group(Box<Doc>),
}

pub fn nil() -> Doc {
    Doc::Nil
}

pub fn text(s: &str) -> Doc {
    Doc::Text(s.to_string())
}

pub fn line() -> Doc {
    Doc::Line
}

pub fn hardline() -> Doc {
    Doc::HardLine
}

pub fn concat(a: Doc, b: Doc) -> Doc {
    Doc::Concat(Box::new(a), Box::new(b))
}

pub fn nest(indent: usize, d: Doc) -> Doc {
    Doc::Nest(indent, Box::new(d))
}

pub fn group(d: Doc) -> Doc {
    Doc::Group(Box::new(d))
}

/// Renders `doc` targeting a maximum column width of `width`.
pub fn render(doc: &Doc, width: usize) -> String {
    let _ = (doc, width);
    todo!("implement Wadler-Lindig layout with Flat/Break modes and fits() check")
}
