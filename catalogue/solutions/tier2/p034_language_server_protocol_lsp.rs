//! Project 34: Language Server Protocol (LSP) Implementation

use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Span {
    pub start: usize,
    pub end: usize,
    pub line: usize,
    pub col: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SymbolDef {
    pub name: String,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagnostic {
    pub message: String,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub struct DocumentIndex {
    defs: Vec<SymbolDef>,
    def_map: HashMap<String, usize>,
    refs: Vec<(Span, String)>,
    diagnostics: Vec<Diagnostic>,
}

fn is_ident_start(b: u8) -> bool {
    b.is_ascii_alphabetic() || b == b'_'
}

fn is_ident_cont(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

fn scan_idents(src: &str) -> Vec<(String, Span)> {
    let bytes = src.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    let mut line = 1;
    let mut col = 1;
    while i < bytes.len() {
        let b = bytes[i];
        if b == b'\n' {
            line += 1;
            col = 1;
            i += 1;
        } else if is_ident_start(b) {
            let start = i;
            let start_col = col;
            while i < bytes.len() && is_ident_cont(bytes[i]) {
                i += 1;
                col += 1;
            }
            out.push((
                src[start..i].to_string(),
                Span {
                    start,
                    end: i,
                    line,
                    col: start_col,
                },
            ));
        } else {
            i += 1;
            col += 1;
        }
    }
    out
}

impl DocumentIndex {
    pub fn build(src: &str) -> Self {
        let tokens = scan_idents(src);
        let mut defs: Vec<SymbolDef> = Vec::new();
        let mut def_map: HashMap<String, usize> = HashMap::new();
        let mut refs: Vec<(Span, String)> = Vec::new();
        let mut diagnostics: Vec<Diagnostic> = Vec::new();

        let mut i = 0;
        while i < tokens.len() {
            let (word, span) = &tokens[i];
            if word == "let" {
                if let Some((name, name_span)) = tokens.get(i + 1) {
                    let idx = defs.len();
                    defs.push(SymbolDef {
                        name: name.clone(),
                        span: *name_span,
                    });
                    def_map.insert(name.clone(), idx);
                    refs.push((*name_span, name.clone()));
                    i += 2;
                    continue;
                }
            }
            refs.push((*span, word.clone()));
            if !def_map.contains_key(word) {
                diagnostics.push(Diagnostic {
                    message: format!("undefined symbol `{word}`"),
                    span: *span,
                });
            }
            i += 1;
        }

        Self {
            defs,
            def_map,
            refs,
            diagnostics,
        }
    }

    pub fn definitions(&self) -> &[SymbolDef] {
        &self.defs
    }

    pub fn diagnostics(&self) -> &[Diagnostic] {
        &self.diagnostics
    }

    pub fn goto_definition(&self, offset: usize) -> Option<&Span> {
        let (_, name) = self
            .refs
            .iter()
            .find(|(span, _)| span.start <= offset && offset < span.end)?;
        let &def_idx = self.def_map.get(name)?;
        Some(&self.defs[def_idx].span)
    }

    pub fn complete_prefix(&self, prefix: &str) -> Vec<&str> {
        let mut matches: Vec<&str> = self
            .def_map
            .keys()
            .map(String::as_str)
            .filter(|name| name.starts_with(prefix))
            .collect();
        matches.sort_unstable();
        matches
    }
}
