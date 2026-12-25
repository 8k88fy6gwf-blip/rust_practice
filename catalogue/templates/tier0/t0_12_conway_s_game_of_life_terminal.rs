//! Project 0.12: Conway's Game of Life (Terminal Grid).
//!
//! Double-buffered toroidal Game of Life grid backed by flat `Vec<bool>`
//! buffers swapped with `std::mem::swap`.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Grid {
    width: usize,
    height: usize,
    cells: Vec<bool>,
    scratch: Vec<bool>,
}

impl Grid {
    pub fn new(width: usize, height: usize) -> Self {
        let _ = (width, height);
        todo!()
    }

    pub fn width(&self) -> usize {
        todo!()
    }

    pub fn height(&self) -> usize {
        todo!()
    }

    pub fn get(&self, x: usize, y: usize) -> bool {
        let _ = (x, y);
        todo!()
    }

    pub fn set(&mut self, x: usize, y: usize, alive: bool) {
        let _ = (x, y, alive);
        todo!()
    }

    /// Count live neighbors around `(x, y)` using toroidal wrapping.
    pub fn live_neighbors(&self, x: usize, y: usize) -> usize {
        let _ = (x, y);
        todo!()
    }

    /// Advance the simulation by one generation.
    pub fn step(&mut self) {
        todo!()
    }

    /// Return the total number of live cells.
    pub fn population(&self) -> usize {
        todo!()
    }

    /// Seed a classic 5-cell glider with its bounding box top-left at `(ox, oy)`.
    pub fn place_glider(&mut self, ox: usize, oy: usize) {
        let _ = (ox, oy);
        todo!()
    }

    /// Render the grid using `#` for live cells and `.` for dead cells.
    pub fn render(&self) -> String {
        todo!()
    }
}
