#[test]
fn blinker_oscillates_with_period_two() {
    let mut g = Grid::new(5, 5);
    g.set(1, 2, true);
    g.set(2, 2, true);
    g.set(3, 2, true);
    let initial = g.render();

    g.step();
    assert_eq!(g.population(), 3);
    assert!(g.get(2, 1) && g.get(2, 2) && g.get(2, 3));
    assert!(!g.get(1, 2));

    g.step();
    assert_eq!(g.render(), initial);
}

#[test]
fn glider_translates_and_wraps_toroidally() {
    let mut g = Grid::new(6, 6);
    g.place_glider(0, 0);
    assert_eq!(g.population(), 5);

    for _ in 0..4 {
        g.step();
    }
    assert_eq!(g.population(), 5);
    // After 4 steps a glider shifts by (+1, +1)
    assert!(g.get(2, 1) && g.get(3, 2) && g.get(1, 3) && g.get(2, 3) && g.get(3, 3));

    // Wrap across bottom-right edge
    for _ in 0..20 {
        g.step();
    }
    assert_eq!(g.population(), 5);
    // After 24 steps on 6x6 grid it returns to (0, 0)
    assert!(g.get(1, 0) && g.get(2, 1) && g.get(0, 2) && g.get(1, 2) && g.get(2, 2));
}

#[test]
fn block_still_life_is_stable() {
    let mut g = Grid::new(4, 4);
    g.set(1, 1, true);
    g.set(2, 1, true);
    g.set(1, 2, true);
    g.set(2, 2, true);
    let snap = g.render();
    g.step();
    assert_eq!(g.render(), snap);
}
