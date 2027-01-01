//! Hilbert curve index (xy2d/d2xy) and a bounding-box tree (R-tree variant)
//! with linear split, rectangle intersection queries and nearest-neighbor search.

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect { pub min_x: f64, pub min_y: f64, pub max_x: f64, pub max_y: f64 }

impl Rect {
    pub fn new(min_x: f64, min_y: f64, max_x: f64, max_y: f64) -> Self {
        Self { min_x: min_x.min(max_x), min_y: min_y.min(max_y), max_x: min_x.max(max_x), max_y: min_y.max(max_y) }
    }
    pub fn point(x: f64, y: f64) -> Self { Self { min_x: x, min_y: y, max_x: x, max_y: y } }
    pub fn area(&self) -> f64 { (self.max_x - self.min_x).max(0.0) * (self.max_y - self.min_y).max(0.0) }
    pub fn union(&self, o: Rect) -> Rect {
        Rect { min_x: self.min_x.min(o.min_x), min_y: self.min_y.min(o.min_y), max_x: self.max_x.max(o.max_x), max_y: self.max_y.max(o.max_y) }
    }
    pub fn intersects(&self, o: &Rect) -> bool {
        self.min_x <= o.max_x && self.max_x >= o.min_x && self.min_y <= o.max_y && self.max_y >= o.min_y
    }
    pub fn distance_sq_to_point(&self, x: f64, y: f64) -> f64 {
        let dx = if x < self.min_x { self.min_x - x } else if x > self.max_x { x - self.max_x } else { 0.0 };
        let dy = if y < self.min_y { self.min_y - y } else if y > self.max_y { y - self.max_y } else { 0.0 };
        dx * dx + dy * dy
    }
    fn extent(&self) -> f64 { (self.max_x - self.min_x).max(self.max_y - self.min_y) }
}

fn rot(n: u32, x: &mut u32, y: &mut u32, rx: u32, ry: u32) {
    if ry == 0 {
        if rx == 1 {
            *x = n.wrapping_sub(1).saturating_sub(*x);
            *y = n.wrapping_sub(1).saturating_sub(*y);
        }
        std::mem::swap(x, y);
    }
}

pub fn xy2d(n: u32, mut x: u32, mut y: u32) -> u64 {
    assert!(n.is_power_of_two() && x < n && y < n);
    let mut d = 0u64;
    let mut s = n / 2;
    while s > 0 {
        let rx = ((x & s) > 0) as u32;
        let ry = ((y & s) > 0) as u32;
        d += (s as u64) * (s as u64) * (((3 * rx) ^ ry) as u64);
        if ry == 0 {
            if rx == 1 {
                x = n - 1 - x;
                y = n - 1 - y;
            }
            std::mem::swap(&mut x, &mut y);
        }
        s /= 2;
    }
    d
}

pub fn d2xy(n: u32, mut d: u64) -> (u32, u32) {
    assert!(n.is_power_of_two());
    let mut x = 0u32;
    let mut y = 0u32;
    let mut s = 1u32;
    while s < n {
        let rx = (1 & (d / 2)) as u32;
        let ry = (1 & (d ^ rx as u64)) as u32;
        rot(s, &mut x, &mut y, rx, ry);
        x += s * rx;
        y += s * ry;
        d /= 4;
        s *= 2;
    }
    (x, y)
}

enum RNode {
    Leaf { bbox: Rect, items: Vec<(Rect, usize)> },
    Internal { bbox: Rect, children: Vec<usize> },
}

pub struct RTree {
    nodes: Vec<RNode>,
    root: Option<usize>,
    max_entries: usize,
    len: usize,
}

impl RTree {
    pub fn new(max_entries: usize) -> Self { Self { nodes: Vec::new(), root: None, max_entries: max_entries.max(2), len: 0 } }
    pub fn len(&self) -> usize { self.len }
    pub fn is_empty(&self) -> bool { self.len == 0 }
    fn bbox(&self, idx: usize) -> Rect {
        match &self.nodes[idx] { RNode::Leaf { bbox, .. } | RNode::Internal { bbox, .. } => *bbox }
    }

    pub fn insert(&mut self, rect: Rect, id: usize) {
        match self.root {
            None => {
                self.nodes.push(RNode::Leaf { bbox: rect, items: vec![(rect, id)] });
                self.root = Some(0);
                self.len = 1;
            }
            Some(root) => {
                if let Some(sibling) = self.insert_rec(root, rect, id) {
                    let bbox = self.bbox(root).union(self.bbox(sibling));
                    let new_root = self.nodes.len();
                    self.nodes.push(RNode::Internal { bbox, children: vec![root, sibling] });
                    self.root = Some(new_root);
                }
                self.len += 1;
            }
        }
    }

