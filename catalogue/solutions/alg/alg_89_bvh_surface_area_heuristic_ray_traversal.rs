//! Bounding-volume hierarchy with binned surface-area-heuristic (SAH) splits,
//! ray-AABB slab tests and Möller-Trumbore ray-triangle closest-hit traversal.

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vec3 { pub x: f64, pub y: f64, pub z: f64 }
impl Vec3 {
    pub fn new(x: f64, y: f64, z: f64) -> Self { Self { x, y, z } }
    pub fn add(self, o: Vec3) -> Vec3 { Vec3::new(self.x + o.x, self.y + o.y, self.z + o.z) }
    pub fn sub(self, o: Vec3) -> Vec3 { Vec3::new(self.x - o.x, self.y - o.y, self.z - o.z) }
    pub fn scale(self, s: f64) -> Vec3 { Vec3::new(self.x * s, self.y * s, self.z * s) }
    pub fn dot(self, o: Vec3) -> f64 { self.x * o.x + self.y * o.y + self.z * o.z }
    pub fn cross(self, o: Vec3) -> Vec3 {
        Vec3::new(self.y * o.z - self.z * o.y, self.z * o.x - self.x * o.z, self.x * o.y - self.y * o.x)
    }
    pub fn component(self, axis: usize) -> f64 { match axis { 0 => self.x, 1 => self.y, _ => self.z } }
}

#[derive(Debug, Clone, Copy)]
pub struct Ray { pub origin: Vec3, pub dir: Vec3 }

#[derive(Debug, Clone, Copy)]
pub struct Aabb { pub min: Vec3, pub max: Vec3 }
impl Aabb {
    pub fn empty() -> Self { Self { min: Vec3::new(f64::INFINITY, f64::INFINITY, f64::INFINITY), max: Vec3::new(f64::NEG_INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY) } }
    pub fn union(&self, o: &Aabb) -> Aabb {
        Aabb { min: Vec3::new(self.min.x.min(o.min.x), self.min.y.min(o.min.y), self.min.z.min(o.min.z)),
               max: Vec3::new(self.max.x.max(o.max.x), self.max.y.max(o.max.y), self.max.z.max(o.max.z)) }
    }
    pub fn surface_area(&self) -> f64 {
        let dx = (self.max.x - self.min.x).max(0.0);
        let dy = (self.max.y - self.min.y).max(0.0);
        let dz = (self.max.z - self.min.z).max(0.0);
        2.0 * (dx * dy + dy * dz + dz * dx)
    }
    pub fn intersect_ray(&self, ray: &Ray, t_max: f64) -> Option<f64> {
        let mut t_min = 0.0f64;
        let mut t_hi = t_max;
        for axis in 0..3 {
            let o = ray.origin.component(axis);
            let d = ray.dir.component(axis);
            let mn = self.min.component(axis);
            let mx = self.max.component(axis);
            if d.abs() < 1e-15 {
                if o < mn || o > mx { return None; }
            } else {
                let inv = 1.0 / d;
                let mut t0 = (mn - o) * inv;
                let mut t1 = (mx - o) * inv;
                if t0 > t1 { std::mem::swap(&mut t0, &mut t1); }
                t_min = t_min.max(t0);
                t_hi = t_hi.min(t1);
                if t_min > t_hi { return None; }
            }
        }
        Some(t_min)
    }
}

#[derive(Debug, Clone)]
pub struct Triangle { pub a: Vec3, pub b: Vec3, pub c: Vec3 }
impl Triangle {
    pub fn new(a: Vec3, b: Vec3, c: Vec3) -> Self { Self { a, b, c } }
    pub fn bbox(&self) -> Aabb {
        Aabb {
            min: Vec3::new(self.a.x.min(self.b.x).min(self.c.x), self.a.y.min(self.b.y).min(self.c.y), self.a.z.min(self.b.z).min(self.c.z)),
            max: Vec3::new(self.a.x.max(self.b.x).max(self.c.x), self.a.y.max(self.b.y).max(self.c.y), self.a.z.max(self.b.z).max(self.c.z)),
        }
    }
    pub fn centroid(&self) -> Vec3 { self.a.add(self.b).add(self.c).scale(1.0 / 3.0) }
    pub fn intersect_ray(&self, ray: &Ray) -> Option<f64> {
        let eps = 1e-9;
        let e1 = self.b.sub(self.a);
        let e2 = self.c.sub(self.a);
        let p = ray.dir.cross(e2);
        let det = e1.dot(p);
        if det.abs() < eps { return None; }
        let inv_det = 1.0 / det;
        let tvec = ray.origin.sub(self.a);
        let u = tvec.dot(p) * inv_det;
        if u < -eps || u > 1.0 + eps { return None; }
        let q = tvec.cross(e1);
        let v = ray.dir.dot(q) * inv_det;
        if v < -eps || u + v > 1.0 + eps { return None; }
        let t = e2.dot(q) * inv_det;
        if t > eps { Some(t) } else { None }
    }
}

