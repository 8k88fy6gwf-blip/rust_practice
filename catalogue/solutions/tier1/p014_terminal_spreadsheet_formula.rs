//! Project 14 — Terminal Spreadsheet & Formula Engine — Reference Solution

use std::collections::{BTreeMap, HashSet};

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

fn parse_coord(s: &str) -> Result<(u32, u32), SheetError> {
    let split = s
        .find(|c: char| c.is_ascii_digit())
        .ok_or_else(|| SheetError::InvalidFormula(s.to_string()))?;
    let (col_s, row_s) = s.split_at(split);
    if col_s.is_empty() || !col_s.bytes().all(|b| b.is_ascii_uppercase()) {
        return Err(SheetError::InvalidFormula(s.to_string()));
    }
    let mut col = 0u32;
    for b in col_s.bytes() {
        col = col * 26 + u32::from(b - b'A' + 1);
    }
    let row: u32 = row_s
        .parse()
        .map_err(|_| SheetError::InvalidFormula(s.to_string()))?;
    if row == 0 {
        return Err(SheetError::InvalidFormula(s.to_string()));
    }
    Ok((col, row))
}

fn format_coord(mut col: u32, row: u32) -> String {
    let mut letters = Vec::new();
    while col > 0 {
        let rem = (col - 1) % 26;
        letters.push((b'A' + rem as u8) as char);
        col = (col - 1) / 26;
    }
    letters.reverse();
    let col_s: String = letters.into_iter().collect();
    format!("{col_s}{row}")
}

impl Sheet {
    /// Creates an empty spreadsheet.
    pub fn new() -> Self {
        Self {
            cells: BTreeMap::new(),
        }
    }

    /// Sets a cell (e.g. `"A1"`) to a numeric string or formula starting with `'='`.
    pub fn set(&mut self, coord: &str, raw: &str) {
        self.cells
            .insert(coord.trim().to_ascii_uppercase(), raw.trim().to_string());
    }

    /// Evaluates all cells in topological order, detecting circular dependencies.
    pub fn evaluate_all(&self) -> Result<BTreeMap<String, f64>, SheetError> {
        let mut memo = BTreeMap::new();
        let mut visiting = HashSet::new();
        for key in self.cells.keys() {
            self.eval_cell(key, &mut memo, &mut visiting)?;
        }
        Ok(memo)
    }

    fn eval_cell(
        &self,
        coord: &str,
        memo: &mut BTreeMap<String, f64>,
        visiting: &mut HashSet<String>,
    ) -> Result<f64, SheetError> {
        if let Some(&v) = memo.get(coord) {
            return Ok(v);
        }
        if visiting.contains(coord) {
            return Err(SheetError::Cycle(coord.to_string()));
        }
        let raw = self
            .cells
            .get(coord)
            .ok_or_else(|| SheetError::UnknownCell(coord.to_string()))?;

        visiting.insert(coord.to_string());
        let val = if let Some(expr) = raw.strip_prefix('=') {
            self.eval_expr_str(expr, memo, visiting)?
        } else {
            raw.parse::<f64>()
                .map_err(|_| SheetError::InvalidFormula(raw.clone()))?
        };
        visiting.remove(coord);
        memo.insert(coord.to_string(), val);
        Ok(val)
    }

    fn eval_expr_str(
        &self,
        expr: &str,
        memo: &mut BTreeMap<String, f64>,
        visiting: &mut HashSet<String>,
    ) -> Result<f64, SheetError> {
        let bytes = expr.as_bytes();
        let mut pos = 0;
        let v = self.parse_add(expr, bytes, &mut pos, memo, visiting)?;
        skip_ws(bytes, &mut pos);
        if pos != bytes.len() {
            return Err(SheetError::InvalidFormula(expr.to_string()));
        }
        Ok(v)
    }

    fn parse_add(
        &self,
        expr: &str,
        bytes: &[u8],
        pos: &mut usize,
        memo: &mut BTreeMap<String, f64>,
        visiting: &mut HashSet<String>,
    ) -> Result<f64, SheetError> {
        let mut lhs = self.parse_mul(expr, bytes, pos, memo, visiting)?;
        loop {
            skip_ws(bytes, pos);
            match bytes.get(*pos).copied() {
                Some(b'+') => {
                    *pos += 1;
                    lhs += self.parse_mul(expr, bytes, pos, memo, visiting)?;
                }
                Some(b'-') => {
                    *pos += 1;
                    lhs -= self.parse_mul(expr, bytes, pos, memo, visiting)?;
                }
                _ => break,
            }
        }
        Ok(lhs)
    }

