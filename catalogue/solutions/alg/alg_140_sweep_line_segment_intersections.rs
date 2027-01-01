//! Sweep-line orthogonal segment intersection reporting plus general segment predicate.

use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Segment { pub x1: f64, pub y1: f64, pub x2: f64, pub y2: f64 }

impl Segment {
    pub fn new(x1: f64, y1: f64, x2: f64, y2: f64) -> Self { Self { x1, y1, x2, y2 } }
    fn is_horizontal(&self) -> bool { (self.y1 - self.y2).abs() < 1e-12 }
    fn is_vertical(&self) -> bool { (self.x1 - self.x2).abs() < 1e-12 }
    fn xmin(&self) -> f64 { self.x1.min(self.x2) }
    fn xmax(&self) -> f64 { self.x1.max(self.x2) }
    fn ymin(&self) -> f64 { self.y1.min(self.y2) }
    fn ymax(&self) -> f64 { self.y1.max(self.y2) }
}

fn orient(a: (f64, f64), b: (f64, f64), c: (f64, f64)) -> f64 {
    (b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0)
}
fn on_segment(a: (f64, f64), b: (f64, f64), p: (f64, f64)) -> bool {
    p.0 >= a.0.min(b.0) - 1e-12 && p.0 <= a.0.max(b.0) + 1e-12
        && p.1 >= a.1.min(b.1) - 1e-12 && p.1 <= a.1.max(b.1) + 1e-12
}

pub fn segments_intersect(a: &Segment, b: &Segment) -> bool {
    let p1 = (a.x1, a.y1); let p2 = (a.x2, a.y2);
    let p3 = (b.x1, b.y1); let p4 = (b.x2, b.y2);
    let d1 = orient(p3, p4, p1);
    let d2 = orient(p3, p4, p2);
    let d3 = orient(p1, p2, p3);
    let d4 = orient(p1, p2, p4);
    if ((d1 > 1e-12 && d2 < -1e-12) || (d1 < -1e-12 && d2 > 1e-12))
        && ((d3 > 1e-12 && d4 < -1e-12) || (d3 < -1e-12 && d4 > 1e-12)) { return true; }
    if d1.abs() <= 1e-12 && on_segment(p3, p4, p1) { return true; }
    if d2.abs() <= 1e-12 && on_segment(p3, p4, p2) { return true; }
    if d3.abs() <= 1e-12 && on_segment(p1, p2, p3) { return true; }
    if d4.abs() <= 1e-12 && on_segment(p1, p2, p4) { return true; }
    false
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum EventKind { Add, Query, Remove }

/// Reports intersecting pairs (i, j) with i < j of horizontal/vertical segments.
pub fn orthogonal_intersections(segments: &[Segment]) -> Vec<(usize, usize)> {
    let mut events: Vec<(f64, EventKind, usize)> = Vec::new();
    for (i, s) in segments.iter().enumerate() {
        if s.is_horizontal() && !s.is_vertical() {
            events.push((s.xmin(), EventKind::Add, i));
            events.push((s.xmax(), EventKind::Remove, i));
        } else if s.is_vertical() && !s.is_horizontal() {
            events.push((s.x1, EventKind::Query, i));
        }
    }
    events.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap()
        .then(a.1.cmp(&b.1)).then(a.2.cmp(&b.2)));
    let mut active: BTreeMap<(i64, usize), usize> = BTreeMap::new();
    let mut pairs = Vec::new();
    let coord = |v: f64| (v * 1e9).round() as i64;
    for (_x, kind, idx) in events {
        let seg = segments[idx];
        match kind {
            EventKind::Add => {
                active.insert((coord(seg.y1), idx), idx);
            }
            EventKind::Remove => {
                active.remove(&(coord(seg.y1), idx));
            }
            EventKind::Query => {
                let ylo = coord(seg.ymin());
                let yhi = coord(seg.ymax());
                for (&(y, _), &hidx) in active.range((ylo, usize::MIN)..=(yhi, usize::MAX)) {
                    if y >= ylo && y <= yhi {
                        let pair = if idx < hidx { (idx, hidx) } else { (hidx, idx) };
                        pairs.push(pair);
                    }
                }
            }
        }
    }
    pairs.sort_unstable();
    pairs.dedup();
    pairs
}

pub fn brute_intersections(segments: &[Segment]) -> Vec<(usize, usize)> {
    let mut pairs = Vec::new();
    for i in 0..segments.len() {
        for j in i + 1..segments.len() {
            if segments_intersect(&segments[i], &segments[j]) { pairs.push((i, j)); }
        }
    }
    pairs
}
