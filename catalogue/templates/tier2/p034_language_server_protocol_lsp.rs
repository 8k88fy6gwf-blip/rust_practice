//! Project 34: Language Server Protocol (LSP) Implementation
//!
//! Implement a mini-language symbol definition span index supporting
//! go-to-definition, undefined-identifier diagnostics, and prefix completion.
//! Statements have the form `let <ident> = <expr>;`.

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

impl DocumentIndex {
    /// Scan `src` for `let <name> = <expr>;` bindings and identifier references.
    pub fn build(src: &str) -> Self {
        todo!()
    }

    pub fn definitions(&self) -> &[SymbolDef] {
        todo!()
    }

    pub fn diagnostics(&self) -> &[Diagnostic] {
        todo!()
    }

    /// Resolve the identifier at byte `offset` to its definition span.
    pub fn goto_definition(&self, offset: usize) -> Option<&Span> {
        todo!()
    }

    /// Return sorted unique symbol names starting with `prefix`.
    pub fn complete_prefix(&self, prefix: &str) -> Vec<&str> {
        todo!()
    }
}