#[derive(Debug, Clone, Copy)]
pub enum SplitStrategy { Sah, Median }

#[derive(Debug, Clone)]
pub struct BvhNode { pub bbox: Aabb, pub left: Option<usize>, pub right: Option<usize>, pub prims: Vec<usize> }
#[derive(Debug, Clone)]
pub struct Bvh { pub nodes: Vec<BvhNode>, pub prims: Vec<Triangle> }

impl Bvh {
    pub fn build(prims: &[Triangle]) -> Self { Self::build_with_strategy(prims, SplitStrategy::Sah) }
    pub fn build_with_strategy(prims: &[Triangle], strategy: SplitStrategy) -> Self {
        let mut bvh = Self { nodes: Vec::new(), prims: prims.to_vec() };
        if !prims.is_empty() {
            let indices: Vec<usize> = (0..prims.len()).collect();
            bvh.build_node(&indices, strategy);
        }
        bvh
    }
    fn build_node(&mut self, indices: &[usize], strategy: SplitStrategy) -> usize {
        let bbox = indices.iter().fold(Aabb::empty(), |acc, &i| acc.union(&self.prims[i].bbox()));
        let idx = self.nodes.len();
        self.nodes.push(BvhNode { bbox, left: None, right: None, prims: Vec::new() });
        if indices.len() <= 4 {
            self.nodes[idx] = BvhNode { bbox, left: None, right: None, prims: indices.to_vec() };
            return idx;
        }
        let centroid_box = indices.iter().fold(Aabb::empty(), |acc, &i| {
            let c = self.prims[i].centroid();
            acc.union(&Aabb { min: c, max: c })
        });
        let mut best_cost = f64::INFINITY;
        let mut best_partition: Option<(Vec<usize>, Vec<usize>)> = None;
        match strategy {
            SplitStrategy::Sah => {
                for axis in 0..3 {
                    const BINS: usize = 8;
                    let cmin = centroid_box.min.component(axis);
                    let cmax = centroid_box.max.component(axis);
                    if (cmax - cmin).abs() < 1e-12 { continue; }
                    let mut bin_box = [Aabb::empty(); BINS];
                    let mut bin_count = [0usize; BINS];
                    for &i in indices {
                        let c = self.prims[i].centroid().component(axis);
                        let mut b = (((c - cmin) / (cmax - cmin)) * BINS as f64) as usize;
                        if b >= BINS { b = BINS - 1; }
                        bin_count[b] += 1;
                        bin_box[b] = bin_box[b].union(&self.prims[i].bbox());
                    }
                    let mut left_area = [0.0f64; BINS - 1];
                    let mut left_count = [0usize; BINS - 1];
                    let mut acc_box = Aabb::empty();
                    let mut acc_n = 0usize;
                    for i in 0..BINS - 1 {
                        acc_box = acc_box.union(&bin_box[i]);
                        acc_n += bin_count[i];
                        left_area[i] = if acc_n > 0 { acc_box.surface_area() * acc_n as f64 } else { 0.0 };
                        left_count[i] = acc_n;
                    }
                    let mut right_box = Aabb::empty();
                    let mut right_n = 0usize;
                    for split in (0..BINS - 1).rev() {
                        right_box = right_box.union(&bin_box[split + 1]);
                        right_n += bin_count[split + 1];
                        if left_count[split] == 0 || right_n == 0 { continue; }
                        let cost = left_area[split] + right_box.surface_area() * right_n as f64;
                        if cost < best_cost {
                            best_cost = cost;
                            let boundary = cmin + (cmax - cmin) * (split + 1) as f64 / BINS as f64;
                            let mut l = Vec::new();
                            let mut r = Vec::new();
                            for &i in indices {
                                if self.prims[i].centroid().component(axis) < boundary { l.push(i); } else { r.push(i); }
                            }
                            if !l.is_empty() && !r.is_empty() { best_partition = Some((l, r)); }
                        }
                    }
                }
            }
            SplitStrategy::Median => {
                let mut best_axis = 0;
                let mut best_extent = -1.0;
                for axis in 0..3 {
                    let ext = centroid_box.max.component(axis) - centroid_box.min.component(axis);
                    if ext > best_extent { best_extent = ext; best_axis = axis; }
                }
                let mut sorted = indices.to_vec();
                sorted.sort_by(|&a, &b| self.prims[a].centroid().component(best_axis)
                    .partial_cmp(&self.prims[b].centroid().component(best_axis)).unwrap());
                let mid = sorted.len() / 2;
                best_partition = Some((sorted[..mid].to_vec(), sorted[mid..].to_vec()));
            }
        }
        let (l, r) = match best_partition {
            Some((l, r)) => (l, r),
            None => {
                let mut sorted = indices.to_vec();
                sorted.sort_by(|&a, &b| self.prims[a].centroid().x.partial_cmp(&self.prims[b].centroid().x).unwrap());
                let mid = sorted.len() / 2;
                (sorted[..mid].to_vec(), sorted[mid..].to_vec())
            }
        };
        let left = self.build_node(&l, strategy);
        let right = self.build_node(&r, strategy);
        self.nodes[idx] = BvhNode { bbox, left: Some(left), right: Some(right), prims: Vec::new() };
        idx
    }

