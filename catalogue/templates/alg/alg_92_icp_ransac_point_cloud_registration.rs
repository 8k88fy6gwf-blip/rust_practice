//! Starter for ICP point-cloud registration and RANSAC line fitting.

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point2 { pub x: f64, pub y: f64 }
impl Point2 { pub fn new(x: f64, y: f64) -> Self { todo!() } }

#[derive(Debug, Clone, Copy)]
pub struct Rigid2D { pub cos: f64, pub sin: f64, pub tx: f64, pub ty: f64 }
impl Rigid2D {
    pub fn identity() -> Self { todo!() }
    pub fn apply(&self, p: Point2) -> Point2 { todo!() }
    pub fn compose(&self, outer: &Rigid2D) -> Rigid2D { todo!() }
}

pub fn estimate_rigid_2d(src: &[Point2], dst: &[Point2]) -> Option<Rigid2D> { todo!() }
pub fn icp_2d(src: &[Point2], dst: &[Point2], max_iters: usize, tol: f64) -> Option<(Rigid2D, f64)> { todo!() }
pub fn ransac_line(points: &[Point2], iterations: usize, threshold: f64, seed: u64) -> Option<(f64, f64)> { todo!() }
