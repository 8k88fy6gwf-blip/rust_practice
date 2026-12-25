//! Project 112: Autonomous Swarm Consensus & Spatial Mesh Operating System
//!
//! Pure-`std` 2D UWB least-squares trilateration solver and Byzantine-resilient
//! coordinate-wise trimmed-mean swarm consensus.

/// A 2D position in meters.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point2D {
    pub x: f64,
    pub y: f64,
}

/// A UWB anchor beacon position and measured range to the target agent.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RangeAnchor {
    pub pos: Point2D,
    pub dist: f64,
}

/// Euclidean distance between two 2D points.
pub fn distance(a: Point2D, b: Point2D) -> f64 {
    ((a.x - b.x).powi(2) + (a.y - b.y).powi(2)).sqrt()
}

/// Estimates target 2D position from at least 3 range anchors using linearized
/// least-squares normal equations. Returns `None` if underdetermined or singular.
pub fn trilaterate_2d(anchors: &[RangeAnchor]) -> Option<Point2D> {
    if anchors.len() < 3 {
        return None;
    }
    let p0 = anchors[0].pos;
    let r0 = anchors[0].dist;

    // Build A^T A and A^T b for 2 * (p_i - p_0) . p = (r_0^2 - r_i^2) + ||p_i||^2 - ||p_0||^2.
    let (mut s_xx, mut s_xy, mut s_yy) = (0.0f64, 0.0f64, 0.0f64);
    let (mut s_xb, mut s_yb) = (0.0f64, 0.0f64);
    let p0_sq = p0.x * p0.x + p0.y * p0.y;
    let r0_sq = r0 * r0;

    for a in &anchors[1..] {
        let ax = 2.0 * (a.pos.x - p0.x);
        let ay = 2.0 * (a.pos.y - p0.y);
        let bi = (r0_sq - a.dist * a.dist) + (a.pos.x * a.pos.x + a.pos.y * a.pos.y) - p0_sq;
        s_xx += ax * ax;
        s_xy += ax * ay;
        s_yy += ay * ay;
        s_xb += ax * bi;
        s_yb += ay * bi;
    }

    let det = s_xx * s_yy - s_xy * s_xy;
    if det.abs() < 1e-10 {
        return None;
    }
    let x = (s_yy * s_xb - s_xy * s_yb) / det;
    let y = (-s_xy * s_xb + s_xx * s_yb) / det;
    Some(Point2D { x, y })
}

/// Coordinate-wise trimmed mean discarding the `trim` smallest and `trim` largest
/// estimates along each axis to tolerate Byzantine outlier agents.
pub fn trimmed_mean_consensus(estimates: &[Point2D], trim: usize) -> Option<Point2D> {
    if estimates.len() <= 2 * trim {
        return None;
    }
    let mut xs: Vec<f64> = estimates.iter().map(|p| p.x).collect();
    let mut ys: Vec<f64> = estimates.iter().map(|p| p.y).collect();
    xs.sort_by(f64::total_cmp);
    ys.sort_by(f64::total_cmp);
    let end = estimates.len() - trim;
    let count = (end - trim) as f64;
    let x = xs[trim..end].iter().sum::<f64>() / count;
    let y = ys[trim..end].iter().sum::<f64>() / count;
    Some(Point2D { x, y })
}
