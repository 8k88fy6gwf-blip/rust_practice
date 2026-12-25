//! LC-16: Link-Cut Trees (Dynamic Forest Connectivity & Path Queries).

const NONE: usize = usize::MAX;

#[derive(Clone, Copy)]
struct LctNode {
    ch: [usize; 2],
    parent: usize,
    rev: bool,
    val: i64,
    sum: i64,
}

pub struct LinkCutTree {
    nodes: Vec<LctNode>,
}

impl LinkCutTree {
    pub fn new(values: &[i64]) -> Self {
        let nodes = values
            .iter()
            .map(|&val| LctNode {
                ch: [NONE; 2],
                parent: NONE,
                rev: false,
                val,
                sum: val,
            })
            .collect();
        Self { nodes }
    }

    fn is_root(&self, x: usize) -> bool {
        let p = self.nodes[x].parent;
        p == NONE || (self.nodes[p].ch[0] != x && self.nodes[p].ch[1] != x)
    }

    fn pull(&mut self, x: usize) {
        let mut s = self.nodes[x].val;
        let l = self.nodes[x].ch[0];
        let r = self.nodes[x].ch[1];
        if l != NONE {
            s += self.nodes[l].sum;
        }
        if r != NONE {
            s += self.nodes[r].sum;
        }
        self.nodes[x].sum = s;
    }

    fn push(&mut self, x: usize) {
        if self.nodes[x].rev {
            self.nodes[x].rev = false;
            self.nodes[x].ch.swap(0, 1);
            let l = self.nodes[x].ch[0];
            let r = self.nodes[x].ch[1];
            if l != NONE {
                self.nodes[l].rev ^= true;
            }
            if r != NONE {
                self.nodes[r].rev ^= true;
            }
        }
    }

    fn rotate(&mut self, x: usize) {
        let p = self.nodes[x].parent;
        let g = self.nodes[p].parent;
        let is_right = usize::from(self.nodes[p].ch[1] == x);
        let b = self.nodes[x].ch[is_right ^ 1];

        if !self.is_root(p) {
            let p_is_right = usize::from(self.nodes[g].ch[1] == p);
            self.nodes[g].ch[p_is_right] = x;
        }
        self.nodes[x].parent = g;

        self.nodes[x].ch[is_right ^ 1] = p;
        self.nodes[p].parent = x;

        self.nodes[p].ch[is_right] = b;
        if b != NONE {
            self.nodes[b].parent = p;
        }

        self.pull(p);
        self.pull(x);
    }

    fn splay(&mut self, x: usize) {
        // Push lazy reversals from the Splay root down to x.
        let mut stack = Vec::new();
        let mut cur = x;
        stack.push(cur);
        while !self.is_root(cur) {
            cur = self.nodes[cur].parent;
            stack.push(cur);
        }
        while let Some(node) = stack.pop() {
            self.push(node);
        }

        while !self.is_root(x) {
            let p = self.nodes[x].parent;
            let g = self.nodes[p].parent;
            if !self.is_root(p) {
                let zig_zig = (self.nodes[p].ch[1] == x) == (self.nodes[g].ch[1] == p);
                if zig_zig {
                    self.rotate(p);
                } else {
                    self.rotate(x);
                }
            }
            self.rotate(x);
        }
    }

    fn access(&mut self, x: usize) {
        let mut last = NONE;
        let mut cur = x;
        while cur != NONE {
            self.splay(cur);
            self.nodes[cur].ch[1] = last;
            self.pull(cur);
            last = cur;
            cur = self.nodes[cur].parent;
        }
        self.splay(x);
    }

    fn make_root(&mut self, x: usize) {
        self.access(x);
        self.nodes[x].rev ^= true;
        self.push(x);
    }

    fn find_root(&mut self, mut x: usize) -> usize {
        self.access(x);
        loop {
            self.push(x);
            let left = self.nodes[x].ch[0];
            if left == NONE {
                break;
            }
            x = left;
        }
        self.splay(x);
        x
    }

    pub fn link(&mut self, u: usize, v: usize) -> bool {
        if u == v {
            return false;
        }
        self.make_root(u);
        if self.find_root(v) == u {
            return false;
        }
        self.nodes[u].parent = v;
        true
    }

    pub fn cut(&mut self, u: usize, v: usize) -> bool {
        if u == v {
            return false;
        }
        self.make_root(u);
        if self.find_root(v) != u {
            return false;
        }
        if self.nodes[v].parent == u && self.nodes[v].ch[0] == NONE {
            self.nodes[v].parent = NONE;
            self.nodes[u].ch[1] = NONE;
            self.pull(u);
            true
        } else {
            false
        }
    }

    pub fn connected(&mut self, u: usize, v: usize) -> bool {
        if u == v {
            return true;
        }
        self.make_root(u);
        self.find_root(v) == u
    }

    pub fn set_value(&mut self, u: usize, val: i64) {
        self.access(u);
        self.nodes[u].val = val;
        self.pull(u);
    }

    pub fn path_sum(&mut self, u: usize, v: usize) -> Option<i64> {
        if !self.connected(u, v) {
            return None;
        }
        self.make_root(u);
        self.access(v);
        Some(self.nodes[v].sum)
    }
}
