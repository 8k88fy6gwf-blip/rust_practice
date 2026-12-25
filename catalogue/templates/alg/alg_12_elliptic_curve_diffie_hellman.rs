//! ALG-12: Curve25519 Field Arithmetic & X25519 Montgomery Ladder.
//!
//! Pure-`std` arithmetic over the prime field `GF(2^255 - 19)` represented as
//! 16 radix-`2^16` signed limbs, plus the constant-time X25519 scalar
//! multiplication ladder from RFC 7748.

/// Element of `GF(2^255 - 19)` in 16 radix-`2^16` limbs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Fe(pub [i64; 16]);

impl Fe {
    pub const ZERO: Self = Self([0; 16]);
    pub const ONE: Self = Self([1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);

    /// Decode a 32-byte little-endian integer into a field element (clearing
    /// bit 255 as required by RFC 7748).
    pub fn from_bytes(bytes: &[u8; 32]) -> Self {
        let _ = bytes;
        todo!()
    }

    /// Encode a field element as its canonical 32-byte little-endian value in
    /// `[0, 2^255 - 19)`.
    pub fn to_bytes(&self) -> [u8; 32] {
        let _ = self;
        todo!()
    }

    /// Field addition mod `2^255 - 19`.
    pub fn add(self, rhs: Self) -> Self {
        let _ = rhs;
        todo!()
    }

    /// Field subtraction mod `2^255 - 19`.
    pub fn sub(self, rhs: Self) -> Self {
        let _ = rhs;
        todo!()
    }

    /// Field multiplication mod `2^255 - 19`.
    pub fn mul(self, rhs: Self) -> Self {
        let _ = rhs;
        todo!()
    }

    /// Field squaring mod `2^255 - 19`.
    pub fn sq(self) -> Self {
        let _ = self;
        todo!()
    }

    /// Multiplicative inverse in `GF(2^255 - 19)` via Fermat's theorem
    /// `a^(p - 2) mod p`.
    pub fn inv(self) -> Self {
        let _ = self;
        todo!()
    }
}

/// Compute RFC 7748 X25519 scalar multiplication `scalar * u_coord` on
/// Curve25519 using a constant-time Montgomery ladder.
pub fn x25519(scalar: &[u8; 32], u_coord: &[u8; 32]) -> [u8; 32] {
    let _ = (scalar, u_coord);
    todo!()
}
