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
        (!self.read || parent.read)
            && (!self.write || parent.write)
            && (!self.grant || parent.grant)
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
        self.start < self.end
    }

    /// Returns `true` if `self` is completely contained inside `outer`.
    pub fn is_within(self, outer: Region) -> bool {
        self.is_valid() && outer.is_valid() && self.start >= outer.start && self.end <= outer.end
    }

    /// Returns `true` if two half-open regions share at least one byte.
    pub fn overlaps(self, other: Region) -> bool {
        self.is_valid() && other.is_valid() && self.start < other.end && other.start < self.end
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
        Self {
            domains,
            caps: Vec::new(),
        }
    }

    /// Inserts a root capability directly (used during boot or negative verification tests).
    pub fn add_cap(&mut self, domain: usize, region: Region, rights: Rights) -> CapId {
        let id = CapId(self.caps.len());
        self.caps.push(Capability {
            id,
            domain,
            region,
            rights,
        });
        id
    }

    /// Derives an attenuated child capability from `parent`.
    pub fn derive_cap(
        &mut self,
        parent: CapId,
        child_domain: usize,
        sub_region: Region,
        child_rights: Rights,
    ) -> Result<CapId, Violation> {
        let Some(&p) = self.caps.get(parent.0) else {
            return Err(Violation::UnknownParent { parent });
        };
        if !p.rights.grant {
            return Err(Violation::MissingGrantRight { parent });
        }
        if child_domain >= self.domains {
            return Err(Violation::InvalidDomain {
                cap: CapId(self.caps.len()),
                domain: child_domain,
            });
        }
        if !sub_region.is_valid() {
            return Err(Violation::EmptyOrInvertedRegion {
                cap: CapId(self.caps.len()),
            });
        }
        if !sub_region.is_within(p.region) || !child_rights.is_subset_of(p.rights) {
            return Err(Violation::PrivilegeEscalation { parent });
        }
        Ok(self.add_cap(child_domain, sub_region, child_rights))
    }

    /// Returns all registered capabilities.
    pub fn caps(&self) -> &[Capability] {
        &self.caps
    }

    /// Checks validity of all capabilities and ensures no two different domains
    /// share overlapping memory where either capability grants write access.
    pub fn verify_isolation(&self) -> Result<(), Vec<Violation>> {
        let mut violations = Vec::new();
        for cap in &self.caps {
            if !cap.region.is_valid() {
                violations.push(Violation::EmptyOrInvertedRegion { cap: cap.id });
            }
            if cap.domain >= self.domains {
                violations.push(Violation::InvalidDomain {
                    cap: cap.id,
                    domain: cap.domain,
                });
            }
        }
        for i in 0..self.caps.len() {
            for j in (i + 1)..self.caps.len() {
                let a = self.caps[i];
                let b = self.caps[j];
                if a.domain != b.domain
                    && (a.rights.write || b.rights.write)
                    && a.region.overlaps(b.region)
                {
                    violations.push(Violation::WritableOverlap { a: a.id, b: b.id });
                }
            }
        }
        if violations.is_empty() {
            Ok(())
        } else {
            Err(violations)
        }
    }
}
