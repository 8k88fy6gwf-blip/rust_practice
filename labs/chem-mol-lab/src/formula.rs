//! Recursive-descent chemical formula parser and molar mass calculator.

use std::collections::BTreeMap;

fn atomic_weight(symbol: &str) -> Option<f64> {
    Some(match symbol {
        "H" => 1.008, "C" => 12.011, "N" => 14.007, "O" => 15.999,
        "Na" => 22.990, "Cl" => 35.45, "Ca" => 40.078, "S" => 32.06, "P" => 30.974,
        _ => return None,
    })
}

struct Parser<'a> { s: &'a [u8], pos: usize }

impl<'a> Parser<'a> {
    fn parse_group(&mut self) -> Option<BTreeMap<String, u32>> {
        let mut out = BTreeMap::new();
        while self.pos < self.s.len() {
            match self.s[self.pos] {
                b')' => break,
                b'(' => {
                    self.pos += 1;
                    let inner = self.parse_group()?;
                    if self.pos >= self.s.len() || self.s[self.pos] != b')' { return None; }
                    self.pos += 1;
                    let mult = self.parse_count()?;
                    for (el, count) in inner {
                        *out.entry(el).or_insert(0) += count * mult;
                    }
                }
                b'A'..=b'Z' => {
                    let start = self.pos;
                    self.pos += 1;
                    if self.pos < self.s.len() && self.s[self.pos].is_ascii_lowercase() { self.pos += 1; }
                    let symbol = std::str::from_utf8(&self.s[start..self.pos]).ok()?;
                    if atomic_weight(symbol).is_none() { return None; }
                    let count = self.parse_count()?;
                    *out.entry(symbol.to_string()).or_insert(0) += count;
                }
                _ => return None,
            }
        }
        Some(out)
    }
    fn parse_count(&mut self) -> Option<u32> {
        let start = self.pos;
        while self.pos < self.s.len() && self.s[self.pos].is_ascii_digit() { self.pos += 1; }
        if start == self.pos { return Some(1); }
        std::str::from_utf8(&self.s[start..self.pos]).ok()?.parse::<u32>().ok().filter(|&n| n > 0)
    }
}

pub fn parse_formula(formula: &str) -> Option<BTreeMap<String, u32>> {
    let mut p = Parser { s: formula.as_bytes(), pos: 0 };
    let result = p.parse_group()?;
    if p.pos != p.s.len() || result.is_empty() { None } else { Some(result) }
}

pub fn molar_mass(formula: &str) -> Option<f64> {
    let counts = parse_formula(formula)?;
    let mut total = 0.0;
    for (el, count) in counts { total += atomic_weight(&el)? * count as f64; }
    Some(total)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_common_formulas_and_groups() {
        let water = parse_formula("H2O").unwrap();
        assert_eq!(water.get("H"), Some(&2));
        assert_eq!(water.get("O"), Some(&1));
        let calcium_hydroxide = parse_formula("Ca(OH)2").unwrap();
        assert_eq!(calcium_hydroxide.get("Ca"), Some(&1));
        assert_eq!(calcium_hydroxide.get("O"), Some(&2));
        assert_eq!(calcium_hydroxide.get("H"), Some(&2));
        let glucose = molar_mass("C6H12O6").unwrap();
        assert!((glucose - 180.156).abs() < 0.05, "mass {glucose}");
    }

    #[test]
    fn rejects_invalid_formulas() {
        assert!(parse_formula("H2O)").is_none());
        assert!(parse_formula("Xx2").is_none());
        assert!(parse_formula("").is_none());
        assert!(parse_formula("H0").is_none());
    }
}
