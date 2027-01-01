//! Starter for Apriori, FP-Growth, and association rule metrics.

pub fn apriori(transactions: &[Vec<u32>], min_support: f64) -> Vec<(Vec<u32>, usize)> { todo!() }
pub fn fp_growth(transactions: &[Vec<u32>], min_support: f64) -> Vec<(Vec<u32>, usize)> { todo!() }
pub fn rule_confidence_lift(antecedent: &[u32], consequent: &[u32], transactions: &[Vec<u32>]) -> Option<(f64, f64)> { todo!() }
