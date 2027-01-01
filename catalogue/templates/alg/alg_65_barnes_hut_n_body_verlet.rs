//! ALG-65: Barnes-Hut N-Body & Velocity Verlet.
//!
//! Implement 3D velocity-Verlet gravity with an octree and Barnes-Hut
//! opening-angle multipole approximation.

/// 3D vector.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Vec3 {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

impl Vec3 {
    pub fn new(x: f64, y: f64, z: f64) -> Self {
        Self { x, y, z }
    }
    pub fn zero() -> Self {
        Self::new(0.0, 0.0, 0.0)
    }
    pub fn add(self, o: Vec3) -> Vec3 {
        Vec3::new(self.x + o.x, self.y + o.y, self.z + o.z)
    }
    pub fn sub(self, o: Vec3) -> Vec3 {
        Vec3::new(self.x - o.x, self.y - o.y, self.z - o.z)
    }
    pub fn scale(self, s: f64) -> Vec3 {
        Vec3::new(self.x * s, self.y * s, self.z * s)
    }
    pub fn dot(self, o: Vec3) -> f64 {
        self.x * o.x + self.y * o.y + self.z * o.z
    }
    pub fn norm_sq(self) -> f64 {
        self.dot(self)
    }
    pub fn norm(self) -> f64 {
        self.norm_sq().sqrt()
    }
}

/// A point mass with position, velocity and mass.
#[derive(Clone, Copy, Debug)]
pub struct Body {
    pub pos: Vec3,
    pub vel: Vec3,
    pub mass: f64,
}

/// Newton's constant in simulation units.
pub const G: f64 = 1.0;

/// Opaque octree container built from the bodies.
#[derive(Clone, Debug)]
pub struct Octree {
    _private: (),
}

impl Octree {
    pub fn build(bodies: &[Body]) -> Self {
        let _ = bodies;
        todo!()
    }
    pub fn total_mass(&self) -> f64 {
        todo!()
    }
    pub fn center_of_mass(&self) -> Vec3 {
        todo!()
    }
}

pub fn direct_accelerations(bodies: &[Body], softening: f64) -> Vec<Vec3> {
    let _ = (bodies, softening);
    todo!()
}

pub fn barnes_hut_accelerations(bodies: &[Body], theta: f64, softening: f64) -> Vec<Vec3> {
    let _ = (bodies, theta, softening);
    todo!()
}

pub fn velocity_verlet_step(bodies: &mut [Body], dt: f64, softening: f64) {
    let _ = (bodies, dt, softening);
    todo!()
}

pub fn kinetic_energy(bodies: &[Body]) -> f64 {
    let _ = bodies;
    todo!()
}

pub fn potential_energy(bodies: &[Body], softening: f64) -> f64 {
    let _ = (bodies, softening);
    todo!()
}

pub fn total_energy(bodies: &[Body], softening: f64) -> f64 {
    let _ = (bodies, softening);
    todo!()
}

pub fn total_momentum(bodies: &[Body]) -> Vec3 {
    let _ = bodies;
    todo!()
}
