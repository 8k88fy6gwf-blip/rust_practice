//! Project 0.09: Personal Expense Tracker & CSV Summarizer.
//!
//! Parse simple `YYYY-MM-DD,category,amount,note` CSV expense logs and
//! aggregate monthly totals, category totals, and top spending days.

use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq)]
pub struct Expense {
    pub date: String,
    pub category: String,
    pub amount_cents: i64,
    pub note: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExpenseError {
    MalformedRow(String),
    InvalidAmount(String),
}

/// Parse CSV lines (skipping blank lines and an optional `date,...` header).
pub fn parse_csv(csv: &str) -> Result<Vec<Expense>, ExpenseError> {
    let _ = csv;
    todo!()
}

/// Sum expenses grouped by `YYYY-MM`.
pub fn monthly_totals(expenses: &[Expense]) -> BTreeMap<String, i64> {
    let _ = expenses;
    todo!()
}

/// Sum expenses grouped by category name.
pub fn category_totals(expenses: &[Expense]) -> BTreeMap<String, i64> {
    let _ = expenses;
    todo!()
}

/// Return up to `n` highest-spending dates `(date, total_cents)`, descending.
pub fn top_spending_days(expenses: &[Expense], n: usize) -> Vec<(String, i64)> {
    let _ = (expenses, n);
    todo!()
}
