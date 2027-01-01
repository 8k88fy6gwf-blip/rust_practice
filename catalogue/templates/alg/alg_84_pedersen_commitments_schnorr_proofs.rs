//! Starter for Pedersen commitments and Schnorr signatures.

pub fn pedersen_commit(message: u64, blinding: u64) -> u64 { todo!() }
pub fn pedersen_verify(commitment: u64, message: u64, blinding: u64) -> bool { todo!() }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PublicKey { pub p: u64, pub q: u64, pub g: u64, pub y: u64 }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SchnorrSignature { pub e: u64, pub s: u64 }

pub fn schnorr_keypair(secret: u64) -> (u64, PublicKey) { todo!() }
pub fn schnorr_sign(message: &[u8], secret: u64, pk: &PublicKey) -> SchnorrSignature { todo!() }
pub fn schnorr_verify(message: &[u8], pk: &PublicKey, sig: &SchnorrSignature) -> bool { todo!() }
pub fn verify_commitment_opening(commitment: u64, message: u64, blinding: u64) -> bool { todo!() }
