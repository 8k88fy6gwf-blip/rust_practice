//! LC-11: Generic Segment Tree & Fenwick (BIT) Range-Query Crate.

pub struct FenwickTree {
    n: usize,
    bit: Vec<i64>,
}

impl FenwickTree {
    pub fn new(n: usize) -> Self {
        Self {
            n,
            bit: vec![0; n + 1],
        }
    }

    pub fn from_slice(values: &[i64]) -> Self {
        let n = values.len();
        let mut bit = vec![0i64; n + 1];
        for (i, &v) in values.iter().enumerate() {
            let idx = i + 1;
            bit[idx] += v;
            let parent = idx + (idx & idx.wrapping_neg());
            if parent <= n {
                bit[parent] += bit[idx];
            }
        }
        Self { n, bit }
    }

    pub fn add(&mut self, idx: usize, delta: i64) {
        assert!(idx < self.n, "index out of bounds");
        let mut i = idx + 1;
        while i <= self.n {
            self.bit[i] += delta;
            i += i & i.wrapping_neg();
        }
    }

    pub fn prefix_sum(&self, idx: usize) -> i64 {
        assert!(idx < self.n, "index out of bounds");
        let mut i = idx + 1;
        let mut sum = 0i64;
        while i > 0 {
            sum += self.bit[i];
            i -= i & i.wrapping_neg();
        }
        sum
    }

    pub fn range_sum(&self, l: usize, r: usize) -> i64 {
        if l > r {
            return 0;
        }
        let right = self.prefix_sum(r);
        let left = if l == 0 { 0 } else { self.prefix_sum(l - 1) };
        right - left
    }
}

pub trait Monoid: Clone {
    fn identity() -> Self;
    fn combine(&self, other: &Self) -> Self;
}

pub struct SegTree<M: Monoid> {
    n: usize,
    tree: Vec<M>,
}

impl<M: Monoid> SegTree<M> {
    pub fn from_slice(values: &[M]) -> Self {
        let n = values.len();
        let mut tree = vec![M::identity(); 2 * n];
        for (i, v) in values.iter().enumerate() {
            tree[n + i] = v.clone();
        }
        for i in (1..n).rev() {
            tree[i] = tree[i << 1].combine(&tree[(i << 1) | 1]);
        }
        Self { n, tree }
    }

    pub fn set(&mut self, idx: usize, val: M) {
        assert!(idx < self.n, "index out of bounds");
        let mut i = idx + self.n;
        self.tree[i] = val;
        while i > 1 {
            i >>= 1;
            self.tree[i] = self.tree[i << 1].combine(&self.tree[(i << 1) | 1]);
        }
    }

    pub fn query(&self, l: usize, r: usize) -> M {
        if l > r || self.n == 0 {
            return M::identity();
        }
        assert!(r < self.n, "range out of bounds");
        let (mut left, mut right) = (l + self.n, r + self.n + 1);
        let mut acc_l = M::identity();
        let mut acc_r = M::identity();
        while left < right {
            if left & 1 == 1 {
                acc_l = acc_l.combine(&self.tree[left]);
                left += 1;
            }
            if right & 1 == 1 {
                right -= 1;
                acc_r = self.tree[right].combine(&acc_r);
            }
            left >>= 1;
            right >>= 1;
        }
        acc_l.combine(&acc_r)
    }
}

pub struct LazySegTree {
    n: usize,
    tree: Vec<i64>,
    lazy: Vec<i64>,
}

impl LazySegTree {
    pub fn from_slice(values: &[i64]) -> Self {
        let n = values.len();
        let size = (4 * n).max(4);
        let mut st = Self {
            n,
            tree: vec![0; size],
            lazy: vec![0; size],
        };
        if n > 0 {
            st.build(1, 0, n - 1, values);
        }
        st
    }

    fn build(&mut self, node: usize, start: usize, end: usize, values: &[i64]) {
        if start == end {
            self.tree[node] = values[start];
            return;
        }
        let mid = start + (end - start) / 2;
        self.build(node * 2, start, mid, values);
        self.build(node * 2 + 1, mid + 1, end, values);
        self.tree[node] = self.tree[node * 2] + self.tree[node * 2 + 1];
    }

    fn apply(&mut self, node: usize, start: usize, end: usize, delta: i64) {
        self.tree[node] += delta * (end - start + 1) as i64;
        self.lazy[node] += delta;
    }

    fn push(&mut self, node: usize, start: usize, end: usize) {
        let delta = self.lazy[node];
        if delta != 0 && start != end {
            let mid = start + (end - start) / 2;
            self.apply(node * 2, start, mid, delta);
            self.apply(node * 2 + 1, mid + 1, end, delta);
            self.lazy[node] = 0;
        }
    }

    fn update_inner(
        &mut self,
        node: usize,
        start: usize,
        end: usize,
        l: usize,
        r: usize,
        delta: i64,
    ) {
        if r < start || end < l {
            return;
        }
        if l <= start && end <= r {
            self.apply(node, start, end, delta);
            return;
        }
        self.push(node, start, end);
        let mid = start + (end - start) / 2;
        self.update_inner(node * 2, start, mid, l, r, delta);
        self.update_inner(node * 2 + 1, mid + 1, end, l, r, delta);
        self.tree[node] = self.tree[node * 2] + self.tree[node * 2 + 1];
    }

    fn query_inner(&mut self, node: usize, start: usize, end: usize, l: usize, r: usize) -> i64 {
        if r < start || end < l {
            return 0;
        }
        if l <= start && end <= r {
            return self.tree[node];
        }
        self.push(node, start, end);
        let mid = start + (end - start) / 2;
        self.query_inner(node * 2, start, mid, l, r)
            + self.query_inner(node * 2 + 1, mid + 1, end, l, r)
    }

    pub fn range_add(&mut self, l: usize, r: usize, delta: i64) {
        if self.n == 0 || l > r {
            return;
        }
        assert!(r < self.n, "range out of bounds");
        self.update_inner(1, 0, self.n - 1, l, r, delta);
    }

    pub fn range_sum(&mut self, l: usize, r: usize) -> i64 {
        if self.n == 0 || l > r {
            return 0;
        }
        assert!(r < self.n, "range out of bounds");
        self.query_inner(1, 0, self.n - 1, l, r)
    }
}
