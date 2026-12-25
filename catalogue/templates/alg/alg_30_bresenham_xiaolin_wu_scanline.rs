//! ALG-30: Bresenham, Xiaolin Wu & Scanline Rasterizer.
//!
//! Pure-`std` integer Bresenham line rasterizer and midpoint circle generator.

/// Generate all integer lattice points along the segment from `(x0, y0)` to
/// `(x1, y1)` using Bresenham's error-accumulator algorithm (all octants).
pub fn bresenham_line(x0: i32, y0: i32, x1: i32, y1: i32) -> Vec<(i32, i32)> {
    let _ = (x0, y0, x1, y1);
    todo!()
}

/// Generate the 8-way symmetric integer perimeter points of a circle centered
/// at `(cx, cy)` with radius `r >= 0` using the midpoint circle algorithm.
pub fn midpoint_circle(cx: i32, cy: i32, r: i32) -> Vec<(i32, i32)> {
    let _ = (cx, cy, r);
    todo!()
}
