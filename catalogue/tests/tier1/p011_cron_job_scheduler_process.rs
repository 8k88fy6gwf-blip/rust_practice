#[test]
fn wildcard_and_step_matching() {
    let cron = CronExpr::parse("*/15 9-17 * * 1-5").unwrap();
    let ok = CronTime { minute: 30, hour: 10, dom: 12, month: 4, dow: 3 };
    let bad_min = CronTime { minute: 31, hour: 10, dom: 12, month: 4, dow: 3 };
    let weekend = CronTime { minute: 0, hour: 12, dom: 12, month: 4, dow: 6 };
    assert!(cron.matches(ok));
    assert!(!cron.matches(bad_min));
    assert!(!cron.matches(weekend));
}

#[test]
fn comma_lists_and_stepped_ranges() {
    let cron = CronExpr::parse("5,20-24/2 0 1 1,6,12 *").unwrap();
    assert!(cron.matches(CronTime { minute: 5, hour: 0, dom: 1, month: 6, dow: 0 }));
    assert!(cron.matches(CronTime { minute: 22, hour: 0, dom: 1, month: 12, dow: 4 }));
    assert!(!cron.matches(CronTime { minute: 21, hour: 0, dom: 1, month: 6, dow: 0 }));
    assert!(!cron.matches(CronTime { minute: 5, hour: 0, dom: 1, month: 3, dow: 0 }));
}

#[test]
fn rejects_invalid_expressions() {
    assert!(CronExpr::parse("* * * *").is_err());
    assert!(CronExpr::parse("60 * * * *").is_err());
    assert!(CronExpr::parse("*/0 * * * *").is_err());
    assert!(CronExpr::parse("0 5-2 * * *").is_err());
    assert!(CronExpr::parse("0 0 0 * *").is_err());
}

#[test]
fn out_of_range_time_returns_false() {
    let cron = CronExpr::parse("* * * * *").unwrap();
    assert!(!cron.matches(CronTime { minute: 60, hour: 0, dom: 1, month: 1, dow: 0 }));
}
