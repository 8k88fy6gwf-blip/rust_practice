use super::*;

#[test]
fn token_bucket_allows_burst_then_limits_rate() {
    let mut tb = TokenBucket::new(10.0, 2.0);
    assert!(tb.allow(10.0, 0.0));
    assert!(!tb.allow(1.0, 0.0));
    assert!(!tb.allow(1.0, 0.49));
    assert!(tb.allow(1.0, 0.5), "one token accrued after 0.5s at rate 2");
    assert!(!tb.allow(100.0, 100.0), "bucket capped at capacity");
    assert!((tb.tokens(100.0) - 10.0).abs() < 1e-12);
    let mut refill = TokenBucket::new(5.0, 1.0);
    refill.allow(5.0, 0.0);
    assert!((refill.refill_after_idle(3.0) - 3.0).abs() < 1e-12);
}

#[test]
fn wfq_shares_bandwidth_by_weight() {
    let mut sched = WfqScheduler::new(&[3.0, 1.0]);
    for id in 0..4u64 { assert!(sched.enqueue(0, id, 1)); }
    for id in 100..104u64 { assert!(sched.enqueue(1, id, 1)); }
    let mut order = Vec::new();
    while let Some(item) = sched.dequeue() { order.push(item); }
    assert_eq!(order.len(), 8);
    let first_four: Vec<usize> = order[..4].iter().map(|x| x.0).collect();
    let flow0_count = first_four.iter().filter(|&&f| f == 0).count();
    assert_eq!(flow0_count, 3, "weight 3 flow should get 3 of first 4 packets: {:?}", first_four);
    assert_eq!(sched.enqueued, 8);
    assert_eq!(sched.dequeued, 8);
    assert!(sched.is_empty());
}

#[test]
fn enqueue_validation_and_empty_dequeue() {
    let mut sched = WfqScheduler::new(&[1.0, 2.0]);
    assert_eq!(sched.dequeue(), None);
    assert!(!sched.enqueue(5, 1, 10));
    assert!(!sched.enqueue(0, 1, 0));
    assert!(sched.enqueue(1, 7, 10));
    assert_eq!(sched.dequeue(), Some((1, 7)));
    assert_eq!(sched.dequeue(), None);
    assert_eq!(sched.flow_count(), 2);
    assert_eq!(sched.weights(), &[1.0, 2.0]);
    assert_eq!(sched.total_queued(), 0);
}
