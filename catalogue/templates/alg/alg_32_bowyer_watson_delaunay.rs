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
    let _ = (a, b, c);
    todo!()
}

/// Exact `incircle` predicate using `i128` arithmetic for a CCW triangle `(a, b, c)`.
///
/// Returns `> 0` if `d` lies strictly inside the circumcircle of `(a, b, c)`,
/// `< 0` if strictly outside, and `0` if cocircular. If `(a, b, c)` is CW, the
/// sign is automatically flipped so the inside test remains positive.
pub fn incircle(a: IPoint, b: IPoint, c: IPoint, d: IPoint) -> i128 {
    let _ = (a, b, c, d);
    todo!()
}

/// Compute the circumcircle `((cx, cy), r_squared)` of triangle `(a, b, c)`,
/// or `None` if the three points are collinear.
pub fn circumcircle(a: IPoint, b: IPoint, c: IPoint) -> Option<((f64, f64), f64)> {
    let _ = (a, b, c);
    todo!()
}
