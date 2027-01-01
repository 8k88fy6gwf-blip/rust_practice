//! ALG-65: Barnes-Hut N-Body & Velocity Verlet.
//!
//! 3D velocity-Verlet gravitational integration with an octree and Barnes-Hut
//! multipole (center-of-mass monopole) force approximation governed by an
//! opening-angle threshold `theta`. Units use `G = 1`.

/// 3D vector with the minimal arithmetic needed by the integrator.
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

#[derive(Clone, Debug)]
struct OctNode {
    center: Vec3,
    half_size: f64,
    mass: f64,
    com: Vec3,
    body: Option<usize>,
    children: Option<Box<[Option<OctNode>; 8]>>,
}

impl OctNode {
    fn new(center: Vec3, half_size: f64) -> Self {
        Self {
            center,
            half_size,
            mass: 0.0,
            com: Vec3::zero(),
            body: None,
            children: None,
        }
    }

    /// Add `idx` to this subtree, updating the mass and center of mass.
    fn insert(&mut self, idx: usize, bodies: &[Body]) {
        let b = bodies[idx];
        let old_mass = self.mass;
        let new_mass = old_mass + b.mass;
        self.com = if old_mass == 0.0 {
            b.pos
        } else {
            self.com
                .scale(old_mass / new_mass)
                .add(b.pos.scale(b.mass / new_mass))
        };
        self.mass = new_mass;
        self.place(idx, bodies);
    }

    /// Place a body in the correct child, splitting leaves as necessary.
    fn place(&mut self, idx: usize, bodies: &[Body]) {
        if self.children.is_none() {
            if let Some(existing) = self.body {
                self.body = None;
                self.children = Some(Box::new(std::array::from_fn(|_| None)));
                self.place_child(existing, bodies);
            } else {
                self.body = Some(idx);
                return;
            }
        }
        self.place_child(idx, bodies);
    }

    fn place_child(&mut self, idx: usize, bodies: &[Body]) {
        let p = bodies[idx].pos;
        let oct = (p.x >= self.center.x) as usize
            | (((p.y >= self.center.y) as usize) << 1)
            | (((p.z >= self.center.z) as usize) << 2);
        let h = self.half_size * 0.5;
        let child_center = Vec3::new(
            self.center.x + if oct & 1 != 0 { h } else { -h },
            self.center.y + if oct & 2 != 0 { h } else { -h },
            self.center.z + if oct & 4 != 0 { h } else { -h },
        );
        let children = self.children.as_mut().unwrap();
        let child = children[oct].get_or_insert_with(|| OctNode::new(child_center, h));
        child.insert(idx, bodies);
    }

    /// Traverse the tree, accumulating the acceleration on body `target`.
    fn accel_on(
        &self,
        target: usize,
        bodies: &[Body],
        theta: f64,
        softening: f64,
        out: &mut Vec3,
    ) {
        let pos = bodies[target].pos;
        if self.children.is_none() {
            if let Some(b) = self.body {
                if b != target {
                    *out = out.add(pair_accel(pos, bodies[b], softening));
                }
            }
            return;
        }
        let d = self.com.sub(pos);
        let dist = d.norm();
        let size = 2.0 * self.half_size;
        if dist > 0.0 && size / dist < theta {
            *out = out.add(monopole_accel(d, self.mass, softening));
        } else if let Some(children) = &self.children {
            for child in children.iter().flatten() {
                child.accel_on(target, bodies, theta, softening, out);
            }
        }
    }
}

/// Hierarchical octree storing masses and centers of mass of body subsets.
#[derive(Clone, Debug)]
pub struct Octree {
    root: Option<OctNode>,
}

impl Octree {
    /// Build an octree spanning the bounding cube of all bodies.
    pub fn build(bodies: &[Body]) -> Self {
        if bodies.is_empty() {
            return Self { root: None };
        }
        let mut min = bodies[0].pos;
        let mut max = bodies[0].pos;
        for b in bodies {
            min.x = min.x.min(b.pos.x);
            min.y = min.y.min(b.pos.y);
            min.z = min.z.min(b.pos.z);
            max.x = max.x.max(b.pos.x);
            max.y = max.y.max(b.pos.y);
            max.z = max.z.max(b.pos.z);
        }
        let center = min.add(max).scale(0.5);
        let mut half = 0.0f64;
        for b in bodies {
            half = half.max((b.pos.x - center.x).abs());
            half = half.max((b.pos.y - center.y).abs());
            half = half.max((b.pos.z - center.z).abs());
        }
        // A small pad keeps bodies strictly inside sub-cells on re-insertion.
        let half_size = if half > 0.0 { half * 1.0001 } else { 1.0 };
        let mut root = OctNode::new(center, half_size);
        for i in 0..bodies.len() {
            root.insert(i, bodies);
        }
        Self { root: Some(root) }
    }

