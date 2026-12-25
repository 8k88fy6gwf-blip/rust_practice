//! Project 59: Geospatial R-Tree Index & Vector Tile Server
//!
//! 2D axis-aligned bounding-box R-Tree spatial index with node splitting
//! and range intersection queries.

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BBox {
    pub min_x: f64,
    pub min_y: f64,
    pub max_x: f64,
    pub max_y: f64,
}

impl BBox {
    pub fn intersects(&self, other: &BBox) -> bool {
        let _ = other;
        todo!("check 2D bounding-box overlap")
    }

    pub fn union(&self, other: &BBox) -> BBox {
        let _ = other;
        todo!("compute minimal enclosing bounding box")
    }

    pub fn area(&self) -> f64 {
        todo!("compute bounding-box area")
    }

    pub fn enlargement(&self, other: &BBox) -> f64 {
        let _ = other;
        todo!("compute area increase when unioning with other")
    }
}

/// 2D R-Tree storing values associated with bounding boxes.
#[derive(Debug)]
pub struct RTree<T> {
    root: Node<T>,
    len: usize,
}

#[derive(Debug)]
enum Node<T> {
    Leaf(Vec<(BBox, T)>),
    Internal(Vec<(BBox, Box<Node<T>>)>),
}

impl<T> Default for RTree<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> RTree<T> {
    pub fn new() -> Self {
        todo!("initialize empty RTree")
    }

    pub fn len(&self) -> usize {
        todo!("return number of indexed entries")
    }

    pub fn is_empty(&self) -> bool {
        todo!("check whether tree is empty")
    }

    pub fn insert(&mut self, bbox: BBox, value: T) {
        let _ = (bbox, value);
        todo!("insert entry and split overflowing nodes")
    }

    pub fn query(&self, region: &BBox) -> Vec<&T> {
        let _ = region;
        todo!("collect references to all values intersecting region")
    }
}
