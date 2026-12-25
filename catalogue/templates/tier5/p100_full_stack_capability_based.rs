//! Project 100: Full-Stack Capability-Based Microkernel OS
//!
//! Pure-`std` unforgeable generational capability token table supporting
//! allocation, rights attenuation (`derive`), authorization checks, and revocation.

/// Bitflags representing access rights granted by a capability.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rights(pub u8);

impl Rights {
    pub const READ: Self = Self(1 << 0);
    pub const WRITE: Self = Self(1 << 1);
    pub const EXEC: Self = Self(1 << 2);
    pub const GRANT: Self = Self(1 << 3);

    /// Combines two rights bitmasks.
    pub fn union(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }

    /// Returns `true` if `self` includes every right bit in `required`.
    pub fn contains(self, required: Self) -> bool {
        (self.0 & required.0) == required.0
    }
}

/// Generational capability handle; stale tokens fail once their slot is revoked.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CapToken {
    pub slot: usize,
    pub generation: u64,
}

/// Errors produced by capability table operations.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CapError {
    InvalidToken,
    InsufficientRights,
    CannotEscalate,
}

/// Kernel capability table mapping live tokens to `(object_id, rights)`.
#[derive(Debug, Default)]
pub struct CapTable {
    // Generational slots.
}

impl CapTable {
    pub fn new() -> Self {
        todo!("initialize empty capability table")
    }

    /// Allocates a new capability referencing `object_id` with `rights`.
    pub fn allocate(&mut self, object_id: u64, rights: Rights) -> CapToken {
        let _ = (object_id, rights);
        todo!("allocate or reuse slot with incremented generation")
    }

    /// Validates `token` against `required` rights and returns its target `object_id`.
    pub fn validate(&self, token: CapToken, required: Rights) -> Result<u64, CapError> {
        let _ = (token, required);
        todo!("verify live slot, matching generation, and required rights")
    }

    /// Derives a new capability from `parent` with attenuated `new_rights`.
    /// Requires `parent` to hold `Rights::GRANT` and forbids escalating rights.
    pub fn derive(&mut self, parent: CapToken, new_rights: Rights) -> Result<CapToken, CapError> {
        let _ = (parent, new_rights);
        todo!("check GRANT, forbid rights not in parent, allocate child token")
    }

    /// Revokes `token`, invalidating it immediately via generation bump.
    pub fn revoke(&mut self, token: CapToken) -> Result<(), CapError> {
        let _ = token;
        todo!("mark slot empty and advance generation")
    }
}
