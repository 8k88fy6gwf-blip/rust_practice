//! Starter for KD-tree and ball-tree nearest neighbors.

#[derive(Debug, Clone, Copy)]
pub struct Point { pub id: usize, pub x: f64, pub y: f64 }
#[derive(Debug, Clone)]
pub struct KdTree { pub len: usize }
impl KdTree {
    pub fn build(points: &[(f64, f64)]) -> Self { todo!() }
    pub fn nearest(&self, qx: f64, qy: f64) -> Option<(usize, f64)> { todo!() }
    pub fn range(&self, min_x: f64, min_y: f64, max_x: f64, max_y: f64) -> Vec<usize> { todo!() }
}
#[derive(Debug, Clone)]
pub struct BallTree { pub len: usize }
impl BallTree {
    pub fn build(points: &[(f64, f64)]) -> Self { todo!() }
    pub fn nearest(&self, qx: f64, qy: f64) -> Option<(usize, f64)> { todo!() }
}
