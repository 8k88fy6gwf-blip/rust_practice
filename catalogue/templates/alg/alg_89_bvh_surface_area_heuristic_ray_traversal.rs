//! Starter for SAH BVH construction and ray traversal.

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vec3 { pub x: f64, pub y: f64, pub z: f64 }
impl Vec3 {
    pub fn new(x: f64, y: f64, z: f64) -> Self { todo!() }
    pub fn add(self, o: Vec3) -> Vec3 { todo!() }
    pub fn sub(self, o: Vec3) -> Vec3 { todo!() }
    pub fn scale(self, s: f64) -> Vec3 { todo!() }
    pub fn dot(self, o: Vec3) -> f64 { todo!() }
    pub fn cross(self, o: Vec3) -> Vec3 { todo!() }
    pub fn component(self, axis: usize) -> f64 { todo!() }
}

#[derive(Debug, Clone, Copy)]
pub struct Ray { pub origin: Vec3, pub dir: Vec3 }

#[derive(Debug, Clone, Copy)]
pub struct Aabb { pub min: Vec3, pub max: Vec3 }
impl Aabb {
    pub fn empty() -> Self { todo!() }
    pub fn union(&self, o: &Aabb) -> Aabb { todo!() }
    pub fn surface_area(&self) -> f64 { todo!() }
    pub fn intersect_ray(&self, ray: &Ray, t_max: f64) -> Option<f64> { todo!() }
}

#[derive(Debug, Clone)]
pub struct Triangle { pub a: Vec3, pub b: Vec3, pub c: Vec3 }
impl Triangle {
    pub fn new(a: Vec3, b: Vec3, c: Vec3) -> Self { todo!() }
    pub fn bbox(&self) -> Aabb { todo!() }
    pub fn centroid(&self) -> Vec3 { todo!() }
    pub fn intersect_ray(&self, ray: &Ray) -> Option<f64> { todo!() }
}

#[derive(Debug, Clone, Copy)]
pub enum SplitStrategy { Sah, Median }

#[derive(Debug, Clone)]
pub struct BvhNode { pub bbox: Aabb, pub left: Option<usize>, pub right: Option<usize>, pub prims: Vec<usize> }

#[derive(Debug, Clone)]
pub struct Bvh { pub nodes: Vec<BvhNode>, pub prims: Vec<Triangle> }
impl Bvh {
    pub fn build(prims: &[Triangle]) -> Self { todo!() }
    pub fn build_with_strategy(prims: &[Triangle], strategy: SplitStrategy) -> Self { todo!() }
    pub fn trace(&self, ray: &Ray) -> Option<(usize, f64)> { todo!() }
    pub fn trace_brute(&self, ray: &Ray) -> Option<(usize, f64)> { todo!() }
    pub fn sah_cost(&self) -> f64 { todo!() }
}