    fn insert_rec(&mut self, node_idx: usize, rect: Rect, id: usize) -> Option<usize> {
        let is_leaf = matches!(self.nodes[node_idx], RNode::Leaf { .. });
        if is_leaf {
            let (mut bbox, mut items) = match &self.nodes[node_idx] {
                RNode::Leaf { bbox, items } => (*bbox, items.clone()),
                _ => unreachable!(),
            };
            items.push((rect, id));
            bbox = bbox.union(rect);
            if items.len() <= self.max_entries {
                self.nodes[node_idx] = RNode::Leaf { bbox, items };
                return None;
            }
            items.sort_by(|a, b| a.0.min_x.partial_cmp(&b.0.min_x).unwrap());
            let by_x = items.last().unwrap().0.max_x - items.first().unwrap().0.min_x;
            let mut sorted_y = items.clone();
            sorted_y.sort_by(|a, b| a.0.min_y.partial_cmp(&b.0.min_y).unwrap());
            let by_y = sorted_y.last().unwrap().0.max_y - sorted_y.first().unwrap().0.min_y;
            let ordered = if by_x >= by_y { items } else { sorted_y };
            let mid = ordered.len() / 2;
            let left_items = ordered[..mid].to_vec();
            let right_items = ordered[mid..].to_vec();
            let lb = left_items.iter().fold(left_items[0].0, |acc, x| acc.union(x.0));
            let rb = right_items.iter().fold(right_items[0].0, |acc, x| acc.union(x.0));
            self.nodes[node_idx] = RNode::Leaf { bbox: lb, items: left_items };
            let sib = self.nodes.len();
            self.nodes.push(RNode::Leaf { bbox: rb, items: right_items });
            return Some(sib);
        }
        let (_, children) = match &self.nodes[node_idx] {
            RNode::Internal { bbox, children } => (*bbox, children.clone()),
            _ => unreachable!(),
        };
        let mut best_child = children[0];
        let mut best_cost = f64::INFINITY;
        for &c in &children {
            let cb = self.bbox(c);
            let cost = cb.union(rect).area() - cb.area();
            if cost < best_cost { best_cost = cost; best_child = c; }
        }
        let sibling = self.insert_rec(best_child, rect, id);
        let updated_children = {
            let mut ch = children.clone();
            if let Some(s) = sibling { ch.push(s); }
            ch
        };
        let nb = updated_children.iter().fold(self.bbox(updated_children[0]), |acc, &c| acc.union(self.bbox(c)));
        if let RNode::Internal { bbox, children } = &mut self.nodes[node_idx] {
            *bbox = nb;
            *children = updated_children;
        }
        None
    }

    pub fn query(&self, rect: &Rect) -> Vec<usize> {
        let mut out = Vec::new();
        if let Some(root) = self.root { self.query_rec(root, rect, &mut out); }
        out.sort_unstable();
        out
    }
    fn query_rec(&self, idx: usize, rect: &Rect, out: &mut Vec<usize>) {
        match &self.nodes[idx] {
            RNode::Leaf { bbox, items } => {
                if !bbox.intersects(rect) { return; }
                for (r, id) in items { if r.intersects(rect) { out.push(*id); } }
            }
            RNode::Internal { bbox, children } => {
                if !bbox.intersects(rect) { return; }
                for &c in children { self.query_rec(c, rect, out); }
            }
        }
    }

    pub fn nearest(&self, x: f64, y: f64) -> Option<(usize, f64)> {
        let root = self.root?;
        let mut best: Option<(usize, f64)> = None;
        self.nearest_rec(root, x, y, &mut best);
        best
    }
    fn nearest_rec(&self, idx: usize, x: f64, y: f64, best: &mut Option<(usize, f64)>) {
        let bound = best.map_or(f64::INFINITY, |b| b.1);
        if self.bbox(idx).distance_sq_to_point(x, y) > bound { return; }
        match &self.nodes[idx] {
            RNode::Leaf { items, .. } => {
                for (r, id) in items {
                    let d2 = r.distance_sq_to_point(x, y);
                    if d2 < best.map_or(f64::INFINITY, |b| b.1) { *best = Some((*id, d2)); }
                }
            }
            RNode::Internal { children, .. } => {
                let mut sorted = children.clone();
                sorted.sort_by(|&a, &b| self.bbox(a).distance_sq_to_point(x, y)
                    .partial_cmp(&self.bbox(b).distance_sq_to_point(x, y)).unwrap());
                for c in sorted { self.nearest_rec(c, x, y, best); }
            }
        }
    }
}
