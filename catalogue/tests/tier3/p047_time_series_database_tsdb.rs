#[test]
fn gorilla_compresses_regular_intervals_tightly() {
    let ts: Vec<i64> = (0..100).map(|i| 1_700_000_000 + i * 60).collect();
    let encoded = encode_timestamps_gorilla(&ts);
    // 100 * 8 = 800 raw bytes; Gorilla should be < 32 bytes for constant interval!
    assert!(encoded.len() < 32, "encoded size was {}", encoded.len());
    let decoded = decode_timestamps_gorilla(&encoded, ts.len()).unwrap();
    assert_eq!(decoded, ts);
}

#[test]
fn gorilla_roundtrips_all_dod_buckets() {
    let deltas = [10_i64, 10, 15, -200, 1500, 100_000, -50_000, -50_000, -49_999];
    let mut ts = vec![1_000_i64];
    for d in deltas {
        ts.push(ts.last().unwrap() + d);
    }
    let encoded = encode_timestamps_gorilla(&ts);
    let decoded = decode_timestamps_gorilla(&encoded, ts.len()).unwrap();
    assert_eq!(decoded, ts);
}

#[test]
fn gorilla_handles_empty_and_single_and_truncation() {
    assert_eq!(encode_timestamps_gorilla(&[]), Vec::<u8>::new());
    assert_eq!(decode_timestamps_gorilla(&[], 0), Ok(vec![]));
    let one = encode_timestamps_gorilla(&[42]);
    assert_eq!(decode_timestamps_gorilla(&one, 1), Ok(vec![42]));
    assert!(decode_timestamps_gorilla(&one, 2).is_err());
}
