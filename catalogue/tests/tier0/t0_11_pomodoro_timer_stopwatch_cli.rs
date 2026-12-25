#[test]
fn formats_mm_ss_and_hh_mm_ss() {
    assert_eq!(format_duration(std::time::Duration::from_secs(0)), "00:00");
    assert_eq!(format_duration(std::time::Duration::from_secs(125)), "02:05");
    assert_eq!(
        format_duration(std::time::Duration::from_secs(3661)),
        "01:01:01"
    );
}

#[test]
fn pomodoro_cycles_through_work_and_breaks() {
    use std::time::Duration;
    let mut p = Pomodoro::new(
        Duration::from_secs(25),
        Duration::from_secs(5),
        Duration::from_secs(15),
        2,
    );
    assert_eq!(p.phase(), Phase::Work);
    assert_eq!(p.tick(Duration::from_secs(10)), 0);
    assert_eq!(p.remaining(), Duration::from_secs(15));

    assert_eq!(p.tick(Duration::from_secs(15)), 1);
    assert_eq!(p.phase(), Phase::ShortBreak);
    assert_eq!(p.remaining(), Duration::from_secs(5));

    assert_eq!(p.tick(Duration::from_secs(30)), 1);
    assert_eq!(p.phase(), Phase::LongBreak);
    assert_eq!(p.completed_work_sessions(), 2);
}

#[test]
fn stopwatch_laps_and_reset() {
    use std::time::Duration;
    let mut sw = Stopwatch::new();
    sw.advance(Duration::from_secs(12));
    assert_eq!(sw.record_lap(), Duration::from_secs(12));
    sw.advance(Duration::from_secs(8));
    assert_eq!(sw.record_lap(), Duration::from_secs(20));
    assert_eq!(sw.laps().len(), 2);
    sw.reset();
    assert_eq!(sw.elapsed(), Duration::ZERO);
    assert!(sw.laps().is_empty());
}
