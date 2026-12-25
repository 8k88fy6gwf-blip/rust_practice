//! ALG-32: Bowyer-Watson Delaunay Triangulation.
//!
//! Pure-`std` exact integer geometric predicates (`orient2d`, `incircle`) using
//! `i128` arithmetic plus a floating-point circumcircle helper for Bowyer-Watson.

/// An exact 2D integer lattice point.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct IPoint {
    pub x: i64,
    pub y: i64,
}

impl IPoint {
    pub fn new(x: i64, y: i64) -> Self {
        Self { x, y }
    }
}

/// Exact orientation predicate using `i128` arithmetic.
///
/// Returns `> 0` if `(a, b, c)` is counter-clockwise, `< 0` if clockwise, and
/// `0` if collinear.
pub fn orient2d(a: IPoint, b: IPoint, c: IPoint) -> i128 {
    let ax = a.x as i128 - c.x as i128;
    let ay = a.y as i128 - c.y as i128;
    let bx = b.x as i128 - c.x as i128;
    let by = b.y as i128 - c.y as i128;
    ax * by - ay * bx
}

/// Exact `incircle` predicate using `i128` arithmetic for a CCW triangle `(a, b, c)`.
///
/// Returns `> 0` if `d` lies strictly inside the circumcircle of `(a, b, c)`,
/// `< 0` if strictly outside, and `0` if cocircular. If `(a, b, c)` is CW, the
/// sign is automatically flipped so the inside test remains positive.
pub fn incircle(a: IPoint, b: IPoint, c: IPoint, d: IPoint) -> i128 {
    let orient = orient2d(a, b, c);
    if orient == 0 {
        return 0;
    }

    let ax = a.x as i128 - d.x as i128;
    let ay = a.y as i128 - d.y as i128;
    let bx = b.x as i128 - d.x as i128;
    let by = b.y as i128 - d.y as i128;
    let cx = c.x as i128 - d.x as i128;
    let cy = c.y as i128 - d.y as i128;

    let alift = ax * ax + ay * ay;
    let blift = bx * bx + by * by;
    let clift = cx * cx + cy * cy;

    let det = alift * (bx * cy - by * cx)
        - blift * (ax * cy - ay * cx)
        + clift * (ax * by - ay * bx);

    if orient > 0 { det } else { -det }
}

/// Compute the circumcircle `((cx, cy), r_squared)` of triangle `(a, b, c)`,
/// or `None` if the three points are collinear.
pub fn circumcircle(a: IPoint, b: IPoint, c: IPoint) -> Option<((f64, f64), f64)> {
    let d = 2.0
        * (a.x as f64 * (b.y as f64 - c.y as f64)
            + b.x as f64 * (c.y as f64 - a.y as f64)
            + c.x as f64 * (a.y as f64 - b.y as f64));
    if d.abs() < 1e-12 {
        return None;
    }
    let a2 = (a.x as f64).powi(2) + (a.y as f64).powi(2);
    let b2 = (b.x as f64).powi(2) + (b.y as f64).powi(2);
    let c2 = (c.x as f64).powi(2) + (c.y as f64).powi(2);

    let cx = (a2 * (b.y as f64 - c.y as f64)
        + b2 * (c.y as f64 - a.y as f64)
        + c2 * (a.y as f64 - b.y as f64))
        / d;
    let cy = (a2 * (c.x as f64 - b.x as f64)
        + b2 * (a.x as f64 - c.x as f64)
        + c2 * (b.x as f64 - a.x as f64))
        / d;
    let r2 = (cx - a.x as f64).powi(2) + (cy - a.y as f64).powi(2);
    Some(((cx, cy), r2))
}
