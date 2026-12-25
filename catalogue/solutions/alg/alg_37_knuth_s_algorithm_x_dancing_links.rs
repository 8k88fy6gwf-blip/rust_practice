//! ALG-37: Knuth's Algorithm X & Dancing Links (DLX).
//!
//! Pure-`std` flat index-based toroidal doubly-linked exact-cover solver with
//! the Minimum Remaining Values (MRV) column heuristic.

/// Exact cover solver using Knuth's Algorithm X with Dancing Links (DLX).
#[derive(Debug, Clone)]
pub struct Dlx {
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
        // Node 0 is the root header; nodes 1..=num_cols are column headers.
        let total = num_cols + 1;
        let mut left = vec![0; total];
        let mut right = vec![0; total];
        let mut up = vec![0; total];
        let mut down = vec![0; total];
        let mut col = vec![0; total];
        let row_id = vec![0; total];
        let size = vec![0; total];

        for i in 0..total {
            left[i] = if i == 0 { num_cols } else { i - 1 };
            right[i] = if i == num_cols { 0 } else { i + 1 };
            up[i] = i;
            down[i] = i;
            col[i] = i;
        }

        Self {
            left,
            right,
            up,
            down,
            col,
            row_id,
            size,
        }
    }

    /// Add a row identified by `row_id` containing `1`s at the given column indices.
    pub fn add_row(&mut self, row_id: usize, cols: &[usize]) {
        if cols.is_empty() {
            return;
        }
        let mut first: Option<usize> = None;
        for &c_zero in cols {
            let c = c_zero + 1;
            let idx = self.left.len();
            let u = self.up[c];

            self.left.push(idx);
            self.right.push(idx);
            self.up.push(u);
            self.down.push(c);
            self.col.push(c);
            self.row_id.push(row_id);
            self.size.push(0);

            self.down[u] = idx;
            self.up[c] = idx;
            self.size[c] += 1;

            if let Some(f) = first {
                let last = self.left[f];
                self.left[idx] = last;
                self.right[idx] = f;
                self.right[last] = idx;
                self.left[f] = idx;
            } else {
                first = Some(idx);
            }
        }
    }

    fn cover(&mut self, c: usize) {
        let l = self.left[c];
        let r = self.right[c];
        self.right[l] = r;
        self.left[r] = l;

        let mut i = self.down[c];
        while i != c {
            let mut j = self.right[i];
            while j != i {
                let u = self.up[j];
                let d = self.down[j];
                self.down[u] = d;
                self.up[d] = u;
                self.size[self.col[j]] -= 1;
                j = self.right[j];
            }
            i = self.down[i];
        }
    }

    fn uncover(&mut self, c: usize) {
        let mut i = self.up[c];
        while i != c {
            let mut j = self.left[i];
            while j != i {
                self.size[self.col[j]] += 1;
                let u = self.up[j];
                let d = self.down[j];
                self.down[u] = j;
                self.up[d] = j;
                j = self.left[j];
            }
            i = self.up[i];
        }

        let l = self.left[c];
        let r = self.right[c];
        self.right[l] = c;
        self.left[r] = c;
    }

    fn search(&mut self, solution: &mut Vec<usize>) -> bool {
        if self.right[0] == 0 {
            return true;
        }
        // Choose column with minimum remaining values (MRV).
        let mut best_c = self.right[0];
        let mut c = self.right[best_c];
        while c != 0 {
            if self.size[c] < self.size[best_c] {
                best_c = c;
            }
            c = self.right[c];
        }
        if self.size[best_c] == 0 {
            return false;
        }

        self.cover(best_c);
        let mut r = self.down[best_c];
        while r != best_c {
            solution.push(self.row_id[r]);
            let mut j = self.right[r];
            while j != r {
                self.cover(self.col[j]);
                j = self.right[j];
            }
            if self.search(solution) {
                return true;
            }
            solution.pop();
            let mut j = self.left[r];
            while j != r {
                self.uncover(self.col[j]);
                j = self.left[j];
            }
            r = self.down[r];
        }
        self.uncover(best_c);
        false
    }

    /// Search for one exact cover (a subset of `row_id`s covering every column
    /// exactly once). Returns `None` if unsatisfiable.
    pub fn solve_one(&mut self) -> Option<Vec<usize>> {
        let mut sol = Vec::new();
        if self.search(&mut sol) {
            Some(sol)
        } else {
            None
        }
    }
}
