//! Project 0.12: Conway's Game of Life (Terminal Grid) — Reference Solution.

use std::mem;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Grid {
    width: usize,
    height: usize,
    cells: Vec<bool>,
    scratch: Vec<bool>,
}

impl Grid {
    pub fn new(width: usize, height: usize) -> Self {
        let len = width * height;
        Self {
            width,
            height,
            cells: vec![false; len],
            scratch: vec![false; len],
        }
    }

    pub fn width(&self) -> usize {
        self.width
    }

    pub fn height(&self) -> usize {
        self.height
    }

    fn idx(&self, x: usize, y: usize) -> usize {
        let wx = x % self.width;
        let wy = y % self.height;
        wy * self.width + wx
    }

    pub fn get(&self, x: usize, y: usize) -> bool {
        if self.width == 0 || self.height == 0 {
            return false;
        }
        self.cells[self.idx(x, y)]
    }

    pub fn set(&mut self, x: usize, y: usize, alive: bool) {
        if self.width == 0 || self.height == 0 {
            return;
        }
        let i = self.idx(x, y);
        self.cells[i] = alive;
    }

    pub fn live_neighbors(&self, x: usize, y: usize) -> usize {
        if self.width == 0 || self.height == 0 {
            return 0;
        }
        let mut count = 0;
        for dy in [self.height - 1, 0, 1] {
            for dx in [self.width - 1, 0, 1] {
                if dx == 0 && dy == 0 {
                    continue;
                }
                if self.get(x + dx, y + dy) {
                    count += 1;
                }
            }
        }
        count
    }

    pub fn step(&mut self) {
        for y in 0..self.height {
            for x in 0..self.width {
                let n = self.live_neighbors(x, y);
                let alive = self.get(x, y);
                let next = matches!((alive, n), (true, 2 | 3) | (false, 3));
                let i = y * self.width + x;
                self.scratch[i] = next;
            }
        }
        mem::swap(&mut self.cells, &mut self.scratch);
    }

    pub fn population(&self) -> usize {
        self.cells.iter().filter(|&&c| c).count()
    }

    pub fn place_glider(&mut self, ox: usize, oy: usize) {
        for (dx, dy) in [(1, 0), (2, 1), (0, 2), (1, 2), (2, 2)] {
            self.set(ox + dx, oy + dy, true);
        }
    }

    pub fn render(&self) -> String {
        let mut out = String::with_capacity((self.width + 1) * self.height);
        for y in 0..self.height {
            if y > 0 {
                out.push('\n');
            }
            for x in 0..self.width {
                out.push(if self.get(x, y) { '#' } else { '.' });
            }
        }
        out
    }
}
