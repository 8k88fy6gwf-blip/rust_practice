//! Project 0.09: Personal Expense Tracker & CSV Summarizer — Reference Solution.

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

fn parse_amount_cents(raw: &str) -> Result<i64, ExpenseError> {
    let s = raw.trim();
    if s.is_empty() {
        return Err(ExpenseError::InvalidAmount(raw.to_string()));
    }
    let (neg, digits) = if let Some(rest) = s.strip_prefix('-') {
        (true, rest)
    } else {
        (false, s)
    };
    let mut parts = digits.split('.');
    let whole_s = parts
        .next()
        .ok_or_else(|| ExpenseError::InvalidAmount(raw.to_string()))?;
    let frac_s = parts.next();
    if parts.next().is_some() {
        return Err(ExpenseError::InvalidAmount(raw.to_string()));
    }
    let whole: i64 = whole_s
        .parse()
        .map_err(|_| ExpenseError::InvalidAmount(raw.to_string()))?;
    let frac: i64 = match frac_s {
        None => 0,
        Some(f) if f.len() == 1 && f.bytes().all(|b| b.is_ascii_digit()) => {
            f.parse::<i64>().unwrap() * 10
        }
        Some(f) if f.len() == 2 && f.bytes().all(|b| b.is_ascii_digit()) => {
            f.parse::<i64>().unwrap()
        }
        Some(_) => return Err(ExpenseError::InvalidAmount(raw.to_string())),
    };
    let total = whole * 100 + frac;
    Ok(if neg { -total } else { total })
}

pub fn parse_csv(csv: &str) -> Result<Vec<Expense>, ExpenseError> {
    let mut expenses = Vec::new();
    for (idx, line) in csv.lines().enumerate() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        if idx == 0 && trimmed.to_ascii_lowercase().starts_with("date,") {
            continue;
        }
        let mut fields = trimmed.splitn(4, ',');
        let date = fields
            .next()
            .ok_or_else(|| ExpenseError::MalformedRow(trimmed.to_string()))?
            .trim();
        let category = fields
            .next()
            .ok_or_else(|| ExpenseError::MalformedRow(trimmed.to_string()))?
            .trim();
        let amount_s = fields
            .next()
            .ok_or_else(|| ExpenseError::MalformedRow(trimmed.to_string()))?
            .trim();
        let note = fields.next().unwrap_or("").trim();

        if date.len() < 7 || category.is_empty() {
            return Err(ExpenseError::MalformedRow(trimmed.to_string()));
        }
        let amount_cents = parse_amount_cents(amount_s)?;
        expenses.push(Expense {
            date: date.to_string(),
            category: category.to_string(),
            amount_cents,
            note: note.to_string(),
        });
    }
    Ok(expenses)
}

pub fn monthly_totals(expenses: &[Expense]) -> BTreeMap<String, i64> {
    let mut map = BTreeMap::new();
    for e in expenses {
        let month = e.date.get(..7).unwrap_or(&e.date).to_string();
        *map.entry(month).or_insert(0) += e.amount_cents;
    }
    map
}

pub fn category_totals(expenses: &[Expense]) -> BTreeMap<String, i64> {
    let mut map = BTreeMap::new();
    for e in expenses {
        *map.entry(e.category.clone()).or_insert(0) += e.amount_cents;
    }
    map
}

pub fn top_spending_days(expenses: &[Expense], n: usize) -> Vec<(String, i64)> {
    let mut by_day: BTreeMap<String, i64> = BTreeMap::new();
    for e in expenses {
        *by_day.entry(e.date.clone()).or_insert(0) += e.amount_cents;
    }
    let mut pairs: Vec<(String, i64)> = by_day.into_iter().collect();
    pairs.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    pairs.truncate(n);
    pairs
}
