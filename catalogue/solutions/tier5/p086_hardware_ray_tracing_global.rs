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
        Self {
            min: [
                self.min[0].min(other.min[0]),
                self.min[1].min(other.min[1]),
                self.min[2].min(other.min[2]),
            ],
            max: [
                self.max[0].max(other.max[0]),
                self.max[1].max(other.max[1]),
                self.max[2].max(other.max[2]),
            ],
        }
    }

    /// Slab method ray-AABB intersection within `[t_min, t_max]`.
    /// Returns `Some((t_enter, t_exit))` on hit, or `None` on miss.
    pub fn intersect(&self, ray: &Ray, mut t_min: f64, mut t_max: f64) -> Option<(f64, f64)> {
        for axis in 0..3 {
            let dir = ray.dir[axis];
            if dir.abs() < 1e-12 {
                if ray.orig[axis] < self.min[axis] || ray.orig[axis] > self.max[axis] {
                    return None;
                }
                continue;
            }
            let inv = 1.0 / dir;
            let mut t0 = (self.min[axis] - ray.orig[axis]) * inv;
            let mut t1 = (self.max[axis] - ray.orig[axis]) * inv;
            if t0 > t1 {
                std::mem::swap(&mut t0, &mut t1);
            }
            t_min = t_min.max(t0);
            t_max = t_max.min(t1);
            if t_max < t_min {
                return None;
            }
        }
        Some((t_min, t_max))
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
    pub fn build(mut primitives: Vec<(usize, Aabb)>) -> Option<Self> {
        if primitives.is_empty() {
            return None;
        }
        if primitives.len() == 1 {
            let (prim_id, bounds) = primitives.pop()?;
            return Some(Self::Leaf { bounds, prim_id });
        }
        let total = primitives
            .iter()
            .skip(1)
            .fold(primitives[0].1, |acc, (_, b)| acc.union(*b));
        let ext = [
            total.max[0] - total.min[0],
            total.max[1] - total.min[1],
            total.max[2] - total.min[2],
        ];
        let axis = if ext[0] >= ext[1] && ext[0] >= ext[2] {
            0
        } else if ext[1] >= ext[2] {
            1
        } else {
            2
        };
        primitives.sort_by(|(_, a), (_, b)| {
            let ca = a.min[axis] + a.max[axis];
            let cb = b.min[axis] + b.max[axis];
            ca.total_cmp(&cb)
        });
        let mid = primitives.len() / 2;
        let right_prims = primitives.split_off(mid);
        let left = Box::new(Self::build(primitives)?);
        let right = Box::new(Self::build(right_prims)?);
        let bounds = left.bounds().union(right.bounds());
        Some(Self::Internal {
            bounds,
            left,
            right,
        })
    }

    /// Returns the bounding box of this node.
    pub fn bounds(&self) -> Aabb {
        match self {
            Self::Leaf { bounds, .. } | Self::Internal { bounds, .. } => *bounds,
        }
    }

    /// Collects all primitive IDs whose AABBs are hit by `ray` within `[t_min, t_max]`.
    pub fn query_hits(&self, ray: &Ray, t_min: f64, t_max: f64, out: &mut Vec<(usize, f64)>) {
        let Some((enter, _)) = self.bounds().intersect(ray, t_min, t_max) else {
            return;
        };
        match self {
            Self::Leaf { prim_id, .. } => out.push((*prim_id, enter)),
            Self::Internal { left, right, .. } => {
                left.query_hits(ray, t_min, t_max, out);
                right.query_hits(ray, t_min, t_max, out);
            }
        }
    }
}
