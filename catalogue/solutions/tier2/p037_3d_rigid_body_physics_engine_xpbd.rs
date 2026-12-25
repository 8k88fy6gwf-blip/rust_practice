//! Project 37: 3D Rigid-Body Physics Engine (XPBD)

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
        Self::new(self.x + o.x, self.y + o.y, self.z + o.z)
    }

    pub fn sub(self, o: Self) -> Self {
        Self::new(self.x - o.x, self.y - o.y, self.z - o.z)
    }

    pub fn scale(self, s: f32) -> Self {
        Self::new(self.x * s, self.y * s, self.z * s)
    }

    pub fn len(self) -> f32 {
        (self.x * self.x + self.y * self.y + self.z * self.z).sqrt()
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
        Self {
            particles: Vec::new(),
            constraints: Vec::new(),
            gravity,
        }
    }

    pub fn add_particle(&mut self, pos: Vec3, inv_mass: f32) -> usize {
        let idx = self.particles.len();
        self.particles.push(Particle {
            pos,
            prev_pos: pos,
            vel: Vec3::ZERO,
            inv_mass,
        });
        idx
    }

    pub fn add_distance_constraint(
        &mut self,
        a: usize,
        b: usize,
        rest_length: f32,
        compliance: f32,
    ) {
        self.constraints.push(DistanceConstraint {
            a,
            b,
            rest_length,
            compliance,
            lambda: 0.0,
        });
    }

    pub fn step(&mut self, dt: f32, substeps: usize) {
        if substeps == 0 || dt <= 0.0 {
            return;
        }
        let h = dt / substeps as f32;
        let h2 = h * h;

        for _ in 0..substeps {
            // Predict positions
            for p in &mut self.particles {
                if p.inv_mass == 0.0 {
                    p.prev_pos = p.pos;
                    continue;
                }
                p.vel = p.vel.add(self.gravity.scale(h));
                p.prev_pos = p.pos;
                p.pos = p.pos.add(p.vel.scale(h));
            }

            // Reset Lagrange multipliers and solve constraints
            for c in &mut self.constraints {
                c.lambda = 0.0;
                let pa = self.particles[c.a].pos;
                let pb = self.particles[c.b].pos;
                let wa = self.particles[c.a].inv_mass;
                let wb = self.particles[c.b].inv_mass;
                let w_sum = wa + wb;
                if w_sum == 0.0 {
                    continue;
                }
                let diff = pb.sub(pa);
                let dist = diff.len();
                if dist < 1e-6 {
                    continue;
                }
                let grad = diff.scale(1.0 / dist);
                let constraint_val = dist - c.rest_length;
                let alpha_tilde = c.compliance / h2;
                let delta_lambda = (-constraint_val - alpha_tilde * c.lambda) / (w_sum + alpha_tilde);
                c.lambda += delta_lambda;

                self.particles[c.a].pos = pa.sub(grad.scale(wa * delta_lambda));
                self.particles[c.b].pos = pb.add(grad.scale(wb * delta_lambda));
            }

            // Update velocities
            for p in &mut self.particles {
                if p.inv_mass == 0.0 {
                    p.vel = Vec3::ZERO;
                } else {
                    p.vel = p.pos.sub(p.prev_pos).scale(1.0 / h);
                }
            }
        }
    }
}
