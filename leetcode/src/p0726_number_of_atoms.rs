//! LeetCode 0726. Number of Atoms (Hard)
//!
//! Parse the formula with a stack of atom-count maps. Parentheses push a fresh
//! scope, and the multiplier after `)` scales the popped scope into its parent.
//! A `BTreeMap` keeps the final element names alphabetically sorted.
//! Time O(L log L) for formula length L, space O(L).

use std::collections::BTreeMap;

pub struct Solution;

impl Solution {
    pub fn count_of_atoms(formula: String) -> String {
        let bytes = formula.as_bytes();
        let mut stack: Vec<BTreeMap<String, i64>> = vec![BTreeMap::new()];
        let mut i = 0usize;

        while i < bytes.len() {
            match bytes[i] {
                b'(' => {
                    stack.push(BTreeMap::new());
                    i += 1;
                }
                b')' => {
                    i += 1;
                    let multiplier = parse_number(bytes, &mut i);
                    if let Some(group) = stack.pop() {
                        if let Some(parent) = stack.last_mut() {
                            for (atom, count) in group {
                                *parent.entry(atom).or_insert(0) += count * multiplier;
                            }
                        }
                    }
                }
                b'A'..=b'Z' => {
                    let start = i;
                    i += 1;
                    while i < bytes.len() && bytes[i].is_ascii_lowercase() {
                        i += 1;
                    }
                    let atom = formula[start..i].to_string();
                    let multiplier = parse_number(bytes, &mut i);
                    if let Some(top) = stack.last_mut() {
                        *top.entry(atom).or_insert(0) += multiplier;
                    }
                }
                _ => i += 1,
            }
        }

        let counts = stack.pop().unwrap_or_default();
        let mut result = String::new();
        for (atom, count) in counts {
            result.push_str(&atom);
            if count > 1 {
                result.push_str(&count.to_string());
            }
        }
        result
    }
}

fn parse_number(bytes: &[u8], i: &mut usize) -> i64 {
    let mut value = 0i64;
    let mut has_digits = false;
    while *i < bytes.len() && bytes[*i].is_ascii_digit() {
        value = value * 10 + (bytes[*i] - b'0') as i64;
        *i += 1;
        has_digits = true;
    }
    if has_digits {
        value
    } else {
        1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_1() {
        assert_eq!(Solution::count_of_atoms("H2O".to_string()), "H2O");
    }

    #[test]
    fn example_2() {
        assert_eq!(Solution::count_of_atoms("Mg(OH)2".to_string()), "H2MgO2");
    }

    #[test]
    fn example_3() {
        assert_eq!(
            Solution::count_of_atoms("K4(ON(SO3)2)2".to_string()),
            "K4N2O14S4"
        );
    }

    #[test]
    fn edge_cases() {
        assert_eq!(Solution::count_of_atoms("H".to_string()), "H");
        assert_eq!(
            Solution::count_of_atoms("C6H12O6".to_string()),
            "C6H12O6"
        );
        assert_eq!(
            Solution::count_of_atoms("Fe3O4".to_string()),
            "Fe3O4"
        );
        assert_eq!(Solution::count_of_atoms("(H2O)2".to_string()), "H4O2");
        assert_eq!(Solution::count_of_atoms("((H)2)3".to_string()), "H6");
    }
}
