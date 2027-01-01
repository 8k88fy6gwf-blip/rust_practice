//! Starter for convex hull, rotating calipers, and polygon clipping.

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point { pub x: f64, pub y: f64 }
impl Point { pub fn new(x: f64, y: f64) -> Self { todo!() } }

pub fn convex_hull(points: &[Point]) -> Vec<Point> { todo!() }
pub fn polygon_diameter(hull: &[Point]) -> f64 { todo!() }
pub fn polygon_width(hull: &[Point]) -> f64 { todo!() }
pub fn polygon_area(poly: &[Point]) -> f64 { todo!() }
pub fn point_in_polygon(poly: &[Point], p: Point) -> bool { todo!() }
pub fn clip_polygon_sutherland_hodgman(subject: &[Point], clip: &[Point]) -> Vec<Point> { todo!() }
