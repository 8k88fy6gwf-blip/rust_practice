//! ARIES-inspired write-ahead-log recovery: analysis, redo and undo with CLRs.

use std::collections::{BTreeSet, HashMap};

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

/// Replays `log`, applying redo for updates/CLRs with higher LSN than page_lsn,
/// then undoes updates of loser transactions by appending CLR and End records.
/// Returns the sorted loser transaction ids.
pub fn recover(log: &mut Vec<LogRec>, pages: &mut HashMap<usize, Page>, flushed_lsn: usize) -> Vec<u64> {
    let initial_len = log.len();
    let mut started = BTreeSet::new();
    let mut committed = BTreeSet::new();
    let mut ended = BTreeSet::new();
    for rec in log.iter() {
        match rec {
            LogRec::Begin { txn } => { started.insert(*txn); }
            LogRec::Update { txn, .. } => { started.insert(*txn); }
            LogRec::Commit { txn } => { committed.insert(*txn); }
            LogRec::End { txn } => { ended.insert(*txn); }
            _ => {}
        }
    }
    let losers: Vec<u64> = started.iter().copied().filter(|t| !committed.contains(t) && !ended.contains(t)).collect();

    // Redo pass: replay history when page_lsn is older than the record LSN.
    for (lsn, rec) in log.iter().enumerate() {
        if lsn < flushed_lsn { continue; }
        match rec {
            LogRec::Update { page, new, .. } => {
                let p = pages.entry(*page).or_insert(Page { value: 0, page_lsn: 0 });
                if p.page_lsn < lsn { p.value = *new; p.page_lsn = lsn; }
            }
            LogRec::Clr { page, restore, .. } => {
                let p = pages.entry(*page).or_insert(Page { value: 0, page_lsn: 0 });
                if p.page_lsn < lsn { p.value = *restore; p.page_lsn = lsn; }
            }
            _ => {}
        }
    }

    // Undo pass in reverse LSN order for losers, appending CLRs whose undo_next
    // points to the previous update of the same transaction.
    let mut prev_update: Vec<Option<usize>> = vec![None; initial_len];
    let mut last_update: HashMap<u64, usize> = HashMap::new();
    for lsn in 0..initial_len {
        if let LogRec::Update { txn, .. } = &log[lsn] {
            prev_update[lsn] = last_update.insert(*txn, lsn);
        }
    }
    for lsn in (0..initial_len).rev() {
        let rec = log[lsn].clone();
        if let LogRec::Update { txn, page, old, .. } = rec {
            if losers.contains(&txn) {
                let clr_lsn = log.len();
                log.push(LogRec::Clr { txn, page, undo_next: prev_update[lsn], restore: old });
                let p = pages.entry(page).or_insert(Page { value: 0, page_lsn: 0 });
                p.value = old;
                p.page_lsn = clr_lsn;
            }
        }
    }
    for &txn in &losers { log.push(LogRec::End { txn }); }
    losers
}

pub fn simulate(pages_initial: &[(usize, i64)], log: &[LogRec]) -> (HashMap<usize, Page>, Vec<LogRec>, Vec<u64>) {
    let mut pages: HashMap<usize, Page> = pages_initial.iter().map(|&(p, v)| (p, Page { value: v, page_lsn: 0 })).collect();
    let mut local = log.to_vec();
    let losers = recover(&mut local, &mut pages, 0);
    (pages, local, losers)
}


#[cfg(test)]
mod tests {
    use super::*;
use super::*;

#[test]
fn committed_redo_and_loser_undo() {
    let log = vec![
        LogRec::Begin { txn: 1 },
        LogRec::Update { txn: 1, page: 0, old: 0, new: 10 },
        LogRec::Commit { txn: 1 },
        LogRec::Begin { txn: 2 },
        LogRec::Update { txn: 2, page: 0, old: 10, new: 99 },
        LogRec::Update { txn: 2, page: 1, old: 5, new: 7 },
    ];
    let (pages, out, losers) = simulate(&[], &log);
    assert_eq!(losers, vec![2]);
    assert_eq!(pages[&0].value, 10);
    assert_eq!(pages[&1].value, 5);
    assert!(out.iter().any(|r| matches!(r, LogRec::Clr { txn: 2, .. })));
    assert!(out.contains(&LogRec::End { txn: 2 }));
    assert_eq!(pages[&0].page_lsn, 7);
}

#[test]
fn undo_chain_restores_multiple_updates() {
    let log = vec![
        LogRec::Begin { txn: 9 },
        LogRec::Update { txn: 9, page: 3, old: 1, new: 2 },
        LogRec::Update { txn: 9, page: 3, old: 2, new: 3 },
        LogRec::Update { txn: 9, page: 3, old: 3, new: 4 },
    ];
    let mut pages = HashMap::new();
    let mut local = log.clone();
    let losers = recover(&mut local, &mut pages, 0);
    assert_eq!(losers, vec![9]);
    assert_eq!(pages[&3].value, 1);
    let clrs: Vec<_> = local.iter().filter_map(|r| if let LogRec::Clr { undo_next, .. } = r { Some(*undo_next) } else { None }).collect();
    assert_eq!(clrs, vec![Some(2), Some(1), None]);
}

#[test]
fn page_lsn_avoids_reapplying_older_redos_and_aborted_txn_undone() {
    let log = vec![
        LogRec::Begin { txn: 1 },
        LogRec::Update { txn: 1, page: 0, old: 0, new: 42 },
        LogRec::Abort { txn: 1 },
        LogRec::Begin { txn: 2 },
        LogRec::Update { txn: 2, page: 2, old: 0, new: 8 },
        LogRec::Commit { txn: 2 },
    ];
    let mut pages = HashMap::new();
    pages.insert(0, Page { value: 42, page_lsn: 10 });
    let mut local = log.clone();
    let losers = recover(&mut local, &mut pages, 0);
    assert_eq!(losers, vec![1]);
    assert_eq!(pages[&0].value, 0, "loser update undone even if initial page was newer");
    assert_eq!(pages[&2].value, 8);
    let empty: Vec<LogRec> = vec![];
    assert!(simulate(&[], &empty).2.is_empty());
}

}
