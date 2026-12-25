//! Project 101: Formally Verified Microkernel with Machine-Checked Proofs
//!
//! Pure-`std` capability-based memory isolation model and invariant verifier
//! enforcing rights attenuation and non-overlapping cross-domain writes.

/// Unique capability handle inside the kernel capability table.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CapId(pub usize);

/// Access permissions attached to a memory capability.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rights {
    pub read: bool,
    pub write: bool,
    pub grant: bool,
}

impl Rights {
    pub const fn new(read: bool, write: bool, grant: bool) -> Self {
        Self { read, write, grant }
    }

    /// Returns `true` if every right in `self` is also present in `parent`.
    pub fn is_subset_of(self, parent: Rights) -> bool {
        let _ = parent;
        todo!("check rights attenuation")
    }
}

/// Half-open physical address region `[start, end)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Region {
    pub start: u64,
    pub end: u64,
}

impl Region {
    /// Returns `true` if `start < end`.
    pub fn is_valid(self) -> bool {
        todo!("validate non-empty region")
    }

    /// Returns `true` if `self` is completely contained inside `outer`.
    pub fn is_within(self, outer: Region) -> bool {
        let _ = outer;
        todo!("check region containment")
    }

    /// Returns `true` if two half-open regions share at least one byte.
    pub fn overlaps(self, other: Region) -> bool {
        let _ = other;
        todo!("check half-open interval overlap")
    }
}

/// A kernel capability granting `rights` over `region` to `domain`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Capability {
    pub id: CapId,
    pub domain: usize,
    pub region: Region,
    pub rights: Rights,
}

/// Violations detected by capability attenuation or isolation checks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Violation {
    EmptyOrInvertedRegion { cap: CapId },
    InvalidDomain { cap: CapId, domain: usize },
    UnknownParent { parent: CapId },
    MissingGrantRight { parent: CapId },
    PrivilegeEscalation { parent: CapId },
    WritableOverlap { a: CapId, b: CapId },
}

/// Minimal capability table modeling isolated execution domains.
pub struct KernelModel {
    domains: usize,
    caps: Vec<Capability>,
}

impl KernelModel {
    pub fn new(domains: usize) -> Self {
        let _ = domains;
        todo!("initialize empty kernel model")
    }

    /// Inserts a root capability directly (used during boot or negative verification tests).
    pub fn add_cap(&mut self, domain: usize, region: Region, rights: Rights) -> CapId {
        let _ = (domain, region, rights);
        todo!("insert capability and return its id")
    }

    /// Derives an attenuated child capability from `parent`.
    pub fn derive_cap(
        &mut self,
        parent: CapId,
        child_domain: usize,
        sub_region: Region,
        child_rights: Rights,
    ) -> Result<CapId, Violation> {
        let _ = (parent, child_domain, sub_region, child_rights);
        todo!("verify attenuation and insert derived capability")
    }

    /// Returns all registered capabilities.
    pub fn caps(&self) -> &[Capability] {
        todo!("return capability slice")
    }

    /// Checks validity of all capabilities and ensures no two different domains
    /// share overlapping memory where either capability grants write access.
    pub fn verify_isolation(&self) -> Result<(), Vec<Violation>> {
        todo!("verify region validity, domain bounds, and cross-domain write isolation")
    }
}
