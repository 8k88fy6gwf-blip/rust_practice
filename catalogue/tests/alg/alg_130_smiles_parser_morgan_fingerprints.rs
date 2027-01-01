use super::*;

#[test]
fn parses_chains_branches_rings_and_bonds() {
    let ethanol = parse_smiles("CCO").unwrap();
    assert_eq!(ethanol.atoms, vec!["C", "C", "O"]);
    assert_eq!(ethanol.bonds.len(), 2);
    assert_eq!(ethanol.heavy_atom_formula(), "C2O");
    let benzene = parse_smiles("c1ccccc1").unwrap();
    assert_eq!(benzene.atoms.len(), 6);
    assert_eq!(benzene.bonds.len(), 6);
    let acetic = parse_smiles("CC(=O)O").unwrap();
    assert_eq!(acetic.atoms.len(), 4);
    assert_eq!(acetic.bonds.len(), 3);
    assert_eq!(acetic.bond_order(1, 2), Some(2));
    let salt = parse_smiles("[Na+].[Cl-]").unwrap();
    assert_eq!(salt.atoms, vec!["Na", "Cl"]);
}

#[test]
fn rejects_malformed_smiles() {
    assert!(parse_smiles("").is_err());
    assert!(parse_smiles("C(").is_err());
    assert!(parse_smiles("C)").is_err());
    assert!(parse_smiles("C1CC").is_err());
    assert!(parse_smiles("C1CC1C1").is_err());
    assert!(parse_smiles("C=").is_err() || parse_smiles("C=").unwrap().atoms.len() == 1);
    assert!(parse_smiles("Xx").is_err());
}

#[test]
fn morgan_fingerprints_are_invariant_to_atom_order() {
    let a = parse_smiles("CCO").unwrap();
    let b = parse_smiles("OCC").unwrap();
    let fb = parse_smiles("CCC").unwrap();
    assert_eq!(morgan_fingerprint(&a, 2, 256), morgan_fingerprint(&b, 2, 256));
    assert_ne!(morgan_fingerprint(&a, 2, 256), morgan_fingerprint(&fb, 2, 256));
    let fp = morgan_fingerprint(&a, 2, 2048);
    assert_eq!(fp.len(), 32);
    assert!(fingerprint_popcount(&fp) > 0);
    assert_eq!(morgan_fingerprint(&a, 0, 64).len(), 1);
}
