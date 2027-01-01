//! Hash-based Merkle tree authentication paths (toy 64-bit hash).

fn h(a: u64, b: u64) -> u64 {
    let mut x = a ^ b.rotate_left(29) ^ 0x9e3779b97f4a7c15;
    x = (x ^ (x >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94d049bb133111eb);
    x ^ (x >> 31)
}

pub fn leaf_hash(data: &[u8]) -> u64 {
    let mut hval = 0xcbf29ce484222325u64;
    for &b in data {
        hval ^= b as u64;
        hval = hval.wrapping_mul(0x100000001b3);
    }
    h(hval, data.len() as u64)
}

#[derive(Debug, Clone)]
pub struct MerkleTree {
    leaves: Vec<u64>,
    levels: Vec<Vec<u64>>,
}

impl MerkleTree {
    pub fn new(leaves: Vec<u64>) -> Self {
        assert!(!leaves.is_empty());
        let n = leaves.len().next_power_of_two();
        let mut cur = leaves.clone();
        cur.resize(n, 0);
        let mut levels = vec![cur.clone()];
        while cur.len() > 1 {
            cur = cur.chunks(2).map(|p| h(p[0], p[1])).collect();
            levels.push(cur.clone());
        }
        Self { leaves, levels }
    }
    pub fn root(&self) -> u64 {
        self.levels.last().unwrap()[0]
    }
    pub fn proof(&self, index: usize) -> Vec<u64> {
        assert!(index < self.leaves.len());
        let mut idx = index;
        let mut path = Vec::new();
        for level in &self.levels[..self.levels.len() - 1] {
            path.push(level[idx ^ 1]);
            idx >>= 1;
        }
        path
    }
    /// Verify a leaf at `index` against `root` using its authentication path.
    /// The index must fit within `path.len()` levels so proofs cannot be replayed
    /// at out-of-range indices.
    pub fn verify(root: u64, index: usize, leaf: u64, path: &[u64]) -> bool {
        if path.len() < usize::BITS as usize && index >= (1usize << path.len()) {
            return false;
        }
        let mut cur = leaf;
        let mut idx = index;
        for &sibling in path {
            cur = if idx % 2 == 0 {
                h(cur, sibling)
            } else {
                h(sibling, cur)
            };
            idx >>= 1;
        }
        cur == root
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn proofs_verify_for_all_leaves() {
        let leaves: Vec<u64> = (0..7u32)
            .map(|i| leaf_hash(format!("leaf-{i}").as_bytes()))
            .collect();
        let tree = MerkleTree::new(leaves.clone());
        for (i, &leaf) in leaves.iter().enumerate() {
            let path = tree.proof(i);
            assert!(MerkleTree::verify(tree.root(), i, leaf, &path));
        }
        assert!(!MerkleTree::verify(
            tree.root(),
            0,
            leaves[0] ^ 1,
            &tree.proof(0)
        ));
    }

    #[test]
    fn tampered_sibling_breaks_proof() {
        let leaves: Vec<u64> = (0..4u32).map(|i| leaf_hash(&[i as u8])).collect();
        let tree = MerkleTree::new(leaves.clone());
        let mut path = tree.proof(2);
        path[0] ^= 0xff;
        assert!(!MerkleTree::verify(tree.root(), 2, leaves[2], &path));
        assert_eq!(
            tree.root(),
            h(h(leaves[0], leaves[1]), h(leaves[2], leaves[3]))
        );
    }

    #[test]
    fn rejects_indices_outside_proof_height() {
        let single = vec![leaf_hash(b"only")];
        let tree = MerkleTree::new(single.clone());
        let path = tree.proof(0);
        assert!(path.is_empty());
        assert!(MerkleTree::verify(tree.root(), 0, single[0], &path));
        assert!(!MerkleTree::verify(tree.root(), 1, single[0], &path));

        let leaves: Vec<u64> = (0..4u32).map(|i| leaf_hash(&[i as u8])).collect();
        let tree = MerkleTree::new(leaves.clone());
        let path = tree.proof(1);
        assert!(MerkleTree::verify(tree.root(), 1, leaves[1], &path));
        // Index 5 shares the low two index bits with 1; it must not verify.
        assert!(!MerkleTree::verify(tree.root(), 5, leaves[1], &path));
    }
}
