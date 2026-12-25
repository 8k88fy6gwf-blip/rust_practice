//! Project 04 — Multi-Threaded CPU Ray Tracer (Core Geometry)
//!
//! Pure-`std` 3D vector math, ray-sphere intersection, closed-enum scene
//! dispatch, and Lambertian diffuse shading.

/// 3D vector type.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vec3 {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

impl Vec3 {
    pub const fn new(x: f64, y: f64, z: f64) -> Self {
        Self { x, y, z }
    }

    pub fn dot(self, other: Self) -> f64 {
        todo!("dot product")
    }

    pub fn sub(self, other: Self) -> Self {
        todo!("vector subtraction")
    }

    pub fn add(self, other: Self) -> Self {
        todo!("vector addition")
    }

    pub fn scale(self, s: f64) -> Self {
        todo!("scalar multiplication")
    }

    pub fn length(self) -> f64 {
        todo!("Euclidean length")
    }

    pub fn normalize(self) -> Self {
        todo!("unit-length vector")
    }
}

/// Parametric ray `origin + t * dir`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ray {
    pub origin: Vec3,
    pub dir: Vec3,
}

impl Ray {
    pub fn at(self, t: f64) -> Vec3 {
        todo!("origin + t * dir")
    }
}

/// Intersection record for the nearest positive hit along a ray.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HitRecord {
    pub t: f64,
    pub point: Vec3,
    pub normal: Vec3,
    pub color: Vec3,
}

/// Closed enum of renderable primitives (avoids dynamic dispatch overhead).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Shape {
    Sphere { center: Vec3, radius: f64, color: Vec3 },
}

/// Intersects `ray` with a single `Shape` within `[t_min, t_max]`.
pub fn intersect_shape(ray: Ray, shape: &Shape, t_min: f64, t_max: f64) -> Option<HitRecord> {
    todo!("solve quadratic ray-sphere intersection and return outward unit normal")
}

/// Finds the closest hit in `scene` for `ray` within `[t_min, t_max]`.
pub fn closest_hit(ray: Ray, scene: &[Shape], t_min: f64, t_max: f64) -> Option<HitRecord> {
    todo!("iterate scene shapes keeping smallest t")
}

/// Shades a hit using Lambertian diffuse illumination from a directional light.
/// Returns a sky gradient if the ray misses all shapes.
pub fn trace_ray(ray: Ray, scene: &[Shape], light_dir: Vec3) -> Vec3 {
    todo!("closest_hit + max(0, dot(normal, light_dir)) diffuse + ambient term")
}
