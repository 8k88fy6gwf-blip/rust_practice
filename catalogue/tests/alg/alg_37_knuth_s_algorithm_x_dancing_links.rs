#[test]
fn dlx_solves_knuth_paper_example() {
    let mut dlx = Dlx::new(7);
    dlx.add_row(0, &[0, 3, 6]);
    dlx.add_row(1, &[0, 3]);
    dlx.add_row(2, &[3, 4, 6]);
    dlx.add_row(3, &[2, 4, 5]);
    dlx.add_row(4, &[1, 2, 5, 6]);
    dlx.add_row(5, &[1, 6]);

    let mut sol = dlx.solve_one().expect("unique exact cover exists");
    sol.sort();
    assert_eq!(sol, vec![1, 3, 5]);
}

#[test]
fn dlx_detects_unsatisfiable_instance() {
    let mut dlx = Dlx::new(3);
    dlx.add_row(0, &[0, 1]);
    dlx.add_row(1, &[1, 2]);
    dlx.add_row(2, &[0, 2]);
    assert_eq!(dlx.solve_one(), None);
}

#[test]
fn dlx_solves_4x4_latin_square_cell_constraints() {
    // 16 cell constraints + 16 row-val + 16 col-val = 48 columns
    let n = 4usize;
    let mut dlx = Dlx::new(3 * n * n);
    let mut id_map = Vec::new();
    for r in 0..n {
        for c in 0..n {
            for v in 0..n {
                let id = id_map.len();
                id_map.push((r, c, v));
                dlx.add_row(id, &[r * n + c, n * n + r * n + v, 2 * n * n + c * n + v]);
            }
        }
    }
    let sol = dlx.solve_one().expect("latin square exists");
    assert_eq!(sol.len(), 16);
    let mut grid = [[99usize; 4]; 4];
    for id in sol {
        let (r, c, v) = id_map[id];
        grid[r][c] = v;
    }
    for i in 0..4 {
        let mut row = grid[i];
        row.sort();
        assert_eq!(row, [0, 1, 2, 3]);
        let mut col = [grid[0][i], grid[1][i], grid[2][i], grid[3][i]];
        col.sort();
        assert_eq!(col, [0, 1, 2, 3]);
    }
}
