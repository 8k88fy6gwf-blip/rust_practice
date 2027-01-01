//! Starter for SMILES parsing and Morgan fingerprints.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Molecule { pub atoms: Vec<String>, pub bonds: Vec<(usize, usize, u8)> }
impl Molecule {
    pub fn heavy_atom_formula(&self) -> String { todo!() }
    pub fn bond_order(&self, a: usize, b: usize) -> Option<u8> { todo!() }
    pub fn neighbors(&self, a: usize) -> Vec<(usize, u8)> { todo!() }
}
pub fn parse_smiles(smiles: &str) -> Result<Molecule, String> { todo!() }
pub fn morgan_fingerprint(mol: &Molecule, radius: usize, bits: usize) -> Vec<u64> { todo!() }
pub fn fingerprint_popcount(fp: &[u64]) -> u32 { todo!() }
