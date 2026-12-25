//! Project 40: Package Manager & SAT Dependency Resolver
//!
//! Implement SemVer parsing/ordering, constraint matching (`*`, `=`, `>=`, `<`,
//! `^`, `~`, comma-separated AND), and a backtracking dependency resolver that
//! picks the highest compatible version of every package.

use std::collections::BTreeMap;
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Version {
    pub major: u64,
    pub minor: u64,
    pub patch: u64,
}

impl Version {
    pub fn new(major: u64, minor: u64, patch: u64) -> Self {
        Self { major, minor, patch }
    }

    pub fn parse(s: &str) -> Result<Self, String> {
        todo!()
    }
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConstraintClause {
    Any,
    Exact(Version),
    Gte(Version),
    Lt(Version),
    Caret(Version),
    Tilde(Version),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Constraint {
    pub clauses: Vec<ConstraintClause>,
}

impl Constraint {
    pub fn parse(s: &str) -> Result<Self, String> {
        todo!()
    }

    pub fn matches(&self, v: &Version) -> bool {
        todo!()
    }
}

#[derive(Debug, Clone)]
pub struct Package {
    pub name: String,
    pub version: Version,
    pub deps: Vec<(String, Constraint)>,
}

#[derive(Debug, Default)]
pub struct Registry {
    packages: BTreeMap<String, Vec<Package>>,
}

impl Registry {
    pub fn new() -> Self {
        todo!()
    }

    pub fn publish(&mut self, pkg: Package) {
        todo!()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ResolveError {
    MissingPackage(String),
    Unsatisfiable { package: String },
}

/// Resolve all transitive dependencies for `roots` by backtracking,
/// preferring the highest matching version for each package.
pub fn resolve(
    registry: &Registry,
    roots: &[(String, Constraint)],
) -> Result<BTreeMap<String, Version>, ResolveError> {
    todo!()
}
