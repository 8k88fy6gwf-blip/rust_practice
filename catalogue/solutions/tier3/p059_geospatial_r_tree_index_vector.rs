//! Project 59: Geospatial R-Tree Index & Vector Tile Server

const MAX_ENTRIES: usize = 4;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BBox {
    pub min_x: f64,
    pub min_y: f64,
    pub max_x: f64,
    pub max_y: f64,
}

impl BBox {
    pub fn intersects(&self, other: &BBox) -> bool {
        self.min_x <= other.max_x
            && self.max_x >= other.min_x
            && self.min_y <= other.max_y
            && self.max_y >= other.min_y
    }

    pub fn union(&self, other: &BBox) -> BBox {
        BBox {
            min_x: self.min_x.min(other.min_x),
            min_y: self.min_y.min(other.min_y),
            max_x: self.max_x.max(other.max_x),
            max_y: self.max_y.max(other.max_y),
        }
    }

    pub fn area(&self) -> f64 {
        (self.max_x - self.min_x).max(0.0) * (self.max_y - self.min_y).max(0.0)
    }

    pub fn enlargement(&self, other: &BBox) -> f64 {
        self.union(other).area() - self.area()
    }
}

#[derive(Debug)]
enum Node<T> {
    Leaf(Vec<(BBox, T)>),
    Internal(Vec<(BBox, Box<Node<T>>)>),
}

fn node_bbox<T>(entries: &[(BBox, T)]) -> BBox {
    let mut iter = entries.iter();
    let mut acc = iter.next().unwrap().0;
    for (b, _) in iter {
        acc = acc.union(b);
    }
    acc
}

fn split_entries<V>(mut entries: Vec<(BBox, V)>) -> (Vec<(BBox, V)>, Vec<(BBox, V)>) {
    let overall = node_bbox(&entries);
    let split_x = (overall.max_x - overall.min_x) >= (overall.max_y - overall.min_y);
    entries.sort_by(|a, b| {
        let ca = if split_x { a.0.min_x + a.0.max_x } else { a.0.min_y + a.0.max_y };
        let cb = if split_x { b.0.min_x + b.0.max_x } else { b.0.min_y + b.0.max_y };
        ca.total_cmp(&cb)
    });
    let mid = entries.len() / 2;
    let right = entries.split_off(mid);
    (entries, right)
}

impl<T> Node<T> {
    fn insert(&mut self, bbox: BBox, value: T) -> Option<(BBox, Node<T>)> {
        match self {
            Node::Leaf(items) => {
                items.push((bbox, value));
                if items.len() > MAX_ENTRIES {
                    let taken = std::mem::take(items);
                    let (left, right) = split_entries(taken);
                    *items = left;
                    let rb = node_bbox(&right);
                    Some((rb, Node::Leaf(right)))
                } else {
                    None
                }
            }
            Node::Internal(children) => {
                let best_idx = children
                    .iter()
                    .enumerate()
                    .min_by(|(_, a), (_, b)| {
                        a.0.enlargement(&bbox)
                            .total_cmp(&b.0.enlargement(&bbox))
                            .then_with(|| a.0.area().total_cmp(&b.0.area()))
                    })
                    .map(|(i, _)| i)
                    .unwrap();
                children[best_idx].0 = children[best_idx].0.union(&bbox);
                if let Some((sb, sibling)) = children[best_idx].1.insert(bbox, value) {
                    children[best_idx].0 = match children[best_idx].1.as_ref() {
                        Node::Leaf(v) => node_bbox(v),
                        Node::Internal(v) => node_bbox(v),
                    };
                    children.push((sb, Box::new(sibling)));
                    if children.len() > MAX_ENTRIES {
                        let taken = std::mem::take(children);
                        let (left, right) = split_entries(taken);
                        *children = left;
                        let rb = node_bbox(&right);
                        return Some((rb, Node::Internal(right)));
                    }
                }
                None
            }
        }
    }

    fn query<'a>(&'a self, region: &BBox, out: &mut Vec<&'a T>) {
        match self {
            Node::Leaf(items) => {
                for (b, val) in items {
                    if b.intersects(region) {
                        out.push(val);
                    }
                }
            }
            Node::Internal(children) => {
                for (b, child) in children {
                    if b.intersects(region) {
                        child.query(region, out);
                    }
                }
            }
        }
    }
}

/// 2D R-Tree storing values associated with bounding boxes.
#[derive(Debug)]
pub struct RTree<T> {
    root: Node<T>,
    len: usize,
}

impl<T> Default for RTree<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> RTree<T> {
    pub fn new() -> Self {
        Self {
            root: Node::Leaf(Vec::new()),
            len: 0,
        }
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn insert(&mut self, bbox: BBox, value: T) {
        self.len += 1;
        if let Some((sb, sibling)) = self.root.insert(bbox, value) {
            let old_root = std::mem::replace(&mut self.root, Node::Leaf(Vec::new()));
            let old_bbox = match &old_root {
                Node::Leaf(v) => node_bbox(v),
                Node::Internal(v) => node_bbox(v),
            };
            self.root = Node::Internal(vec![(old_bbox, Box::new(old_root)), (sb, Box::new(sibling))]);
        }
    }

    pub fn query(&self, region: &BBox) -> Vec<&T> {
        let mut out = Vec::new();
        self.root.query(region, &mut out);
        out
    }
}
