#[test]
fn handles_out_of_order_events_within_lateness() {
    let mut agg = TumblingWindowAgg::new(10, 5);
    assert!(agg.ingest(2, 10).is_empty());
    assert!(agg.ingest(12, 20).is_empty()); // watermark = 7
    assert!(agg.ingest(8, 5).is_empty());   // still >= watermark 7
    let emitted = agg.ingest(16, 1);        // watermark = 11 -> closes [0, 10)
    assert_eq!(
        emitted,
        vec![WindowResult {
            window_start: 0,
            window_end: 10,
            sum: 15,
            count: 2,
        }]
    );
}

#[test]
fn drops_events_behind_watermark() {
    let mut agg = TumblingWindowAgg::new(10, 2);
    agg.ingest(20, 100); // watermark = 18
    assert!(agg.ingest(5, 999).is_empty());
    assert!(agg.ingest(17, 888).is_empty());
    assert_eq!(agg.dropped_late(), 2);
    assert_eq!(agg.watermark(), 18);
}

#[test]
fn flush_emits_remaining_windows_sorted() {
    let mut agg = TumblingWindowAgg::new(10, 100);
    agg.ingest(25, 3);
    agg.ingest(11, 4);
    agg.ingest(29, 7);
    let rest = agg.flush();
    assert_eq!(
        rest,
        vec![
            WindowResult { window_start: 10, window_end: 20, sum: 4, count: 1 },
            WindowResult { window_start: 20, window_end: 30, sum: 10, count: 2 },
        ]
    );
}
