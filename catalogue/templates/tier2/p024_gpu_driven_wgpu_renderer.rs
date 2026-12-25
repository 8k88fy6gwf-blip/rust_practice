//! Project 24: GPU-Driven wgpu Renderer
//!
//! Implement frustum/AABB intersection culling and indirect draw command
//! generation matching the `#[repr(C)]` layout of `DrawIndexedIndirectArgs`.

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vec3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Vec3 {
    pub fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }

    pub fn dot(self, other: Self) -> f32 {
        todo!()
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Aabb {
    pub min: Vec3,
    pub max: Vec3,
}

impl Aabb {
    pub fn from_center_half(center: Vec3, half: Vec3) -> Self {
        todo!()
    }

    /// Returns the positive vertex (furthest along `normal`).
    pub fn p_vertex(&self, normal: Vec3) -> Vec3 {
        todo!()
    }
}

/// Plane defined by `normal.dot(p) + d >= 0` for the inside half-space.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Plane {
    pub normal: Vec3,
    pub d: f32,
}

impl Plane {
    pub fn signed_distance(&self, p: Vec3) -> f32 {
        todo!()
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Frustum {
    pub planes: [Plane; 6],
}

impl Frustum {
    /// Returns `true` if `aabb` is fully inside or intersects the frustum.
    pub fn intersects_aabb(&self, aabb: &Aabb) -> bool {
        todo!()
    }
}

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DrawIndexedIndirectArgs {
    pub index_count: u32,
    pub instance_count: u32,
    pub first_index: u32,
    pub base_vertex: i32,
    pub first_instance: u32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MeshInstance {
    pub bounds: Aabb,
    pub index_count: u32,
    pub first_index: u32,
    pub base_vertex: i32,
}

/// Cull instances against `frustum` and emit one indirect draw per visible instance,
/// using the original instance index as `first_instance`.
pub fn cull_and_build_draws(
    frustum: &Frustum,
    instances: &[MeshInstance],
) -> Vec<DrawIndexedIndirectArgs> {
    todo!()
}
