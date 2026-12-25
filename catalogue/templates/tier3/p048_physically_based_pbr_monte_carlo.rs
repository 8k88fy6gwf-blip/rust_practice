//! Project 48: Physically Based (PBR) Monte Carlo Path Tracer
//!
//! Core PBR primitives: ray-AABB slab intersection, Schlick Fresnel,
//! Trowbridge-Reitz GGX normal distribution, and Smith GGX geometry masking.

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vec3 {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

#[derive(Debug, Clone, Copy)]
pub struct Ray {
    pub origin: Vec3,
    pub dir: Vec3,
}

#[derive(Debug, Clone, Copy)]
pub struct Aabb {
    pub min: Vec3,
    pub max: Vec3,
}

/// Slab-method ray-AABB intersection returning `(t_enter, t_exit)` when hit.
pub fn ray_aabb_intersect(ray: &Ray, aabb: &Aabb) -> Option<(f64, f64)> {
    let _ = (ray, aabb);
    todo!("compute slab intersection along x, y, z axes")
}

/// Schlick's approximation for Fresnel reflectance.
pub fn fresnel_schlick(cos_theta: f64, f0: f64) -> f64 {
    let _ = (cos_theta, f0);
    todo!("compute F0 + (1 - F0) * (1 - cos_theta)^5")
}

/// Trowbridge-Reitz GGX normal distribution function (NDF).
pub fn distribution_ggx(n_dot_h: f64, roughness: f64) -> f64 {
    let _ = (n_dot_h, roughness);
    todo!("compute GGX NDF")
}

/// Smith's correlated/separable GGX geometry shadowing-masking term.
pub fn geometry_smith_ggx(n_dot_v: f64, n_dot_l: f64, roughness: f64) -> f64 {
    let _ = (n_dot_v, n_dot_l, roughness);
    todo!("compute Smith GGX geometry term")
}
