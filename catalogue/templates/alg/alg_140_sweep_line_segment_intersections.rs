//! Starter for sweep-line orthogonal segment intersections.

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Segment { pub x1: f64, pub y1: f64, pub x2: f64, pub y2: f64 }
impl Segment {
    pub fn new(x1: f64, y1: f64, x2: f64, y2: f64) -> Self { todo!() }
}
pub fn segments_intersect(a: &Segment, b: &Segment) -> bool { todo!() }
pub fn orthogonal_intersections(segments: &[Segment]) -> Vec<(usize, usize)> { todo!() }
pub fn brute_intersections(segments: &[Segment]) -> Vec<(usize, usize)> { todo!() }
