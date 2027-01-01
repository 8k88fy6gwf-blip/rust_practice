#[test]
fn rope_matches_string_oracle() {
    let mut rope = Rope::from_str("hello world");
    let mut oracle = "hello world".to_string();
    rope.insert(5, ",");
    oracle.insert(5, ',');
    rope.delete(0, 6);
    oracle.replace_range(0..6, "");
    rope.insert(rope.len(), "!");
    oracle.push('!');
    assert_eq!(rope.to_string(), oracle);
    let (a, b) = rope.split(3);
    assert_eq!(format!("{}{}", a.to_string(), b.to_string()), oracle);
    assert_eq!(rope.len(), oracle.len());
}

#[test]
fn piece_table_editing_against_oracle() {
    let mut pt = PieceTable::new("the quick brown fox");
    let mut s = "the quick brown fox".to_string();
    pt.insert(4, "very ");
    s.insert_str(4, "very ");
    pt.delete(4, 5);
    s.replace_range(4..9, "");
    pt.append(" jumps!");
    s.push_str(" jumps!");
    pt.insert(0, ">> ");
    s.insert_str(0, ">> ");
    assert_eq!(pt.to_string(), s);
    assert_eq!(pt.len(), s.len());
    pt.delete(0, 100);
    assert!(pt.is_empty());
}

#[test]
fn gap_buffer_moves_and_edits_like_string() {
    let mut gb = GapBuffer::new(4);
    for (i, &b) in b"abcdef".iter().enumerate() { gb.insert(i, std::str::from_utf8(&[b]).unwrap()); }
    assert_eq!(gb.to_string(), "abcdef");
    gb.move_gap(2);
    gb.insert(2, "XY");
    assert_eq!(gb.to_string(), "abXYcdef");
    assert_eq!(gb.backspace(), Some('Y'));
    assert_eq!(gb.delete(), Some('c'));
    assert_eq!(gb.to_string(), "abXdef");
    gb.move_gap(0);
    assert_eq!(gb.backspace(), None);
    assert_eq!(gb.len(), 6);
}
