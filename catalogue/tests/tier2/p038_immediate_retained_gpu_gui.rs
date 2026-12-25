#[test]
fn row_flex_grow_distributes_free_space() {
    let container = FlexContainer {
        direction: Direction::Row,
        width: 440.0,
        height: 100.0,
        gap: 10.0,
        padding: 10.0,
    };
    let items = [
        FlexItem { id: 1, basis: 100.0, grow: 0.0, shrink: 1.0, cross_size: 40.0, min_main: 0.0, max_main: 500.0 },
        FlexItem { id: 2, basis: 100.0, grow: 1.0, shrink: 1.0, cross_size: 40.0, min_main: 0.0, max_main: 500.0 },
        FlexItem { id: 3, basis: 100.0, grow: 2.0, shrink: 1.0, cross_size: 40.0, min_main: 0.0, max_main: 500.0 },
    ];
    // inner_main = 440 - 20 - 20 = 400; free = 100 -> grow gets +33.333 / +66.667
    let rects = solve_flex(&container, &items);
    assert_eq!(rects.len(), 3);
    assert!((rects[0].x - 10.0).abs() < 1e-4);
    assert!((rects[0].width - 100.0).abs() < 1e-4);
    assert!((rects[1].width - (100.0 + 100.0 / 3.0)).abs() < 1e-3);
    assert!((rects[2].width - (100.0 + 200.0 / 3.0)).abs() < 1e-3);
}

#[test]
fn column_flex_shrink_and_hit_test() {
    let container = FlexContainer {
        direction: Direction::Column,
        width: 200.0,
        height: 100.0,
        gap: 0.0,
        padding: 0.0,
    };
    let items = [
        FlexItem { id: 10, basis: 100.0, grow: 0.0, shrink: 1.0, cross_size: 80.0, min_main: 20.0, max_main: 200.0 },
        FlexItem { id: 20, basis: 100.0, grow: 0.0, shrink: 1.0, cross_size: 80.0, min_main: 20.0, max_main: 200.0 },
    ];
    let rects = solve_flex(&container, &items);
    assert!((rects[0].height - 50.0).abs() < 1e-4);
    assert!((rects[1].y - 50.0).abs() < 1e-4);
    assert_eq!(hit_test(&rects, 10.0, 25.0), Some(10));
    assert_eq!(hit_test(&rects, 10.0, 75.0), Some(20));
    assert_eq!(hit_test(&rects, 150.0, 10.0), None);
}

#[test]
fn empty_items_and_min_max_clamping() {
    let container = FlexContainer {
        direction: Direction::Row,
        width: 300.0,
        height: 50.0,
        gap: 0.0,
        padding: 0.0,
    };
    assert!(solve_flex(&container, &[]).is_empty());

    let items = [
        FlexItem { id: 1, basis: 50.0, grow: 1.0, shrink: 1.0, cross_size: 50.0, min_main: 60.0, max_main: 120.0 },
        FlexItem { id: 2, basis: 50.0, grow: 1.0, shrink: 1.0, cross_size: 50.0, min_main: 20.0, max_main: 100.0 },
    ];
    let rects = solve_flex(&container, &items);
    assert!((rects[0].width - 120.0).abs() < 1e-4);
    assert!((rects[1].width - 100.0).abs() < 1e-4);
}
