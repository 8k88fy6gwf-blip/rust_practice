#[test]
fn slotted_page_insert_get_delete() {
    let mut page = SlottedPage::new(64);
    assert_eq!(page.free_space(), 60);

    let s0 = page.insert(b"hello").unwrap();
    let s1 = page.insert(b"world!").unwrap();
    assert_eq!(page.slot_count(), 2);
    assert_eq!(page.get(s0), Some(b"hello".as_slice()));
    assert_eq!(page.get(s1), Some(b"world!".as_slice()));
    assert_eq!(page.as_bytes().len(), 64);

    assert!(page.delete(s0));
    assert!(!page.delete(s0));
    assert_eq!(page.get(s0), None);
    assert_eq!(page.get(s1), Some(b"world!".as_slice()));
}

#[test]
fn slotted_page_rejects_oversized_record() {
    let mut page = SlottedPage::new(32);
    assert_eq!(page.insert(&[0u8; 40]), None);
    assert!(page.insert(&[1u8; 20]).is_some());
    assert_eq!(page.insert(&[2u8; 10]), None);
}

#[test]
fn bplus_leaf_sorted_insert_and_split() {
    let mut leaf = BPlusLeaf::new(3);
    assert!(leaf.insert(30, "c".into()).is_none());
    assert!(leaf.insert(10, "a".into()).is_none());
    assert!(leaf.insert(20, "b".into()).is_none());
    assert_eq!(leaf.get(20), Some("b"));
    // Update existing key in place without splitting
    assert!(leaf.insert(20, "B".into()).is_none());
    assert_eq!(leaf.get(20), Some("B"));

    let (sep, right) = leaf.insert(40, "d".into()).expect("must split");
    assert_eq!(sep, 30);
    assert_eq!(leaf.keys, vec![10, 20]);
    assert_eq!(right.keys, vec![30, 40]);
    assert_eq!(right.get(30), Some("c"));
    assert_eq!(right.get(40), Some("d"));
}
