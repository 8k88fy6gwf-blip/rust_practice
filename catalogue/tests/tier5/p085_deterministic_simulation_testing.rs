#[test]
fn xorshift_is_deterministic_and_handles_zero_seed() {
    let mut a = XorShift64::new(0);
    let mut b = XorShift64::new(0);
    let seq_a: Vec<u64> = (0..8).map(|_| a.next_u64()).collect();
    let seq_b: Vec<u64> = (0..8).map(|_| b.next_u64()).collect();
    assert_eq!(seq_a, seq_b);
    assert!(seq_a.iter().all(|&x| x != 0));
}

#[test]
fn simulator_reproduces_identical_jittered_trace() {
    let run = |seed: u64| {
        let mut sim = Simulator::new(seed);
        for i in 0..10 {
            sim.schedule_jittered(5, 20, format!("msg-{i}"));
        }
        sim.run_all()
    };
    assert_eq!(run(42), run(42));
    assert_ne!(run(42), run(43));
}

#[test]
fn simulator_breaks_ties_by_insertion_order() {
    let mut sim = Simulator::new(7);
    sim.schedule_after(10, "first");
    sim.schedule_after(10, "second");
    sim.schedule_after(3, "earliest");
    let labels: Vec<String> = sim.run_all().into_iter().map(|e| e.label).collect();
    assert_eq!(labels, vec!["earliest", "first", "second"]);
    assert_eq!(sim.now(), 10);
}
