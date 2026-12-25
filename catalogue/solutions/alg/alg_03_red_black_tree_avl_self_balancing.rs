//! ALG-03: AVL Self-Balancing Ordered Map — Reference Solution.

#[derive(Debug, Clone)]
struct Node<K, V> {
    key: K,
    value: V,
    height: usize,
    left: Option<usize>,
    right: Option<usize>,
}

#[derive(Debug, Clone)]
pub struct AvlMap<K: Ord, V> {
    nodes: Vec<Node<K, V>>,
    root: Option<usize>,
    len: usize,
}

impl<K: Ord, V> Default for AvlMap<K, V> {
    fn default() -> Self {
        Self::new()
    }
}

impl<K: Ord, V> AvlMap<K, V> {
    pub fn new() -> Self {
        Self {
            nodes: Vec::new(),
            root: None,
            len: 0,
        }
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn height(&self) -> usize {
        self.node_height(self.root)
    }

    fn node_height(&self, idx: Option<usize>) -> usize {
        idx.map_or(0, |i| self.nodes[i].height)
    }

    fn update_height(&mut self, idx: usize) {
        let lh = self.node_height(self.nodes[idx].left);
        let rh = self.node_height(self.nodes[idx].right);
        self.nodes[idx].height = 1 + lh.max(rh);
    }

    fn balance_factor(&self, idx: usize) -> isize {
        let lh = self.node_height(self.nodes[idx].left) as isize;
        let rh = self.node_height(self.nodes[idx].right) as isize;
        lh - rh
    }

    fn rotate_right(&mut self, y: usize) -> usize {
        let x = self.nodes[y].left.expect("rotate_right requires left child");
        let t2 = self.nodes[x].right;
        self.nodes[x].right = Some(y);
        self.nodes[y].left = t2;
        self.update_height(y);
        self.update_height(x);
        x
    }

    fn rotate_left(&mut self, x: usize) -> usize {
        let y = self.nodes[x].right.expect("rotate_left requires right child");
        let t2 = self.nodes[y].left;
        self.nodes[y].left = Some(x);
        self.nodes[x].right = t2;
        self.update_height(x);
        self.update_height(y);
        y
    }

    fn rebalance(&mut self, idx: usize) -> usize {
        self.update_height(idx);
        let bf = self.balance_factor(idx);
        if bf > 1 {
            let left = self.nodes[idx].left.unwrap();
            if self.balance_factor(left) < 0 {
                let rotated = self.rotate_left(left);
                self.nodes[idx].left = Some(rotated);
            }
            return self.rotate_right(idx);
        }
        if bf < -1 {
            let right = self.nodes[idx].right.unwrap();
            if self.balance_factor(right) > 0 {
                let rotated = self.rotate_right(right);
                self.nodes[idx].right = Some(rotated);
            }
            return self.rotate_left(idx);
        }
        idx
    }

    fn insert_node(
        &mut self,
        node: Option<usize>,
        key: K,
        value: V,
    ) -> (usize, Option<V>) {
        let Some(idx) = node else {
            let new_idx = self.nodes.len();
            self.nodes.push(Node {
                key,
                value,
                height: 1,
                left: None,
                right: None,
            });
            self.len += 1;
            return (new_idx, None);
        };

        let replaced = match key.cmp(&self.nodes[idx].key) {
            std::cmp::Ordering::Less => {
                let (child, prev) = self.insert_node(self.nodes[idx].left, key, value);
                self.nodes[idx].left = Some(child);
                prev
            }
            std::cmp::Ordering::Greater => {
                let (child, prev) = self.insert_node(self.nodes[idx].right, key, value);
                self.nodes[idx].right = Some(child);
                prev
            }
            std::cmp::Ordering::Equal => {
                let prev = std::mem::replace(&mut self.nodes[idx].value, value);
                return (idx, Some(prev));
            }
        };

        let balanced = self.rebalance(idx);
        (balanced, replaced)
    }

    pub fn insert(&mut self, key: K, value: V) -> Option<V> {
        let root = self.root;
        let (new_root, prev) = self.insert_node(root, key, value);
        self.root = Some(new_root);
        prev
    }

    pub fn get(&self, key: &K) -> Option<&V> {
        let mut cur = self.root;
        while let Some(idx) = cur {
            let node = &self.nodes[idx];
            cur = match key.cmp(&node.key) {
                std::cmp::Ordering::Less => node.left,
                std::cmp::Ordering::Greater => node.right,
                std::cmp::Ordering::Equal => return Some(&node.value),
            };
        }
        None
    }

    pub fn contains_key(&self, key: &K) -> bool {
        self.get(key).is_some()
    }

    fn collect_in_order<'a>(&'a self, idx: Option<usize>, out: &mut Vec<(&'a K, &'a V)>) {
        if let Some(i) = idx {
            let node = &self.nodes[i];
            self.collect_in_order(node.left, out);
            out.push((&node.key, &node.value));
            self.collect_in_order(node.right, out);
        }
    }

    pub fn in_order(&self) -> Vec<(&K, &V)> {
        let mut out = Vec::with_capacity(self.len);
        self.collect_in_order(self.root, &mut out);
        out
    }

    fn check_subtree<'a>(
        &'a self,
        idx: Option<usize>,
        min: Option<&'a K>,
        max: Option<&'a K>,
    ) -> Option<usize> {
        let Some(i) = idx else {
            return Some(0);
        };
        let node = &self.nodes[i];
        if min.is_some_and(|lo| &node.key <= lo) || max.is_some_and(|hi| &node.key >= hi) {
            return None;
        }
        let lh = self.check_subtree(node.left, min, Some(&node.key))?;
        let rh = self.check_subtree(node.right, Some(&node.key), max)?;
        if lh.abs_diff(rh) > 1 {
            return None;
        }
        let expected_h = 1 + lh.max(rh);
        (node.height == expected_h).then_some(expected_h)
    }

    pub fn check_invariants(&self) -> bool {
        self.check_subtree(self.root, None, None).is_some()
    }
}
