//! Project 14 — Terminal Spreadsheet & Formula Engine
//!
//! DAG-based spreadsheet evaluator supporting numeric constants, cell
//! references (`A1`), `SUM(A1:A3)` ranges, `+ - * /`, and cycle detection.

use std::collections::BTreeMap;

/// Errors produced when parsing or evaluating a spreadsheet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SheetError {
    Cycle(String),
    UnknownCell(String),
    InvalidFormula(String),
    DivisionByZero,
}

/// Minimal in-memory spreadsheet storing raw cell contents by coordinate name.
#[derive(Debug, Default, Clone)]
pub struct Sheet {
    cells: BTreeMap<String, String>,
}

impl Sheet {
    /// Creates an empty spreadsheet.
    pub fn new() -> Self {
        todo!("initialize empty BTreeMap")
    }

    /// Sets a cell (e.g. `"A1"`) to a numeric string or formula starting with `'='`.
    pub fn set(&mut self, coord: &str, raw: &str) {
        todo!("store uppercased coord -> raw formula/value")
    }

    /// Evaluates all cells in topological order, detecting circular dependencies.
    pub fn evaluate_all(&self) -> Result<BTreeMap<String, f64>, SheetError> {
        todo!("evaluate every cell with 3-state DFS memoization (Unvisited/Visiting/Done)")
    }
}