    /// Total mass contained in the tree.
    pub fn total_mass(&self) -> f64 {
        self.root.as_ref().map(|r| r.mass).unwrap_or(0.0)
    }

    /// Mass-weighted center of mass of all bodies in the tree.
    pub fn center_of_mass(&self) -> Vec3 {
        self.root.as_ref().map(|r| r.com).unwrap_or(Vec3::zero())
    }
}

fn monopole_accel(delta: Vec3, mass: f64, softening: f64) -> Vec3 {
    let r2 = delta.norm_sq() + softening * softening;
    let inv_r3 = 1.0 / (r2 * r2.sqrt());
    delta.scale(G * mass * inv_r3)
}

fn pair_accel(pos_i: Vec3, b_j: Body, softening: f64) -> Vec3 {
    monopole_accel(b_j.pos.sub(pos_i), b_j.mass, softening)
}

/// Direct O(N^2) gravitational acceleration on every body.
pub fn direct_accelerations(bodies: &[Body], softening: f64) -> Vec<Vec3> {
    let mut acc = vec![Vec3::zero(); bodies.len()];
    for i in 0..bodies.len() {
        let mut a = Vec3::zero();
        for j in 0..bodies.len() {
            if i != j {
                a = a.add(pair_accel(bodies[i].pos, bodies[j], softening));
            }
        }
        acc[i] = a;
    }
    acc
}

/// Barnes-Hut approximate accelerations using opening angle `theta`.
///
/// Nodes with `width / distance < theta` are replaced by a point mass at their
/// center of mass; otherwise the traversal descends into their children.
pub fn barnes_hut_accelerations(bodies: &[Body], theta: f64, softening: f64) -> Vec<Vec3> {
    let tree = Octree::build(bodies);
    let mut acc = vec![Vec3::zero(); bodies.len()];
    if let Some(root) = &tree.root {
        for (i, slot) in acc.iter_mut().enumerate() {
            let mut a = Vec3::zero();
            root.accel_on(i, bodies, theta, softening, &mut a);
            *slot = a;
        }
    }
    acc
}

/// One velocity-Verlet step using direct gravitational accelerations.
pub fn velocity_verlet_step(bodies: &mut [Body], dt: f64, softening: f64) {
    let acc = direct_accelerations(bodies, softening);
    let half_dt2 = 0.5 * dt * dt;
    for (i, b) in bodies.iter_mut().enumerate() {
        b.pos = b.pos.add(b.vel.scale(dt)).add(acc[i].scale(half_dt2));
    }
    let acc_new = direct_accelerations(bodies, softening);
    let half_dt = 0.5 * dt;
    for (i, b) in bodies.iter_mut().enumerate() {
        b.vel = b.vel.add(acc[i].add(acc_new[i]).scale(half_dt));
    }
}

pub fn kinetic_energy(bodies: &[Body]) -> f64 {
    bodies
        .iter()
        .map(|b| 0.5 * b.mass * b.vel.norm_sq())
        .sum()
}

/// Pairwise softened gravitational potential energy.
pub fn potential_energy(bodies: &[Body], softening: f64) -> f64 {
    let eps2 = softening * softening;
    let mut u = 0.0;
    for i in 0..bodies.len() {
        for j in (i + 1)..bodies.len() {
            let r2 = bodies[i].pos.sub(bodies[j].pos).norm_sq() + eps2;
            u -= G * bodies[i].mass * bodies[j].mass / r2.sqrt();
        }
    }
    u
}

pub fn total_energy(bodies: &[Body], softening: f64) -> f64 {
    kinetic_energy(bodies) + potential_energy(bodies, softening)
}

pub fn total_momentum(bodies: &[Body]) -> Vec3 {
    bodies
        .iter()
        .fold(Vec3::zero(), |acc, b| acc.add(b.vel.scale(b.mass)))
}
