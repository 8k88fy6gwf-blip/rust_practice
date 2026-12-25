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
    let _ = (p0, v0, p1, v1, iso);
    todo!()
}

/// Extract Marching Squares isocontour segments for level `iso` over a
/// row-major scalar field of dimensions `width × height` (samples at integer
/// grid coordinates `(x, y)`).
pub fn marching_squares(field: &[f64], width: usize, height: usize, iso: f64) -> Vec<Segment2> {
    let _ = (field, width, height, iso);
    todo!()
}
