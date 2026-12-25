#[test]
fn local_insert_and_delete() {
    let mut doc = RgaDoc::new(1);
    doc.local_insert(0, 'H');
    doc.local_insert(1, 'i');
    doc.local_insert(2, '!');
    assert_eq!(doc.text(), "Hi!");
    assert!(doc.local_delete(1).is_some());
    assert_eq!(doc.text(), "H!");
    assert!(doc.local_delete(9).is_none());
}

#[test]
fn concurrent_edits_converge_under_reordering() {
    let mut a = RgaDoc::new(1);
    let mut b = RgaDoc::new(2);

    let op_h = a.local_insert(0, 'h');
    b.apply(op_h);

    let op_a1 = a.local_insert(1, 'A');
    let op_b1 = b.local_insert(1, 'B');
    let op_del_h = a.local_delete(0).unwrap();

    // Deliver in opposite orders, with duplicate op_b1
    a.apply(op_b1);
    a.apply(op_b1);

    b.apply(op_del_h);
    b.apply(op_a1);

    assert_eq!(a.text(), b.text());
    assert_eq!(a.text().len(), 2);
}

#[test]
fn state_merge_is_commutative_and_idempotent() {
    let mut a = RgaDoc::new(1);
    let mut b = RgaDoc::new(2);
    a.local_insert(0, 'x');
    b.local_insert(0, 'y');

    let mut ab = a.clone();
    ab.merge(&b);
    let mut ba = b.clone();
    ba.merge(&a);
    assert_eq!(ab.text(), ba.text());

    let before = ab.text();
    ab.merge(&b);
    assert_eq!(ab.text(), before);
}