    pub fn trace(&self, ray: &Ray) -> Option<(usize, f64)> {
        if self.nodes.is_empty() { return None; }
        let mut best: Option<(usize, f64)> = None;
        self.trace_node(0, ray, &mut best);
        best
    }
    fn trace_node(&self, idx: usize, ray: &Ray, best: &mut Option<(usize, f64)>) {
        let node = &self.nodes[idx];
        let t_max = best.map_or(f64::INFINITY, |b| b.1);
        if node.bbox.intersect_ray(ray, t_max).is_none() { return; }
        if let (Some(l), Some(r)) = (node.left, node.right) {
            let tl = self.nodes[l].bbox.intersect_ray(ray, t_max).unwrap_or(f64::INFINITY);
            let tr = self.nodes[r].bbox.intersect_ray(ray, t_max).unwrap_or(f64::INFINITY);
            if tl <= tr { self.trace_node(l, ray, best); self.trace_node(r, ray, best); }
            else { self.trace_node(r, ray, best); self.trace_node(l, ray, best); }
        } else {
            for &p in &node.prims {
                if let Some(t) = self.prims[p].intersect_ray(ray) {
                    if t < best.map_or(f64::INFINITY, |b| b.1) { *best = Some((p, t)); }
                }
            }
        }
    }
    pub fn trace_brute(&self, ray: &Ray) -> Option<(usize, f64)> {
        let mut best: Option<(usize, f64)> = None;
        for (i, p) in self.prims.iter().enumerate() {
            if let Some(t) = p.intersect_ray(ray) {
                if t < best.map_or(f64::INFINITY, |b| b.1) { best = Some((i, t)); }
            }
        }
        best
    }
    pub fn sah_cost(&self) -> f64 {
        fn rec(bvh: &Bvh, idx: usize) -> f64 {
            let node = &bvh.nodes[idx];
            if let (Some(l), Some(r)) = (node.left, node.right) {
                let lb = &bvh.nodes[l].bbox;
                let rb = &bvh.nodes[r].bbox;
                let nl = count_prims(bvh, l) as f64;
                let nr = count_prims(bvh, r) as f64;
                lb.surface_area() * nl + rb.surface_area() * nr + rec(bvh, l) + rec(bvh, r)
            } else {
                node.bbox.surface_area() * node.prims.len() as f64
            }
        }
        fn count_prims(bvh: &Bvh, idx: usize) -> usize {
            let n = &bvh.nodes[idx];
            if n.prims.is_empty() {
                n.left.map_or(0, |l| count_prims(bvh, l)) + n.right.map_or(0, |r| count_prims(bvh, r))
            } else { n.prims.len() }
        }
        if self.nodes.is_empty() { 0.0 } else { rec(self, 0) }
    }
}
