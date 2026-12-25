//! LC-20: Computational Geometry Kernel (Convex Hull & Rotating Calipers).
//!
//! Pure-`std` exact integer geometry using `i128` cross products to avoid
//! floating-point degeneracy bugs.

/// 2D integer lattice point.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Point {
    pub x: i64,
    pub y: i64,
}

/// Exact 2D orientation cross product `(a - o) x (b - o)` in `i128`.
/// Positive = counter-clockwise, negative = clockwise, zero = collinear.
pub fn cross(o: Point, a: Point, b: Point) -> i128 {
    let _ = (o, a, b);
    todo!()
}

/// Exact squared Euclidean distance between `a` and `b` in `i128`.
pub fn dist2(a: Point, b: Point) -> i128 {
    let _ = (a, b);
    todo!()
}

/// Compute the counter-clockwise convex hull using Andrew's Monotone Chain.
/// Duplicate and collinear interior boundary points are removed.
pub fn convex_hull(points: &[Point]) -> Vec<Point> {
    let _ = points;
    todo!()
}

/// Compute the exact squared diameter (maximum squared distance between any two
/// points) using rotating calipers on the convex hull.
pub fn diameter_squared(points: &[Point]) -> i128 {
    let _ = points;
    todo!()
}

/// Compute twice the absolute area of a simple polygon given in vertex order
/// using the exact integer shoelace formula.
pub fn polygon_area_twice(polygon: &[Point]) -> i128 {
    let _ = polygon;
    todo!()
}
