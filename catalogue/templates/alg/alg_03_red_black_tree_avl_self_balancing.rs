//! ALG-03: AVL Self-Balancing Ordered Map.
//!
//! Arena-indexed AVL tree stored inside a `Vec<Node<K, V>>` with no raw
//! pointers or `unsafe`. Maintains the strict height-balance invariant
//! `|height(left) - height(right)| <= 1` on every node.

/// Node stored inside the `AvlMap` arena.
#[derive(Debug, Clone)]
struct Node<K, V> {
    key: K,
    value: V,
    height: usize,
    left: Option<usize>,
    right: Option<usize>,
}

/// Self-balancing AVL map backed by a `Vec` arena.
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
    /// Create an empty AVL map.
    pub fn new() -> Self {
        todo!()
    }

    /// Number of stored key-value pairs.
    pub fn len(&self) -> usize {
        let _ = self;
        todo!()
    }

    /// Returns `true` if the map contains no elements.
    pub fn is_empty(&self) -> bool {
        let _ = self;
        todo!()
    }

    /// Height of the tree (`0` for empty, `1` for a single root node).
    pub fn height(&self) -> usize {
        let _ = self;
        todo!()
    }

    /// Insert `key -> value`, returning the previous value if `key` existed.
    pub fn insert(&mut self, key: K, value: V) -> Option<V> {
        let _ = (key, value);
        todo!()
    }

    /// Look up `key` in the map.
    pub fn get(&self, key: &K) -> Option<&V> {
        let _ = key;
        todo!()
    }

    /// Returns `true` if `key` is present.
    pub fn contains_key(&self, key: &K) -> bool {
        let _ = key;
        todo!()
    }

    /// Return all entries in strictly ascending key order.
    pub fn in_order(&self) -> Vec<(&K, &V)> {
        let _ = self;
        todo!()
    }

    /// Verify both BST ordering and the AVL height-balance invariant across
    /// the entire tree.
    pub fn check_invariants(&self) -> bool {
        let _ = self;
        todo!()
    }
}
