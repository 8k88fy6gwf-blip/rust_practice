//! Minimal SMILES molecular graph parser and Morgan/ECFP-style fingerprints.

use std::collections::{BTreeMap, HashMap};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Molecule { pub atoms: Vec<String>, pub bonds: Vec<(usize, usize, u8)> }

impl Molecule {
    pub fn heavy_atom_formula(&self) -> String {
        let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
        for a in &self.atoms { *counts.entry(a.as_str()).or_insert(0) += 1; }
        let mut items: Vec<(&str, usize)> = counts.into_iter().collect();
        items.sort_by_key(|&(sym, _)| (if sym == "C" { 0 } else if sym == "H" { 1 } else { 2 }, sym));
        let mut out = String::new();
        for (sym, n) in items {
            out.push_str(sym);
            if n > 1 { out.push_str(&n.to_string()); }
        }
        out
    }
    pub fn bond_order(&self, a: usize, b: usize) -> Option<u8> {
        self.bonds.iter().find(|&&(u, v, _)| (u == a && v == b) || (u == b && v == a)).map(|&(_, _, o)| o)
    }
    pub fn neighbors(&self, a: usize) -> Vec<(usize, u8)> {
        self.bonds.iter().filter_map(|&(u, v, o)| {
            if u == a { Some((v, o)) } else if v == a { Some((u, o)) } else { None }
        }).collect()
    }
}

pub fn parse_smiles(smiles: &str) -> Result<Molecule, String> {
    if smiles.trim().is_empty() { return Err("empty SMILES".into()); }
    let bytes = smiles.as_bytes();
    let mut pos = 0usize;
    let mut atoms: Vec<String> = Vec::new();
    let mut bonds: Vec<(usize, usize, u8)> = Vec::new();
    let mut current: Option<usize> = None;
    let mut branch_stack: Vec<usize> = Vec::new();
    let mut pending_bond: u8 = 1;
    let mut rings: HashMap<u8, (usize, u8)> = HashMap::new();
    let connect = |bonds: &mut Vec<(usize, usize, u8)>, a: usize, b: usize, order: u8| {
        if a == b { return Err("self bond".to_string()); }
        if bonds.iter().any(|&(u, v, _)| (u == a && v == b) || (u == b && v == a)) {
            return Err("duplicate bond".into());
        }
        bonds.push((a, b, order));
        Ok(())
    };
    while pos < bytes.len() {
        match bytes[pos] {
            b'(' => {
                branch_stack.push(current.ok_or("branch without atom")?);
                pos += 1;
            }
            b')' => {
                current = Some(branch_stack.pop().ok_or("unmatched )")?);
                pos += 1;
            }
            b'-' => { pending_bond = 1; pos += 1; }
            b'=' => { pending_bond = 2; pos += 1; }
            b'#' => { pending_bond = 3; pos += 1; }
            b'0'..=b'9' => {
                let d = bytes[pos] - b'0';
                let atom = current.ok_or("ring digit without atom")?;
                if let Some((other, stored_order)) = rings.remove(&d) {
                    let order = if pending_bond != 1 { pending_bond } else if stored_order != 1 { stored_order } else { 1 };
                    connect(&mut bonds, atom, other, order)?;
                } else {
                    rings.insert(d, (atom, pending_bond));
                }
                pending_bond = 1;
                pos += 1;
            }
            b'[' => {
                let close = smiles[pos..].find(']').ok_or("unclosed bracket atom")? + pos;
                let inner = &smiles[pos + 1..close];
                let letters: String = inner.chars().take_while(|c| c.is_ascii_alphabetic()).collect();
                if letters.is_empty() { return Err("bad bracket atom".into()); }
                let symbol = normalize_element(&letters)?;
                let idx = atoms.len();
                atoms.push(symbol);
                if let Some(prev) = current { connect(&mut bonds, prev, idx, pending_bond)?; }
                current = Some(idx);
                pending_bond = 1;
                pos = close + 1;
            }
            b'A'..=b'Z' | b'a'..=b'z' => {
                let two = if pos + 1 < bytes.len() {
                    let candidate = &smiles[pos..pos + 2];
                    matches!(candidate, "Cl" | "Br") 
                } else { false };
                let raw = if two { &smiles[pos..pos + 2] } else { &smiles[pos..pos + 1] };
                let symbol = normalize_element(raw)?;
                let idx = atoms.len();
                atoms.push(symbol);
                if let Some(prev) = current { connect(&mut bonds, prev, idx, pending_bond)?; }
                current = Some(idx);
                pending_bond = 1;
                pos += if two { 2 } else { 1 };
            }
            b'.' => { current = None; pending_bond = 1; pos += 1; }
            other => return Err(format!("unexpected character '{}'", other as char)),
        }
    }
    if !rings.is_empty() { return Err("unclosed ring closure".into()); }
    if !branch_stack.is_empty() { return Err("unclosed branch".into()); }
    if atoms.is_empty() { return Err("no atoms".into()); }
    Ok(Molecule { atoms, bonds })
}

fn normalize_element(raw: &str) -> Result<String, String> {
    let mut chars = raw.chars();
    let first = chars.next().ok_or("empty element")?;
    let mut out = String::new();
    out.push(first.to_ascii_uppercase());
    for c in chars { out.push(c.to_ascii_lowercase()); }
    let allowed = ["C", "N", "O", "S", "P", "F", "Cl", "Br", "I", "H", "B", "Na", "K", "Li", "Mg", "Ca"];
    if allowed.contains(&out.as_str()) { Ok(out) } else { Err(format!("unknown element {out}")) }
}

fn mix(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9e3779b97f4a7c15);
    x = (x ^ (x >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94d049bb133111eb);
    x ^ (x >> 31)
}

pub fn morgan_fingerprint(mol: &Molecule, radius: usize, bits: usize) -> Vec<u64> {
    assert!(bits > 0);
    let mut packed = vec![0u64; (bits + 63) / 64];
    let mut labels: Vec<u64> = mol.atoms.iter().map(|a| mix(bytes_hash(a.as_bytes()))).collect();
    let mut set_bit = |packed: &mut Vec<u64>, label: u64| {
        let idx = (label as usize) % bits;
        packed[idx / 64] |= 1u64 << (idx % 64);
    };
    for &l in &labels { set_bit(&mut packed, l); }
    for _ in 0..radius {
        let mut next = vec![0u64; mol.atoms.len()];
        for i in 0..mol.atoms.len() {
            let mut neigh: Vec<(u8, u64)> = mol.neighbors(i).into_iter().map(|(j, order)| (order, labels[j])).collect();
            neigh.sort_unstable();
            let mut h = labels[i];
            h = mix(h ^ (neigh.len() as u64));
            for (order, l) in neigh { h = mix(h ^ l ^ ((order as u64) << 48)); }
            next[i] = h;
            set_bit(&mut packed, h);
        }
        labels = next;
    }
    packed
}

fn bytes_hash(bytes: &[u8]) -> u64 {
    let mut h = 0xcbf29ce484222325u64;
    for &b in bytes { h ^= b as u64; h = h.wrapping_mul(0x100000001b3); }
    h
}

pub fn fingerprint_popcount(fp: &[u64]) -> u32 { fp.iter().map(|w| w.count_ones()).sum() }
