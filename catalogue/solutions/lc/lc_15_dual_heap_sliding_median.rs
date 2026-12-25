//! LC-15: Dual-Heap Sliding Median & Persistent Segment Tree.

use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};

pub struct RunningMedian {
    lower: BinaryHeap<i64>,
    upper: BinaryHeap<Reverse<i64>>,
}

impl Default for RunningMedian {
    fn default() -> Self {
        Self::new()
    }
}

impl RunningMedian {
    pub fn new() -> Self {
        Self {
            lower: BinaryHeap::new(),
            upper: BinaryHeap::new(),
        }
    }

    pub fn push(&mut self, value: i64) {
        if self.lower.peek().is_none_or(|&top| value <= top) {
            self.lower.push(value);
        } else {
            self.upper.push(Reverse(value));
        }
        if self.lower.len() > self.upper.len() + 1 {
            self.upper.push(Reverse(self.lower.pop().unwrap()));
        } else if self.upper.len() > self.lower.len() {
            self.lower.push(self.upper.pop().unwrap().0);
        }
    }

    pub fn median(&self) -> Option<f64> {
        let lo = *self.lower.peek()?;
        if self.lower.len() > self.upper.len() {
            Some(lo as f64)
        } else {
            let hi = self.upper.peek().unwrap().0;
            Some((lo as f64 + hi as f64) * 0.5)
        }
    }
}

struct DualHeap {
    lower: BinaryHeap<i64>,
    upper: BinaryHeap<Reverse<i64>>,
    delayed: HashMap<i64, usize>,
    lower_size: usize,
    upper_size: usize,
}

impl DualHeap {
    fn new() -> Self {
        Self {
            lower: BinaryHeap::new(),
            upper: BinaryHeap::new(),
            delayed: HashMap::new(),
            lower_size: 0,
            upper_size: 0,
        }
    }

    fn prune_lower(&mut self) {
        while let Some(&top) = self.lower.peek() {
            if let Some(cnt) = self.delayed.get_mut(&top) {
                if *cnt == 1 {
                    self.delayed.remove(&top);
                } else {
                    *cnt -= 1;
                }
                self.lower.pop();
            } else {
                break;
            }
        }
    }

    fn prune_upper(&mut self) {
        while let Some(&Reverse(top)) = self.upper.peek() {
            if let Some(cnt) = self.delayed.get_mut(&top) {
                if *cnt == 1 {
                    self.delayed.remove(&top);
                } else {
                    *cnt -= 1;
                }
                self.upper.pop();
            } else {
                break;
            }
        }
    }

    fn rebalance(&mut self) {
        if self.lower_size > self.upper_size + 1 {
            let v = self.lower.pop().unwrap();
            self.upper.push(Reverse(v));
            self.lower_size -= 1;
            self.upper_size += 1;
            self.prune_lower();
        } else if self.lower_size < self.upper_size {
            let v = self.upper.pop().unwrap().0;
            self.lower.push(v);
            self.upper_size -= 1;
            self.lower_size += 1;
            self.prune_upper();
        }
    }

    fn insert(&mut self, num: i64) {
        if self.lower.is_empty() || num <= *self.lower.peek().unwrap() {
            self.lower.push(num);
            self.lower_size += 1;
        } else {
            self.upper.push(Reverse(num));
            self.upper_size += 1;
        }
        self.rebalance();
    }

    fn erase(&mut self, num: i64) {
        *self.delayed.entry(num).or_insert(0) += 1;
        let lo_top = *self.lower.peek().unwrap();
        if num <= lo_top {
            self.lower_size -= 1;
            if num == lo_top {
                self.prune_lower();
            }
        } else {
            self.upper_size -= 1;
            if self.upper.peek().is_some_and(|&Reverse(t)| t == num) {
                self.prune_upper();
            }
        }
        self.rebalance();
    }

    fn median(&self, k: usize) -> f64 {
        let lo = *self.lower.peek().unwrap();
        if k % 2 == 1 {
            lo as f64
        } else {
            let hi = self.upper.peek().unwrap().0;
            (lo as f64 + hi as f64) * 0.5
        }
    }
}

pub fn sliding_window_median(nums: &[i64], k: usize) -> Vec<f64> {
    if k == 0 || k > nums.len() {
        return Vec::new();
    }
    let mut dh = DualHeap::new();
    for &x in &nums[..k] {
        dh.insert(x);
    }
    let mut out = Vec::with_capacity(nums.len() - k + 1);
    out.push(dh.median(k));
    for i in k..nums.len() {
        dh.insert(nums[i]);
        dh.erase(nums[i - k]);
        out.push(dh.median(k));
    }
    out
}

#[derive(Clone, Copy)]
struct PNode {
    left: usize,
    right: usize,
    val: i64,
}

pub struct PersistentArray {
    n: usize,
    nodes: Vec<PNode>,
    roots: Vec<usize>,
}

impl PersistentArray {
    pub fn from_slice(initial: &[i64]) -> Self {
        let n = initial.len();
        let mut pa = Self {
            n,
            nodes: Vec::with_capacity(n * 2 + 1),
            roots: Vec::new(),
        };
        let root = if n > 0 {
            pa.build(initial, 0, n - 1)
        } else {
            0
        };
        pa.roots.push(root);
        pa
    }

    fn build(&mut self, values: &[i64], l: usize, r: usize) -> usize {
        if l == r {
            let id = self.nodes.len();
            self.nodes.push(PNode {
                left: 0,
                right: 0,
                val: values[l],
            });
            return id;
        }
        let mid = l + (r - l) / 2;
        let left = self.build(values, l, mid);
        let right = self.build(values, mid + 1, r);
        let id = self.nodes.len();
        self.nodes.push(PNode {
            left,
            right,
            val: 0,
        });
        id
    }

    fn update_node(&mut self, node: usize, l: usize, r: usize, idx: usize, val: i64) -> usize {
        if l == r {
            let id = self.nodes.len();
            self.nodes.push(PNode {
                left: 0,
                right: 0,
                val,
            });
            return id;
        }
        let mid = l + (r - l) / 2;
        let cur = self.nodes[node];
        let (new_l, new_r) = if idx <= mid {
            (self.update_node(cur.left, l, mid, idx, val), cur.right)
        } else {
            (cur.left, self.update_node(cur.right, mid + 1, r, idx, val))
        };
        let id = self.nodes.len();
        self.nodes.push(PNode {
            left: new_l,
            right: new_r,
            val: 0,
        });
        id
    }

    pub fn update(&mut self, version: usize, idx: usize, val: i64) -> usize {
        assert!(version < self.roots.len(), "invalid version");
        assert!(idx < self.n, "index out of bounds");
        let root = self.roots[version];
        let new_root = self.update_node(root, 0, self.n - 1, idx, val);
        let new_ver = self.roots.len();
        self.roots.push(new_root);
        new_ver
    }

    pub fn get(&self, version: usize, idx: usize) -> i64 {
        assert!(version < self.roots.len(), "invalid version");
        assert!(idx < self.n, "index out of bounds");
        let mut node = self.roots[version];
        let (mut l, mut r) = (0usize, self.n - 1);
        while l < r {
            let mid = l + (r - l) / 2;
            if idx <= mid {
                node = self.nodes[node].left;
                r = mid;
            } else {
                node = self.nodes[node].right;
                l = mid + 1;
            }
        }
        self.nodes[node].val
    }

    pub fn versions(&self) -> usize {
        self.roots.len()
    }
}
