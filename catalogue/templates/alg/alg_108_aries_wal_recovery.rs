//! Starter for ARIES-style WAL recovery.
use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LogRec {
    Begin { txn: u64 },
    Update { txn: u64, page: usize, old: i64, new: i64 },
    Commit { txn: u64 },
    Abort { txn: u64 },
    Clr { txn: u64, page: usize, undo_next: Option<usize>, restore: i64 },
    End { txn: u64 },
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Page { pub value: i64, pub page_lsn: usize }

pub fn recover(log: &mut Vec<LogRec>, pages: &mut HashMap<usize, Page>, flushed_lsn: usize) -> Vec<u64> { todo!() }
pub fn simulate(pages_initial: &[(usize, i64)], log: &[LogRec]) -> (HashMap<usize, Page>, Vec<LogRec>, Vec<u64>) { todo!() }