    fn parse_mul(
        &self,
        expr: &str,
        bytes: &[u8],
        pos: &mut usize,
        memo: &mut BTreeMap<String, f64>,
        visiting: &mut HashSet<String>,
    ) -> Result<f64, SheetError> {
        let mut lhs = self.parse_primary(expr, bytes, pos, memo, visiting)?;
        loop {
            skip_ws(bytes, pos);
            match bytes.get(*pos).copied() {
                Some(b'*') => {
                    *pos += 1;
                    lhs *= self.parse_primary(expr, bytes, pos, memo, visiting)?;
                }
                Some(b'/') => {
                    *pos += 1;
                    let rhs = self.parse_primary(expr, bytes, pos, memo, visiting)?;
                    if rhs == 0.0 {
                        return Err(SheetError::DivisionByZero);
                    }
                    lhs /= rhs;
                }
                _ => break,
            }
        }
        Ok(lhs)
    }

    fn parse_primary(
        &self,
        expr: &str,
        bytes: &[u8],
        pos: &mut usize,
        memo: &mut BTreeMap<String, f64>,
        visiting: &mut HashSet<String>,
    ) -> Result<f64, SheetError> {
        skip_ws(bytes, pos);
        if *pos >= bytes.len() {
            return Err(SheetError::InvalidFormula(expr.to_string()));
        }
        if bytes[*pos] == b'(' {
            *pos += 1;
            let v = self.parse_add(expr, bytes, pos, memo, visiting)?;
            skip_ws(bytes, pos);
            if bytes.get(*pos) != Some(&b')') {
                return Err(SheetError::InvalidFormula(expr.to_string()));
            }
            *pos += 1;
            return Ok(v);
        }
        if bytes[*pos].is_ascii_digit() || bytes[*pos] == b'.' {
            let start = *pos;
            while *pos < bytes.len() && (bytes[*pos].is_ascii_digit() || bytes[*pos] == b'.') {
                *pos += 1;
            }
            return expr[start..*pos]
                .parse::<f64>()
                .map_err(|_| SheetError::InvalidFormula(expr[start..*pos].to_string()));
        }
        if bytes[*pos].is_ascii_alphabetic() {
            let start = *pos;
            while *pos < bytes.len() && bytes[*pos].is_ascii_alphanumeric() {
                *pos += 1;
            }
            let ident = expr[start..*pos].to_ascii_uppercase();
            skip_ws(bytes, pos);
            if ident == "SUM" && bytes.get(*pos) == Some(&b'(') {
                *pos += 1;
                let inner_start = *pos;
                while *pos < bytes.len() && bytes[*pos] != b')' {
                    *pos += 1;
                }
                if bytes.get(*pos) != Some(&b')') {
                    return Err(SheetError::InvalidFormula(expr.to_string()));
                }
                let range_str = expr[inner_start..*pos].trim().to_ascii_uppercase();
                *pos += 1;
                let (a_s, b_s) = range_str
                    .split_once(':')
                    .ok_or_else(|| SheetError::InvalidFormula(range_str.clone()))?;
                let (c1, r1) = parse_coord(a_s.trim())?;
                let (c2, r2) = parse_coord(b_s.trim())?;
                let mut total = 0.0;
                for c in c1.min(c2)..=c1.max(c2) {
                    for r in r1.min(r2)..=r1.max(r2) {
                        let key = format_coord(c, r);
                        total += self.eval_cell(&key, memo, visiting)?;
                    }
                }
                return Ok(total);
            }
            return self.eval_cell(&ident, memo, visiting);
        }
        Err(SheetError::InvalidFormula(expr.to_string()))
    }
}

fn skip_ws(bytes: &[u8], pos: &mut usize) {
    while *pos < bytes.len() && bytes[*pos].is_ascii_whitespace() {
        *pos += 1;
    }
}
