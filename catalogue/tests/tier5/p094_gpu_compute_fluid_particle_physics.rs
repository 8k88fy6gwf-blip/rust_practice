#[test]
fn cell_coords_floor_negative_positions() {
    assert_eq!(cell_coords([0.1, 1.9, 2.0], 1.0), (0, 1, 2));
    assert_eq!(cell_coords([-0.1, -1.5, 0.0], 1.0), (-1, -2, 0));
}

#[test]
fn hash_cell_is_deterministic_and_in_bounds() {
    let h1 = hash_cell((3, -4, 5), 1024);
    let h2 = hash_cell((3, -4, 5), 1024);
    assert_eq!(h1, h2);
    assert!(h1 < 1024);
}

#[test]
fn query_neighbors_returns_only_adjacent_cells() {
    let pts = [
        [0.1, 0.1, 0.1],   // cell (0,0,0)
        [1.2, 0.2, -0.3],  // cell (1,0,-1) -> neighbor
        [5.0, 5.0, 5.0],   // cell (5,5,5) -> far away
    ];
    let mut grid = SpatialHashGrid::new(1.0);
    grid.rebuild(&pts);
    let mut n = grid.query_neighbors([0.5, 0.5, 0.5]);
    n.sort_unstable();
    assert_eq!(n, vec![0, 1]);
}
