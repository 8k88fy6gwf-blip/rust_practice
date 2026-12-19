//! LeetCode 0803. Bricks Falling When Hit (Hard)
//!
//! Process the hits in reverse with a DSU over remaining bricks plus a virtual
//! top node. Removing all hit bricks first gives the final state; adding each
//! brick back reveals how many bricks remain connected to the top, so the
//! newly attached bricks (minus the restored hit brick) fell at that hit.
//! Time O((m*n + h) * alpha(m*n)), space O(m*n).

pub struct Solution;

impl Solution {
    pub fn hit_bricks(mut grid: Vec<Vec<i32>>, hits: Vec<Vec<i32>>) -> Vec<i32> {
        if hits.is_empty() {
            return Vec::new();
        }
        let rows = grid.len();
        if rows == 0 || grid[0].is_empty() {
            return vec![0; hits.len()];
        }
        let cols = grid[0].len();

        let mut removed = vec![false; hits.len()];
        for (i, hit) in hits.iter().enumerate() {
            let r = hit[0] as usize;
            let c = hit[1] as usize;
            if grid[r][c] == 1 {
                grid[r][c] = 0;
                removed[i] = true;
            }
        }

        let top = rows * cols;
        let mut dsu = Dsu::new(top + 1);
        for r in 0..rows {
            for c in 0..cols {
                if grid[r][c] != 1 {
                    continue;
                }
                let idx = r * cols + c;
                if r == 0 {
                    dsu.union(top, idx);
                }
                if r > 0 && grid[r - 1][c] == 1 {
                    dsu.union(idx, idx - cols);
                }
                if c > 0 && grid[r][c - 1] == 1 {
                    dsu.union(idx, idx - 1);
                }
            }
        }

        let mut top_count = dsu.component_size(top) - 1;
        let mut result = vec![0i32; hits.len()];
        const DIRS: [(i32, i32); 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];

        for i in (0..hits.len()).rev() {
            if !removed[i] {
                continue;
            }
            let r = hits[i][0] as usize;
            let c = hits[i][1] as usize;
            let previous = top_count;

            grid[r][c] = 1;
            let idx = r * cols + c;
            if r == 0 {
                dsu.union(top, idx);
            }
            for &(dr, dc) in &DIRS {
                let nr = r as i32 + dr;
                let nc = c as i32 + dc;
                if nr < 0 || nc < 0 || nr >= rows as i32 || nc >= cols as i32 {
                    continue;
                }
                let nr = nr as usize;
                let nc = nc as usize;
                if grid[nr][nc] == 1 {
                    dsu.union(idx, nr * cols + nc);
                }
            }

            top_count = dsu.component_size(top) - 1;
            result[i] = top_count.saturating_sub(previous + 1) as i32;
        }

        result
    }
}

struct Dsu {
    parent: Vec<usize>,
    size: Vec<usize>,
}

impl Dsu {
    fn new(n: usize) -> Self {
        Self {
            parent: (0..n).collect(),
            size: vec![1; n],
        }
    }

    fn find(&mut self, mut x: usize) -> usize {
        while self.parent[x] != x {
            self.parent[x] = self.parent[self.parent[x]];
            x = self.parent[x];
        }
        x
    }

    fn union(&mut self, a: usize, b: usize) {
        let ra = self.find(a);
        let rb = self.find(b);
        if ra == rb {
            return;
        }
        if self.size[ra] < self.size[rb] {
            self.parent[ra] = rb;
            self.size[rb] += self.size[ra];
        } else {
            self.parent[rb] = ra;
            self.size[ra] += self.size[rb];
        }
    }

    fn component_size(&mut self, x: usize) -> usize {
        let root = self.find(x);
        self.size[root]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_1() {
        let grid = vec![vec![1, 0, 0, 0], vec![1, 1, 1, 0]];
        let hits = vec![vec![1, 0]];
        assert_eq!(Solution::hit_bricks(grid, hits), vec![2]);
    }

    #[test]
    fn example_2() {
        let grid = vec![vec![1, 0, 0, 0], vec![1, 1, 0, 0]];
        let hits = vec![vec![1, 1], vec![1, 0]];
        assert_eq!(Solution::hit_bricks(grid, hits), vec![0, 0]);
    }

    #[test]
    fn top_row_and_duplicate_hits() {
        let grid = vec![vec![1, 0], vec![1, 1]];
        assert_eq!(
            Solution::hit_bricks(grid.clone(), vec![vec![0, 0]]),
            vec![2]
        );
        assert_eq!(
            Solution::hit_bricks(grid, vec![vec![0, 0], vec![0, 0]]),
            vec![2, 0]
        );
    }

    #[test]
    fn edge_cases() {
        let grid = vec![vec![1, 0], vec![0, 1]];
        assert_eq!(
            Solution::hit_bricks(grid.clone(), vec![vec![1, 1]]),
            vec![0]
        );
        assert_eq!(
            Solution::hit_bricks(grid.clone(), vec![vec![0, 1]]),
            vec![0]
        );
        assert_eq!(Solution::hit_bricks(grid, Vec::new()), Vec::<i32>::new());
        assert_eq!(
            Solution::hit_bricks(vec![vec![1]], vec![vec![0, 0]]),
            vec![0]
        );
        let grid = vec![vec![1, 1], vec![1, 0]];
        assert_eq!(
            Solution::hit_bricks(grid, vec![vec![0, 0]]),
            vec![1]
        );
        let grid = vec![vec![1, 1], vec![1, 1]];
        assert_eq!(
            Solution::hit_bricks(grid, vec![vec![0, 0]]),
            vec![0]
        );
    }
}
