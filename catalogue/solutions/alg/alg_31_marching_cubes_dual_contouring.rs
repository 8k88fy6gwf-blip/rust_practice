//! ALG-31: Marching Cubes & Dual Contouring.
//!
//! Pure-`std` 2D Marching Squares isocontour extractor with linear edge
//! interpolation and full 16-case lookup (including saddle disambiguation).

/// A 2D point on an extracted isocontour.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point2 {
    pub x: f64,
    pub y: f64,
}

/// An oriented contour line segment connecting two interpolated edge crossings.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Segment2 {
    pub a: Point2,
    pub b: Point2,
}

/// Linearly interpolate the zero-level (`iso`) crossing along the edge from
/// `(p0, v0)` to `(p1, v1)`.
pub fn interpolate_edge(p0: Point2, v0: f64, p1: Point2, v1: f64, iso: f64) -> Point2 {
    let denom = v1 - v0;
    let t = if denom.abs() < 1e-12 {
        0.5
    } else {
        ((iso - v0) / denom).clamp(0.0, 1.0)
    };
    Point2 {
        x: p0.x + t * (p1.x - p0.x),
        y: p0.y + t * (p1.y - p0.y),
    }
}

/// Extract Marching Squares isocontour segments for level `iso` over a
/// row-major scalar field of dimensions `width × height` (samples at integer
/// grid coordinates `(x, y)`).
pub fn marching_squares(field: &[f64], width: usize, height: usize, iso: f64) -> Vec<Segment2> {
    assert_eq!(field.len(), width * height, "field dimensions mismatch");
    if width < 2 || height < 2 {
        return Vec::new();
    }

    // Edge indices per cell:
    //   0 = bottom (v0 -> v1), 1 = right (v1 -> v2),
    //   2 = top    (v3 -> v2), 3 = left  (v0 -> v3)
    // Corner bitmask: bit0=BL(v0), bit1=BR(v1), bit2=TR(v2), bit3=TL(v3)
    let mut segments = Vec::new();

    for y in 0..(height - 1) {
        for x in 0..(width - 1) {
            let v0 = field[y * width + x];
            let v1 = field[y * width + (x + 1)];
            let v2 = field[(y + 1) * width + (x + 1)];
            let v3 = field[(y + 1) * width + x];

            let mut mask = 0u8;
            if v0 >= iso {
                mask |= 1;
            }
            if v1 >= iso {
                mask |= 2;
            }
            if v2 >= iso {
                mask |= 4;
            }
            if v3 >= iso {
                mask |= 8;
            }
            if mask == 0 || mask == 15 {
                continue;
            }

            let xf = x as f64;
            let yf = y as f64;
            let p0 = Point2 { x: xf, y: yf };
            let p1 = Point2 { x: xf + 1.0, y: yf };
            let p2 = Point2 { x: xf + 1.0, y: yf + 1.0 };
            let p3 = Point2 { x: xf, y: yf + 1.0 };

            let e = [
                interpolate_edge(p0, v0, p1, v1, iso), // bottom
                interpolate_edge(p1, v1, p2, v2, iso), // right
                interpolate_edge(p3, v3, p2, v2, iso), // top
                interpolate_edge(p0, v0, p3, v3, iso), // left
            ];

            let push = |segs: &mut Vec<Segment2>, a: usize, b: usize| {
                segs.push(Segment2 { a: e[a], b: e[b] });
            };

            match mask {
                1 | 14 => push(&mut segments, 3, 0),
                2 | 13 => push(&mut segments, 0, 1),
                3 | 12 => push(&mut segments, 3, 1),
                4 | 11 => push(&mut segments, 1, 2),
                5 => {
                    let avg = 0.25 * (v0 + v1 + v2 + v3);
                    if avg >= iso {
                        push(&mut segments, 3, 2);
                        push(&mut segments, 0, 1);
                    } else {
                        push(&mut segments, 3, 0);
                        push(&mut segments, 1, 2);
                    }
                }
                6 | 9 => push(&mut segments, 0, 2),
                7 | 8 => push(&mut segments, 3, 2),
                10 => {
                    let avg = 0.25 * (v0 + v1 + v2 + v3);
                    if avg >= iso {
                        push(&mut segments, 3, 0);
                        push(&mut segments, 1, 2);
                    } else {
                        push(&mut segments, 3, 2);
                        push(&mut segments, 0, 1);
                    }
                }
                _ => unreachable!(),
            }
        }
    }

    segments
}
