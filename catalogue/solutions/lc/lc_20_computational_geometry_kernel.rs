//! LC-20: Computational Geometry Kernel (Convex Hull & Rotating Calipers).

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Point {
    pub x: i64,
    pub y: i64,
}

pub fn cross(o: Point, a: Point, b: Point) -> i128 {
    (a.x as i128 - o.x as i128) * (b.y as i128 - o.y as i128)
        - (a.y as i128 - o.y as i128) * (b.x as i128 - o.x as i128)
}

pub fn dist2(a: Point, b: Point) -> i128 {
    let dx = a.x as i128 - b.x as i128;
    let dy = a.y as i128 - b.y as i128;
    dx * dx + dy * dy
}

pub fn convex_hull(points: &[Point]) -> Vec<Point> {
    let mut pts = points.to_vec();
    pts.sort_unstable();
    pts.dedup();
    if pts.len() <= 2 {
        return pts;
    }

    let mut lower: Vec<Point> = Vec::with_capacity(pts.len());
    for &p in &pts {
        while lower.len() >= 2 && cross(lower[lower.len() - 2], lower[lower.len() - 1], p) <= 0 {
            lower.pop();
        }
        lower.push(p);
    }

    let mut upper: Vec<Point> = Vec::with_capacity(pts.len());
    for &p in pts.iter().rev() {
        while upper.len() >= 2 && cross(upper[upper.len() - 2], upper[upper.len() - 1], p) <= 0 {
            upper.pop();
        }
        upper.push(p);
    }

    lower.pop();
    upper.pop();
    lower.extend(upper);
    lower
}

pub fn diameter_squared(points: &[Point]) -> i128 {
    let hull = convex_hull(points);
    let m = hull.len();
    if m <= 1 {
        return 0;
    }
    if m == 2 {
        return dist2(hull[0], hull[1]);
    }
    let mut best = 0i128;
    let mut j = 1usize;
    for i in 0..m {
        let ni = (i + 1) % m;
        loop {
            let nj = (j + 1) % m;
            let cur_area = cross(hull[i], hull[ni], hull[j]).abs();
            let next_area = cross(hull[i], hull[ni], hull[nj]).abs();
            if next_area > cur_area {
                j = nj;
            } else {
                break;
            }
        }
        best = best.max(dist2(hull[i], hull[j]));
        best = best.max(dist2(hull[ni], hull[j]));
    }
    best
}

pub fn polygon_area_twice(polygon: &[Point]) -> i128 {
    let n = polygon.len();
    if n < 3 {
        return 0;
    }
    let mut acc = 0i128;
    for i in 0..n {
        let a = polygon[i];
        let b = polygon[(i + 1) % n];
        acc += a.x as i128 * b.y as i128 - a.y as i128 * b.x as i128;
    }
    acc.abs()
}
