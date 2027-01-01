//! 2D rigid point-cloud registration with ICP (closed-form Kabsch/SVD-free
//! rotation estimation) and deterministic RANSAC line fitting.

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point2 { pub x: f64, pub y: f64 }
impl Point2 { pub fn new(x: f64, y: f64) -> Self { Self { x, y } } }

#[derive(Debug, Clone, Copy)]
pub struct Rigid2D { pub cos: f64, pub sin: f64, pub tx: f64, pub ty: f64 }

impl Rigid2D {
    pub fn identity() -> Self { Self { cos: 1.0, sin: 0.0, tx: 0.0, ty: 0.0 } }
    pub fn apply(&self, p: Point2) -> Point2 {
        Point2::new(self.cos * p.x - self.sin * p.y + self.tx, self.sin * p.x + self.cos * p.y + self.ty)
    }
    pub fn compose(&self, outer: &Rigid2D) -> Rigid2D {
        // outer(self(x))
        let cos = outer.cos * self.cos - outer.sin * self.sin;
        let sin = outer.sin * self.cos + outer.cos * self.sin;
        let tx = outer.cos * self.tx - outer.sin * self.ty + outer.tx;
        let ty = outer.sin * self.tx + outer.cos * self.ty + outer.ty;
        Rigid2D { cos, sin, tx, ty }
    }
}

pub fn estimate_rigid_2d(src: &[Point2], dst: &[Point2]) -> Option<Rigid2D> {
    if src.len() != dst.len() || src.is_empty() { return None; }
    let n = src.len() as f64;
    let cs = src.iter().fold(Point2::new(0.0, 0.0), |a, p| Point2::new(a.x + p.x, a.y + p.y));
    let cs = Point2::new(cs.x / n, cs.y / n);
    let cd = dst.iter().fold(Point2::new(0.0, 0.0), |a, p| Point2::new(a.x + p.x, a.y + p.y));
    let cd = Point2::new(cd.x / n, cd.y / n);
    let mut dot = 0.0;
    let mut cross = 0.0;
    for (s, d) in src.iter().zip(dst) {
        let sx = s.x - cs.x;
        let sy = s.y - cs.y;
        let dx = d.x - cd.x;
        let dy = d.y - cd.y;
        dot += sx * dx + sy * dy;
        cross += sx * dy - sy * dx;
    }
    if dot.hypot(cross) < 1e-15 { return None; }
    let theta = cross.atan2(dot);
    let cos = theta.cos();
    let sin = theta.sin();
    let tx = cd.x - (cos * cs.x - sin * cs.y);
    let ty = cd.y - (sin * cs.x + cos * cs.y);
    Some(Rigid2D { cos, sin, tx, ty })
}

pub fn icp_2d(src: &[Point2], dst: &[Point2], max_iters: usize, tol: f64) -> Option<(Rigid2D, f64)> {
    if src.is_empty() || dst.is_empty() { return None; }
    let mut current = Rigid2D::identity();
    let mut last_err = f64::INFINITY;
    for _ in 0..max_iters.max(1) {
        let moved: Vec<Point2> = src.iter().map(|p| current.apply(*p)).collect();
        let mut matched = Vec::with_capacity(moved.len());
        let mut err = 0.0;
        for p in &moved {
            let mut best = dst[0];
            let mut best_d = f64::INFINITY;
            for q in dst {
                let d = (p.x - q.x).powi(2) + (p.y - q.y).powi(2);
                if d < best_d { best_d = d; best = *q; }
            }
            matched.push(best);
            err += best_d;
        }
        err /= moved.len() as f64;
        let Some(delta) = estimate_rigid_2d(&moved, &matched) else { break };
        current = current.compose(&delta);
        if (last_err - err).abs() < tol { last_err = err; break; }
        last_err = err;
    }
    let final_err = src.iter().map(|p| {
        let m = current.apply(*p);
        dst.iter().map(|q| (m.x - q.x).powi(2) + (m.y - q.y).powi(2)).fold(f64::INFINITY, f64::min)
    }).sum::<f64>() / src.len() as f64;
    Some((current, final_err))
}

#[derive(Debug, Clone)]
struct Lcg { state: u64 }
impl Lcg {
    fn new(seed: u64) -> Self { Self { state: seed.wrapping_mul(2862933555777941757).wrapping_add(3037000493) | 1 } }
    fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        self.state >> 11
    }
    fn next_f64(&mut self) -> f64 { (self.next_u64() as f64) / (1u64 << 53) as f64 }
    fn usize(&mut self, n: usize) -> usize { (self.next_u64() as usize) % n.max(1) }
}

pub fn ransac_line(points: &[Point2], iterations: usize, threshold: f64, seed: u64) -> Option<(f64, f64)> {
    if points.len() < 2 { return None; }
    let mut rng = Lcg::new(seed);
    let mut best: Option<(f64, f64)> = None;
    let mut best_inliers = 0usize;
    for _ in 0..iterations.max(1) {
        let i = rng.usize(points.len());
        let mut j = rng.usize(points.len());
        if i == j { j = (j + 1) % points.len(); }
        let dx = points[j].x - points[i].x;
        if dx.abs() < 1e-12 { continue; }
        let m = (points[j].y - points[i].y) / dx;
        let b = points[i].y - m * points[i].x;
        let inliers = points.iter().filter(|p| (p.y - (m * p.x + b)).abs() <= threshold).count();
        if inliers > best_inliers {
            best_inliers = inliers;
            best = Some((m, b));
        }
    }
    best
}
