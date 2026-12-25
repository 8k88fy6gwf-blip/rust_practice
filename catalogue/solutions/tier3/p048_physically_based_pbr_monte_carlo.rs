//! Project 48: Physically Based (PBR) Monte Carlo Path Tracer

use std::f64::consts::PI;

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
    let axes = [
        (ray.origin.x, ray.dir.x, aabb.min.x, aabb.max.x),
        (ray.origin.y, ray.dir.y, aabb.min.y, aabb.max.y),
        (ray.origin.z, ray.dir.z, aabb.min.z, aabb.max.z),
    ];
    let mut t_min = 0.0_f64;
    let mut t_max = f64::INFINITY;
    for (orig, dir, bmin, bmax) in axes {
        if dir.abs() < 1e-12 {
            if orig < bmin || orig > bmax {
                return None;
            }
            continue;
        }
        let inv = 1.0 / dir;
        let mut t0 = (bmin - orig) * inv;
        let mut t1 = (bmax - orig) * inv;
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

/// Schlick's approximation for Fresnel reflectance.
pub fn fresnel_schlick(cos_theta: f64, f0: f64) -> f64 {
    let c = (1.0 - cos_theta.clamp(0.0, 1.0)).powi(5);
    f0 + (1.0 - f0) * c
}

/// Trowbridge-Reitz GGX normal distribution function (NDF).
pub fn distribution_ggx(n_dot_h: f64, roughness: f64) -> f64 {
    let a = roughness * roughness;
    let a2 = a * a;
    let ndh = n_dot_h.max(0.0);
    let denom = ndh * ndh * (a2 - 1.0) + 1.0;
    a2 / (PI * denom * denom).max(1e-12)
}

fn geometry_schlick_ggx(n_dot_x: f64, roughness: f64) -> f64 {
    let r = roughness + 1.0;
    let k = (r * r) / 8.0;
    let ndx = n_dot_x.max(0.0);
    ndx / (ndx * (1.0 - k) + k).max(1e-12)
}

/// Smith's separable GGX geometry shadowing-masking term.
pub fn geometry_smith_ggx(n_dot_v: f64, n_dot_l: f64, roughness: f64) -> f64 {
    geometry_schlick_ggx(n_dot_v, roughness) * geometry_schlick_ggx(n_dot_l, roughness)
}
