#[test]
fn cgr_routes_across_earth_moon_mars_relays() {
    let contacts = [
        // Earth(0) -> Moon(1) open [10, 30), owlt 2
        Contact { from: 0, to: 1, start: 10, end: 30, owlt: 2 },
        // Moon(1) -> Mars(2) open [20, 50), owlt 180
        Contact { from: 1, to: 2, start: 20, end: 50, owlt: 180 },
        // Direct Earth(0) -> Mars(2) only opens late [100, 120), owlt 180
        Contact { from: 0, to: 2, start: 100, end: 120, owlt: 180 },
    ];
    let route = earliest_arrival(&contacts, 0, 2, 0).unwrap();
    assert_eq!(route.hops.len(), 2);
    assert_eq!(route.arrival_time, 200);
}

#[test]
fn missed_contact_window_returns_none() {
    let contacts = [
        Contact { from: 0, to: 1, start: 10, end: 20, owlt: 5 },
        Contact { from: 1, to: 2, start: 0, end: 14, owlt: 5 },
    ];
    assert_eq!(earliest_arrival(&contacts, 0, 2, 0), None);
}

#[test]
fn all_reachable_reports_earliest_times() {
    let contacts = [
        Contact { from: 0, to: 1, start: 5, end: 20, owlt: 3 },
        Contact { from: 1, to: 2, start: 10, end: 25, owlt: 4 },
    ];
    let reach = all_reachable(&contacts, 0, 0);
    assert_eq!(reach.get(&0), Some(&0));
    assert_eq!(reach.get(&1), Some(&8));
    assert_eq!(reach.get(&2), Some(&14));
}
