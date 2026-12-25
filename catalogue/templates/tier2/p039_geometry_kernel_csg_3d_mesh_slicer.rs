//! Project 39: Geometry Kernel, CSG & 3D Mesh Slicer
//!
//! Implement 3D Signed Distance Field (SDF) primitives, CSG booleans, central-
//! difference surface normals, and Marching Squares 2D slice contour flags & segments.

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
}

#[derive(Debug, Clone, PartialEq)]
pub enum Sdf {
    Sphere { center: Vec3, radius: f32 },
    Box { center: Vec3, half: Vec3 },
    Union(Box<Sdf>, Box<Sdf>),
    Intersect(Box<Sdf>, Box<Sdf>),
    Subtract(Box<Sdf>, Box<Sdf>),
}

/// Evaluate the signed distance at point `p` (negative inside, zero on surface, positive outside).
pub fn eval_sdf(sdf: &Sdf, p: Vec3) -> f32 {
    todo!()
}

/// Estimate the unit outward surface normal at `p` using central finite differences.
pub fn sdf_normal(sdf: &Sdf, p: Vec3) -> Vec3 {
    todo!()
}

/// Compute the 4-bit Marching Squares case index for corners `(bl, br, tr, tl)`
/// using bits 0=BL, 1=BR, 2=TR, 3=TL set when the corner value is `< iso`.
pub fn marching_squares_case(bl: f32, br: f32, tr: f32, tl: f32, iso: f32) -> u8 {
    todo!()
}

/// Return interpolated iso-contour segments inside the unit cell `[0,1]x[0,1]`.
pub fn marching_squares_segments(
    bl: f32,
    br: f32,
    tr: f32,
    tl: f32,
    iso: f32,
) -> Vec<((f32, f32), (f32, f32))> {
    todo!()
}
