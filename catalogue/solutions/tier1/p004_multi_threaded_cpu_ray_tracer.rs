//! Project 04 — Multi-Threaded CPU Ray Tracer (Core Geometry) — Reference Solution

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
        self.x * other.x + self.y * other.y + self.z * other.z
    }

    pub fn sub(self, other: Self) -> Self {
        Self::new(self.x - other.x, self.y - other.y, self.z - other.z)
    }

    pub fn add(self, other: Self) -> Self {
        Self::new(self.x + other.x, self.y + other.y, self.z + other.z)
    }

    pub fn scale(self, s: f64) -> Self {
        Self::new(self.x * s, self.y * s, self.z * s)
    }

    pub fn length(self) -> f64 {
        self.dot(self).sqrt()
    }

    pub fn normalize(self) -> Self {
        let len = self.length();
        if len == 0.0 {
            Self::new(0.0, 0.0, 0.0)
        } else {
            self.scale(1.0 / len)
        }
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
        self.origin.add(self.dir.scale(t))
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
    match *shape {
        Shape::Sphere { center, radius, color } => {
            let oc = ray.origin.sub(center);
            let a = ray.dir.dot(ray.dir);
            let half_b = oc.dot(ray.dir);
            let c = oc.dot(oc) - radius * radius;
            let discriminant = half_b * half_b - a * c;
            if discriminant < 0.0 {
                return None;
            }
            let sqrt_d = discriminant.sqrt();
            let mut root = (-half_b - sqrt_d) / a;
            if root < t_min || root > t_max {
                root = (-half_b + sqrt_d) / a;
                if root < t_min || root > t_max {
                    return None;
                }
            }
            let point = ray.at(root);
            let normal = point.sub(center).scale(1.0 / radius);
            Some(HitRecord {
                t: root,
                point,
                normal,
                color,
            })
        }
    }
}

/// Finds the closest hit in `scene` for `ray` within `[t_min, t_max]`.
pub fn closest_hit(ray: Ray, scene: &[Shape], t_min: f64, t_max: f64) -> Option<HitRecord> {
    let mut best: Option<HitRecord> = None;
    let mut limit = t_max;
    for shape in scene {
        if let Some(hit) = intersect_shape(ray, shape, t_min, limit) {
            limit = hit.t;
            best = Some(hit);
        }
    }
    best
}

/// Shades a hit using Lambertian diffuse illumination from a directional light.
/// Returns a sky gradient if the ray misses all shapes.
pub fn trace_ray(ray: Ray, scene: &[Shape], light_dir: Vec3) -> Vec3 {
    if let Some(hit) = closest_hit(ray, scene, 1e-4, f64::INFINITY) {
        let l = light_dir.normalize();
        let diff = hit.normal.dot(l).max(0.0);
        let intensity = 0.1 + 0.9 * diff;
        hit.color.scale(intensity)
    } else {
        let t = 0.5 * (ray.dir.normalize().y + 1.0);
        Vec3::new(1.0, 1.0, 1.0)
            .scale(1.0 - t)
            .add(Vec3::new(0.5, 0.7, 1.0).scale(t))
    }
}
