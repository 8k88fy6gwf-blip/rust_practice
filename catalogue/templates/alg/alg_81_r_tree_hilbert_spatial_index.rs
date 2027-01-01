//! Starter for Hilbert curve indexing and an R-tree spatial index.

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect { pub min_x: f64, pub min_y: f64, pub max_x: f64, pub max_y: f64 }
impl Rect {
    pub fn new(min_x: f64, min_y: f64, max_x: f64, max_y: f64) -> Self { todo!() }
    pub fn point(x: f64, y: f64) -> Self { todo!() }
    pub fn area(&self) -> f64 { todo!() }
    pub fn union(&self, o: Rect) -> Rect { todo!() }
    pub fn intersects(&self, o: &Rect) -> bool { todo!() }
    pub fn distance_sq_to_point(&self, x: f64, y: f64) -> f64 { todo!() }
}

pub fn xy2d(n: u32, x: u32, y: u32) -> u64 { todo!() }
pub fn d2xy(n: u32, d: u64) -> (u32, u32) { todo!() }

pub struct RTree { nodes: Vec<()>, root: Option<usize>, max_entries: usize, len: usize }
impl RTree {
    pub fn new(max_entries: usize) -> Self { todo!() }
    pub fn len(&self) -> usize { todo!() }
    pub fn is_empty(&self) -> bool { todo!() }
    pub fn insert(&mut self, rect: Rect, id: usize) { todo!() }
    pub fn query(&self, rect: &Rect) -> Vec<usize> { todo!() }
    pub fn nearest(&self, x: f64, y: f64) -> Option<(usize, f64)> { todo!() }
}
