//! Project 86: Hardware Ray-Tracing & Global Illumination Engine
//!
//! Pure-`std` axis-aligned bounding box (AABB) slab ray intersection and
//! minimal Bounding Volume Hierarchy (BVH) traversal.

/// Ray with origin `orig` and direction `dir`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ray {
    pub orig: [f64; 3],
    pub dir: [f64; 3],
}

/// Axis-aligned bounding box defined by minimum and maximum corners.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Aabb {
    pub min: [f64; 3],
    pub max: [f64; 3],
}

impl Aabb {
    pub fn union(self, other: Self) -> Self {
        let _ = other;
        todo!("component-wise min and max")
    }

    /// Slab method ray-AABB intersection within `[t_min, t_max]`.
    /// Returns `Some((t_enter, t_exit))` on hit, or `None` on miss.
    pub fn intersect(&self, ray: &Ray, t_min: f64, t_max: f64) -> Option<(f64, f64)> {
        let _ = (ray, t_min, t_max);
        todo!("compute slab overlap across x, y, z axes")
    }
}

/// Binary BVH node storing primitive IDs at leaves.
#[derive(Debug, Clone)]
pub enum BvhNode {
    Leaf {
        bounds: Aabb,
        prim_id: usize,
    },
    Internal {
        bounds: Aabb,
        left: Box<BvhNode>,
        right: Box<BvhNode>,
    },
}

impl BvhNode {
    /// Builds a BVH by splitting primitives along the widest axis of their bounds.
    /// Returns `None` if `primitives` is empty.
    pub fn build(primitives: Vec<(usize, Aabb)>) -> Option<Self> {
        let _ = primitives;
        todo!("recursively partition primitives into binary BVH")
    }

    /// Returns the bounding box of this node.
    pub fn bounds(&self) -> Aabb {
        todo!("return leaf or internal bounds")
    }

    /// Collects all primitive IDs whose AABBs are hit by `ray` within `[t_min, t_max]`.
    pub fn query_hits(&self, ray: &Ray, t_min: f64, t_max: f64, out: &mut Vec<(usize, f64)>) {
        let _ = (ray, t_min, t_max, out);
        todo!("traverse children whose bounds intersect ray")
    }
}
