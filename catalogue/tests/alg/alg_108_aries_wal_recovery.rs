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
