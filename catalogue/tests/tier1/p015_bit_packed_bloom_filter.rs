#[test]
fn zero_false_negatives() {
    let mut bf = BloomFilter::new(2048, 5);
    for i in 0..100 {
        let key = format!("key-{i}");
        bf.insert(key.as_bytes());
    }
    for i in 0..100 {
        let key = format!("key-{i}");
        assert!(bf.contains(key.as_bytes()), "false negative for {key}");
    }
    assert!(bf.count_ones() > 0);
}

#[test]
fn low_false_positive_rate_on_absent_items() {
    let mut bf = BloomFilter::new(4096, 6);
    for i in 0..200 {
        bf.insert(format!("present-{i}").as_bytes());
    }
    let mut fps = 0;
    for i in 0..1000 {
        if bf.contains(format!("absent-{i}").as_bytes()) {
            fps += 1;
        }
    }
    // Expected FP rate is well below 2% for m=4096, n=200, k=6.
    assert!(fps < 20, "too many false positives: {fps}");
}

#[test]
fn clear_resets_filter() {
    let mut bf = BloomFilter::new(128, 3);
    bf.insert(b"hello");
    assert!(bf.contains(b"hello"));
    bf.clear();
    assert_eq!(bf.count_ones(), 0);
    assert!(!bf.contains(b"hello"));
}

#[test]
fn memory_is_bit_packed_in_u64_words() {
    let bf = BloomFilter::new(1000, 4);
    assert_eq!(bf.num_bits(), 1000);
    assert!(std::mem::size_of_val(&bf) <= 64);
}
