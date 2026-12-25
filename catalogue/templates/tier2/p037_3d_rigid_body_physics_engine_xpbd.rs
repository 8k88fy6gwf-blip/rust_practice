//! Project 37: 3D Rigid-Body Physics Engine (XPBD)
//!
//! Implement an Extended Position Based Dynamics (XPBD) 3D particle solver
//! with compliance-weighted distance constraints and substepping.

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vec3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Vec3 {
    pub const ZERO: Self = Self { x: 0.0, y: 0.0, z: 0.0 };

    pub fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }

    pub fn add(self, o: Self) -> Self {
        todo!()
    }

    pub fn sub(self, o: Self) -> Self {
        todo!()
    }

    pub fn scale(self, s: f32) -> Self {
        todo!()
    }

    pub fn len(self) -> f32 {
        todo!()
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Particle {
    pub pos: Vec3,
    pub prev_pos: Vec3,
    pub vel: Vec3,
    pub inv_mass: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DistanceConstraint {
    pub a: usize,
    pub b: usize,
    pub rest_length: f32,
    pub compliance: f32,
    pub lambda: f32,
}

#[derive(Debug, Clone)]
pub struct XpbdWorld {
    pub particles: Vec<Particle>,
    pub constraints: Vec<DistanceConstraint>,
    pub gravity: Vec3,
}

impl XpbdWorld {
    pub fn new(gravity: Vec3) -> Self {
        todo!()
    }

    pub fn add_particle(&mut self, pos: Vec3, inv_mass: f32) -> usize {
        todo!()
    }

    pub fn add_distance_constraint(&mut self, a: usize, b: usize, rest_length: f32, compliance: f32) {
        todo!()
    }

    /// Advance the simulation by `dt` seconds using `substeps` XPBD substeps.
    pub fn step(&mut self, dt: f32, substeps: usize) {
        todo!()
    }
}
