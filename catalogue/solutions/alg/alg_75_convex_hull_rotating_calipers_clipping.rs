//! Andrew monotone-chain convex hull, rotating-calipers diameter/width,
//! Sutherland-Hodgman polygon clipping and point-in-polygon tests.

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point { pub x: f64, pub y: f64 }

impl Point {
    pub fn new(x: f64, y: f64) -> Self { Self { x, y } }
}
fn sub(a: Point, b: Point) -> Point { Point::new(a.x - b.x, a.y - b.y) }
fn cross(a: Point, b: Point) -> f64 { a.x * b.y - a.y * b.x }
fn orient(a: Point, b: Point, c: Point) -> f64 { cross(sub(b, a), sub(c, a)) }
fn dist2(a: Point, b: Point) -> f64 { (a.x - b.x).powi(2) + (a.y - b.y).powi(2) }
fn dist(a: Point, b: Point) -> f64 { dist2(a, b).sqrt() }

pub fn convex_hull(points: &[Point]) -> Vec<Point> {
    let mut pts = points.to_vec();
    pts.sort_by(|a, b| a.x.total_cmp(&b.x).then(a.y.total_cmp(&b.y)));
    pts.dedup_by(|a, b| a.x == b.x && a.y == b.y);
    if pts.len() <= 1 { return pts; }
    let mut lower: Vec<Point> = Vec::new();
    for &p in &pts {
        while lower.len() >= 2 && orient(lower[lower.len() - 2], lower[lower.len() - 1], p) <= 0.0 {
            lower.pop();
        }
        lower.push(p);
    }
    let mut upper: Vec<Point> = Vec::new();
    for &p in pts.iter().rev() {
        while upper.len() >= 2 && orient(upper[upper.len() - 2], upper[upper.len() - 1], p) <= 0.0 {
            upper.pop();
        }
        upper.push(p);
    }
    lower.pop();
    upper.pop();
    lower.extend(upper);
    lower
}

pub fn polygon_diameter(hull: &[Point]) -> f64 {
    let n = hull.len();
    if n < 2 { return 0.0; }
    if n == 2 { return dist(hull[0], hull[1]); }
    let mut j = 1usize;
    let mut best = 0.0f64;
    for i in 0..n {
        let ni = (i + 1) % n;
        let edge = sub(hull[ni], hull[i]);
        loop {
            let nj = (j + 1) % n;
            let area_j = cross(edge, sub(hull[j], hull[i])).abs();
            let area_nj = cross(edge, sub(hull[nj], hull[i])).abs();
            if area_nj > area_j + 1e-12 { j = nj; } else { break; }
        }
        best = best.max(dist(hull[i], hull[j])).max(dist(hull[ni], hull[j]));
    }
    best
}

pub fn polygon_width(hull: &[Point]) -> f64 {
    let n = hull.len();
    if n < 3 { return 0.0; }
    let mut min_width = f64::INFINITY;
    for i in 0..n {
        let edge = sub(hull[(i + 1) % n], hull[i]);
        let len = (edge.x * edge.x + edge.y * edge.y).sqrt();
        if len < 1e-15 { continue; }
        let mut max_h = 0.0f64;
        for &p in hull {
            let h = cross(edge, sub(p, hull[i])).abs() / len;
            max_h = max_h.max(h);
        }
        min_width = min_width.min(max_h);
    }
    min_width
}

pub fn polygon_area(poly: &[Point]) -> f64 {
    let n = poly.len();
    if n < 3 { return 0.0; }
    let mut s = 0.0;
    for i in 0..n { s += cross(poly[i], poly[(i + 1) % n]); }
    s.abs() * 0.5
}

pub fn point_in_polygon(poly: &[Point], p: Point) -> bool {
    let n = poly.len();
    if n < 3 { return false; }
    let mut inside = false;
    let mut j = n - 1;
    for i in 0..n {
        let a = poly[i];
        let b = poly[j];
        let intersects = ((a.y > p.y) != (b.y > p.y))
            && (p.x < (b.x - a.x) * (p.y - a.y) / (b.y - a.y) + a.x);
        if intersects { inside = !inside; }
        j = i;
    }
    inside
}

fn line_intersection(s: Point, e: Point, a: Point, b: Point) -> Point {
    let r = sub(e, s);
    let q = sub(b, a);
    let denom = cross(r, q);
    if denom.abs() < 1e-15 { return e; }
    let t = cross(sub(a, s), q) / denom;
    Point::new(s.x + t * r.x, s.y + t * r.y)
}

/// Clip a subject polygon against a convex clip polygon in CCW order.
pub fn clip_polygon_sutherland_hodgman(subject: &[Point], clip: &[Point]) -> Vec<Point> {
    if clip.len() < 3 || subject.is_empty() { return Vec::new(); }
    let mut output: Vec<Point> = subject.to_vec();
    for i in 0..clip.len() {
        let a = clip[i];
        let b = clip[(i + 1) % clip.len()];
        let input = output;
        output = Vec::new();
        if input.is_empty() { break; }
        let mut prev = *input.last().unwrap();
        let mut prev_inside = orient(a, b, prev) >= -1e-12;
        for &cur in &input {
            let cur_inside = orient(a, b, cur) >= -1e-12;
            if cur_inside {
                if !prev_inside {
                    output.push(line_intersection(prev, cur, a, b));
                }
                output.push(cur);
            } else if prev_inside {
                output.push(line_intersection(prev, cur, a, b));
            }
            prev = cur;
            prev_inside = cur_inside;
        }
    }
    output
}
