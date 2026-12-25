#[test]
fn vbyte_roundtrip_and_errors() {
    let nums = [0, 1, 127, 128, 16_384, u32::MAX];
    let encoded = vbyte_encode(&nums);
    assert_eq!(vbyte_decode(&encoded).unwrap(), nums);
    assert!(vbyte_decode(&[0x01, 0x02]).is_err());
}

#[test]
fn bm25_ranks_more_relevant_document_first() {
    let mut idx = InvertedIndex::new();
    idx.add_document(1, "rust systems programming language");
    idx.add_document(2, "rust rust memory safety and rust ownership");
    idx.add_document(3, "python scripting web server");

    assert_eq!(idx.doc_count(), 3);
    assert_eq!(idx.doc_freq("rust"), 2);
    assert_eq!(idx.doc_freq("missing"), 0);

    let hits = idx.search("rust", 2);
    assert_eq!(hits.len(), 2);
    assert_eq!(hits[0].0, 2);
    assert_eq!(hits[1].0, 1);
    assert!(hits[0].1 > hits[1].1);
}

#[test]
fn bm25_handles_empty_and_unknown_queries() {
    let mut idx = InvertedIndex::new();
    idx.add_document(10, "hello world");
    assert!(idx.search("nonexistent", 5).is_empty());
    assert!(idx.search("hello", 0).is_empty());
}
