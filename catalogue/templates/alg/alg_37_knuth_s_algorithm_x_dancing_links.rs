//! ALG-37: Knuth's Algorithm X & Dancing Links (DLX).
//!
//! Pure-`std` flat index-based toroidal doubly-linked exact-cover solver with
//! the Minimum Remaining Values (MRV) column heuristic.

/// Exact cover solver using Knuth's Algorithm X with Dancing Links (DLX).
#[derive(Debug, Clone)]
pub struct Dlx {
    num_cols: usize,
    // Internal toroidal linked list arrays:
    left: Vec<usize>,
    right: Vec<usize>,
    up: Vec<usize>,
    down: Vec<usize>,
    col: Vec<usize>,
    row_id: Vec<usize>,
    size: Vec<usize>,
}

impl Dlx {
    /// Initialize an exact-cover matrix with `num_cols` primary columns.
    pub fn new(num_cols: usize) -> Self {
        let _ = num_cols;
        todo!()
    }

    /// Add a row identified by `row_id` containing `1`s at the given column indices.
    pub fn add_row(&mut self, row_id: usize, cols: &[usize]) {
        let _ = (row_id, cols);
        todo!()
    }

    /// Search for one exact cover (a subset of `row_id`s covering every column
    /// exactly once). Returns `None` if unsatisfiable.
    pub fn solve_one(&mut self) -> Option<Vec<usize>> {
        todo!()
    }
}
