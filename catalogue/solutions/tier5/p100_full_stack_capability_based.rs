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

#[derive(Debug)]
struct Slot {
    generation: u64,
    entry: Option<(u64, Rights)>,
}

/// Kernel capability table mapping live tokens to `(object_id, rights)`.
#[derive(Debug, Default)]
pub struct CapTable {
    slots: Vec<Slot>,
}

impl CapTable {
    pub fn new() -> Self {
        Self { slots: Vec::new() }
    }

    /// Allocates a new capability referencing `object_id` with `rights`.
    pub fn allocate(&mut self, object_id: u64, rights: Rights) -> CapToken {
        if let Some((idx, slot)) = self
            .slots
            .iter_mut()
            .enumerate()
            .find(|(_, s)| s.entry.is_none())
        {
            slot.entry = Some((object_id, rights));
            return CapToken {
                slot: idx,
                generation: slot.generation,
            };
        }
        let idx = self.slots.len();
        self.slots.push(Slot {
            generation: 1,
            entry: Some((object_id, rights)),
        });
        CapToken {
            slot: idx,
            generation: 1,
        }
    }

    fn get_entry(&self, token: CapToken) -> Result<(u64, Rights), CapError> {
        let slot = self.slots.get(token.slot).ok_or(CapError::InvalidToken)?;
        if slot.generation != token.generation {
            return Err(CapError::InvalidToken);
        }
        slot.entry.ok_or(CapError::InvalidToken)
    }

    /// Validates `token` against `required` rights and returns its target `object_id`.
    pub fn validate(&self, token: CapToken, required: Rights) -> Result<u64, CapError> {
        let (object_id, rights) = self.get_entry(token)?;
        if !rights.contains(required) {
            return Err(CapError::InsufficientRights);
        }
        Ok(object_id)
    }

    /// Derives a new capability from `parent` with attenuated `new_rights`.
    /// Requires `parent` to hold `Rights::GRANT` and forbids escalating rights.
    pub fn derive(&mut self, parent: CapToken, new_rights: Rights) -> Result<CapToken, CapError> {
        let (object_id, parent_rights) = self.get_entry(parent)?;
        if !parent_rights.contains(Rights::GRANT) {
            return Err(CapError::InsufficientRights);
        }
        if !parent_rights.contains(new_rights) {
            return Err(CapError::CannotEscalate);
        }
        Ok(self.allocate(object_id, new_rights))
    }

    /// Revokes `token`, invalidating it immediately via generation bump.
    pub fn revoke(&mut self, token: CapToken) -> Result<(), CapError> {
        let slot = self.slots.get_mut(token.slot).ok_or(CapError::InvalidToken)?;
        if slot.generation != token.generation || slot.entry.is_none() {
            return Err(CapError::InvalidToken);
        }
        slot.entry = None;
        slot.generation += 1;
        Ok(())
    }
}
