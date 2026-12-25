//! ALG-30: Bresenham, Xiaolin Wu & Scanline Rasterizer.
//!
//! Pure-`std` integer Bresenham line rasterizer and midpoint circle generator.

use std::collections::BTreeSet;

/// Generate all integer lattice points along the segment from `(x0, y0)` to
/// `(x1, y1)` using Bresenham's error-accumulator algorithm (all octants).
pub fn bresenham_line(mut x0: i32, mut y0: i32, x1: i32, y1: i32) -> Vec<(i32, i32)> {
    let dx = (x1 - x0).abs();
    let dy = -(y1 - y0).abs();
    let sx = if x0 < x1 { 1 } else { -1 };
    let sy = if y0 < y1 { 1 } else { -1 };
    let mut err = dx + dy;

    let mut pts = Vec::new();
    loop {
        pts.push((x0, y0));
        if x0 == x1 && y0 == y1 {
            break;
        }
        let e2 = 2 * err;
        if e2 >= dy {
            err += dy;
            x0 += sx;
        }
        if e2 <= dx {
            err += dx;
            y0 += sy;
        }
    }
    pts
}

/// Generate the 8-way symmetric integer perimeter points of a circle centered
/// at `(cx, cy)` with radius `r >= 0` using the midpoint circle algorithm.
pub fn midpoint_circle(cx: i32, cy: i32, r: i32) -> Vec<(i32, i32)> {
    if r < 0 {
        return Vec::new();
    }
    if r == 0 {
        return vec![(cx, cy)];
    }

    let mut set = BTreeSet::new();
    let mut x = r;
    let mut y = 0;
    let mut d = 1 - r;

    while x >= y {
        let octants = [
            (cx + x, cy + y),
            (cx + y, cy + x),
            (cx - y, cy + x),
            (cx - x, cy + y),
            (cx - x, cy - y),
            (cx - y, cy - x),
            (cx + y, cy - x),
            (cx + x, cy - y),
        ];
        for p in octants {
            set.insert(p);
        }
        y += 1;
        if d < 0 {
            d += 2 * y + 1;
        } else {
            x -= 1;
            d += 2 * (y - x) + 1;
        }
    }
    set.into_iter().collect()
}
