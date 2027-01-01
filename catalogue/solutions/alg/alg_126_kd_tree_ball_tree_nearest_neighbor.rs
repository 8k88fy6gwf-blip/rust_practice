//! KD-tree with nearest-neighbor and orthogonal range queries, plus a ball tree.

#[derive(Debug, Clone, Copy)]
pub struct Point { pub id: usize, pub x: f64, pub y: f64 }
fn dist2(a: (f64, f64), b: (f64, f64)) -> f64 { (a.0 - b.0).powi(2) + (a.1 - b.1).powi(2) }

#[derive(Debug, Clone)]
struct KdNode { point: Point, axis: usize, left: Option<Box<KdNode>>, right: Option<Box<KdNode>> }

#[derive(Debug, Clone)]
pub struct KdTree { root: Option<Box<KdNode>>, pub len: usize }

impl KdTree {
    pub fn build(points: &[(f64, f64)]) -> Self {
        let pts: Vec<Point> = points.iter().enumerate().map(|(id, &(x, y))| Point { id, x, y }).collect();
        Self { root: Self::build_rec(pts, 0), len: points.len() }
    }
    fn build_rec(mut pts: Vec<Point>, depth: usize) -> Option<Box<KdNode>> {
        if pts.is_empty() { return None; }
        let axis = depth % 2;
        pts.sort_by(|a, b| {
            let (va, vb) = if axis == 0 { (a.x, b.x) } else { (a.y, b.y) };
            va.partial_cmp(&vb).unwrap().then(a.id.cmp(&b.id))
        });
        let mid = pts.len() / 2;
        let median = pts[mid];
        let right_pts = pts.split_off(mid + 1);
        pts.pop();
        Some(Box::new(KdNode { point: median, axis, left: Self::build_rec(pts, depth + 1), right: Self::build_rec(right_pts, depth + 1) }))
    }
    pub fn nearest(&self, qx: f64, qy: f64) -> Option<(usize, f64)> {
        if self.root.is_none() { return None; }
        let mut best: Option<(usize, f64)> = None;
        Self::nearest_rec(self.root.as_deref(), (qx, qy), &mut best);
        best
    }
    fn nearest_rec(node: Option<&KdNode>, q: (f64, f64), best: &mut Option<(usize, f64)>) {
        let Some(n) = node else { return; };
        let d = dist2(q, (n.point.x, n.point.y));
        if best.map_or(true, |(_, bd)| d < bd) { *best = Some((n.point.id, d)); }
        let diff = if n.axis == 0 { q.0 - n.point.x } else { q.1 - n.point.y };
        let (near, far) = if diff <= 0.0 { (n.left.as_deref(), n.right.as_deref()) } else { (n.right.as_deref(), n.left.as_deref()) };
        Self::nearest_rec(near, q, best);
        let bound = best.map_or(f64::INFINITY, |(_, bd)| bd);
        if diff * diff < bound { Self::nearest_rec(far, q, best); }
    }
    pub fn range(&self, min_x: f64, min_y: f64, max_x: f64, max_y: f64) -> Vec<usize> {
        let mut out = Vec::new();
        Self::range_rec(self.root.as_deref(), (min_x, min_y, max_x, max_y), &mut out);
        out.sort_unstable();
        out
    }
    fn range_rec(node: Option<&KdNode>, rect: (f64, f64, f64, f64), out: &mut Vec<usize>) {
        let Some(n) = node else { return; };
        let p = n.point;
        if p.x >= rect.0 && p.x <= rect.2 && p.y >= rect.1 && p.y <= rect.3 { out.push(p.id); }
        if n.axis == 0 {
            if rect.0 <= p.x { Self::range_rec(n.left.as_deref(), rect, out); }
            if rect.2 >= p.x { Self::range_rec(n.right.as_deref(), rect, out); }
        } else {
            if rect.1 <= p.y { Self::range_rec(n.left.as_deref(), rect, out); }
            if rect.3 >= p.y { Self::range_rec(n.right.as_deref(), rect, out); }
        }
    }
}

#[derive(Debug, Clone)]
struct BallNode { point: Point, center: (f64, f64), radius: f64, left: Option<Box<BallNode>>, right: Option<Box<BallNode>> }

#[derive(Debug, Clone)]
pub struct BallTree { root: Option<Box<BallNode>>, pub len: usize }

impl BallTree {
    pub fn build(points: &[(f64, f64)]) -> Self {
        let pts: Vec<Point> = points.iter().enumerate().map(|(id, &(x, y))| Point { id, x, y }).collect();
        Self { root: Self::build_rec(pts), len: points.len() }
    }
    fn bounds(pts: &[Point]) -> ((f64, f64), f64) {
        let (mut minx, mut miny, mut maxx, mut maxy) = (f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);
        for p in pts { minx = minx.min(p.x); miny = miny.min(p.y); maxx = maxx.max(p.x); maxy = maxy.max(p.y); }
        let c = ((minx + maxx) / 2.0, (miny + maxy) / 2.0);
        let r = pts.iter().map(|p| dist2(c, (p.x, p.y)).sqrt()).fold(0.0, f64::max);
        (c, r)
    }
    fn build_rec(mut pts: Vec<Point>) -> Option<Box<BallNode>> {
        if pts.is_empty() { return None; }
        let (center, radius) = Self::bounds(&pts);
        let axis = if radius > 0.0 { 0 } else { 1 };
        pts.sort_by(|a, b| {
            let (va, vb) = if axis == 0 { (a.x, b.x) } else { (a.y, b.y) };
            va.partial_cmp(&vb).unwrap().then(a.id.cmp(&b.id))
        });
        let mid = pts.len() / 2;
        let p = pts[mid];
        let right = pts.split_off(mid + 1);
        pts.pop();
        Some(Box::new(BallNode { point: p, center, radius, left: Self::build_rec(pts), right: Self::build_rec(right) }))
    }
    pub fn nearest(&self, qx: f64, qy: f64) -> Option<(usize, f64)> {
        let mut best = None;
        Self::nearest_rec(self.root.as_deref(), (qx, qy), &mut best);
        best
    }
    fn nearest_rec(node: Option<&BallNode>, q: (f64, f64), best: &mut Option<(usize, f64)>) {
        let Some(n) = node else { return; };
        let d_center = dist2(q, n.center).sqrt();
        let bound = best.map_or(f64::INFINITY, |(_, bd)| bd.sqrt());
        if d_center - n.radius > bound { return; }
        let d = dist2(q, (n.point.x, n.point.y));
        if best.map_or(true, |(_, bd)| d < bd) { *best = Some((n.point.id, d)); }
        Self::nearest_rec(n.left.as_deref(), q, best);
        Self::nearest_rec(n.right.as_deref(), q, best);
    }
}
