use std::sync::Arc;

#[test]
fn basic_insert_update_get_remove() {
    let tbl = CasTable::new(8);
    assert!(tbl.is_empty());
    assert_eq!(tbl.insert(0, 1), Err(CasError::ReservedKey));
    assert_eq!(tbl.insert(u64::MAX, 1), Err(CasError::ReservedKey));

    tbl.insert(10, 100).unwrap();
    tbl.insert(20, 200).unwrap();
    assert_eq!(tbl.get(10), Some(100));
    assert_eq!(tbl.len(), 2);

    tbl.insert(10, 150).unwrap();
    assert_eq!(tbl.get(10), Some(150));
    assert_eq!(tbl.len(), 2);

    assert_eq!(tbl.remove(10), Some(150));
    assert_eq!(tbl.remove(10), None);
    assert_eq!(tbl.get(10), None);
    assert_eq!(tbl.len(), 1);

    // Re-insert removed key.
    tbl.insert(10, 300).unwrap();
    assert_eq!(tbl.get(10), Some(300));
    assert_eq!(tbl.len(), 2);
}

#[test]
fn reports_table_full() {
    let tbl = CasTable::new(4);
    assert_eq!(tbl.capacity(), 4);
    for k in 1..=4 {
        assert_eq!(tbl.insert(k, k * 10), Ok(()));
    }
    assert_eq!(tbl.insert(5, 50), Err(CasError::TableFull));
}

#[test]
fn concurrent_disjoint_inserts_lose_no_keys() {
    let tbl = Arc::new(CasTable::new(4096));
    let threads = 4u64;
    let per_thread = 500u64;
    let handles: Vec<_> = (0..threads)
        .map(|t| {
            let tbl = Arc::clone(&tbl);
            std::thread::spawn(move || {
                for i in 1..=per_thread {
                    let k = t * 10_000 + i;
                    tbl.insert(k, k * 3).unwrap();
                }
            })
        })
        .collect();
    for h in handles {
        h.join().unwrap();
    }
    assert_eq!(tbl.len() as u64, threads * per_thread);
    for t in 0..threads {
        for i in 1..=per_thread {
            let k = t * 10_000 + i;
            assert_eq!(tbl.get(k), Some(k * 3));
        }
    }
}
