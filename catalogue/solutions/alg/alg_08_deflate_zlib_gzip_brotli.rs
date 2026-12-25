//! ALG-08: Deflate (Canonical Huffman) & Adler-32 Checksum — Reference Solution.

use std::cmp::Reverse;
use std::collections::BinaryHeap;

const MOD_ADLER: u32 = 65521;

pub fn adler32(data: &[u8]) -> u32 {
    let mut a = 1u32;
    let mut b = 0u32;
    for &byte in data {
        a = (a + byte as u32) % MOD_ADLER;
        b = (b + a) % MOD_ADLER;
    }
    (b << 16) | a
}

enum HNode {
    Leaf(usize),
    Branch(Box<HNode>, Box<HNode>),
}

fn assign_depths(node: &HNode, depth: u8, lengths: &mut [u8]) {
    match node {
        HNode::Leaf(sym) => lengths[*sym] = depth,
        HNode::Branch(left, right) => {
            assign_depths(left, depth + 1, lengths);
            assign_depths(right, depth + 1, lengths);
        }
    }
}

pub fn huffman_code_lengths(freqs: &[u64]) -> Vec<u8> {
    let mut lengths = vec![0u8; freqs.len()];
    let mut heap: BinaryHeap<(Reverse<u64>, Reverse<usize>, usize)> = BinaryHeap::new();
    let mut nodes: Vec<HNode> = Vec::new();

    for (sym, &freq) in freqs.iter().enumerate() {
        if freq > 0 {
            let id = nodes.len();
            nodes.push(HNode::Leaf(sym));
            heap.push((Reverse(freq), Reverse(sym), id));
        }
    }

    if heap.is_empty() {
        return lengths;
    }
    if heap.len() == 1 {
        let (_, Reverse(sym), _) = heap.pop().unwrap();
        lengths[sym] = 1;
        return lengths;
    }

    // Store nodes in a Vec<Option<HNode>> so we can move them out when merging.
    let mut pool: Vec<Option<HNode>> = nodes.into_iter().map(Some).collect();
    let mut tie = freqs.len();

    while heap.len() > 1 {
        let (Reverse(f1), _, id1) = heap.pop().unwrap();
        let (Reverse(f2), _, id2) = heap.pop().unwrap();
        let n1 = pool[id1].take().unwrap();
        let n2 = pool[id2].take().unwrap();
        let new_id = pool.len();
        pool.push(Some(HNode::Branch(Box::new(n1), Box::new(n2))));
        heap.push((Reverse(f1 + f2), Reverse(tie), new_id));
        tie += 1;
    }

    let (_, _, root_id) = heap.pop().unwrap();
    let root = pool[root_id].as_ref().unwrap();
    assign_depths(root, 0, &mut lengths);
    lengths
}

pub fn canonical_huffman_codes(lengths: &[u8]) -> Vec<Option<(u32, u8)>> {
    let max_bits = lengths.iter().copied().max().unwrap_or(0) as usize;
    if max_bits == 0 {
        return vec![None; lengths.len()];
    }

    let mut bl_count = vec![0u32; max_bits + 1];
    for &len in lengths {
        if len > 0 {
            bl_count[len as usize] += 1;
        }
    }

    let mut next_code = vec![0u32; max_bits + 1];
    let mut code = 0u32;
    for bits in 1..=max_bits {
        code = (code + bl_count[bits - 1]) << 1;
        next_code[bits] = code;
    }

    let mut result = Vec::with_capacity(lengths.len());
    for &len in lengths {
        if len == 0 {
            result.push(None);
        } else {
            let l = len as usize;
            result.push(Some((next_code[l], len)));
            next_code[l] += 1;
        }
    }
    result
}
