//! Project 40: Package Manager & SAT Dependency Resolver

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
        let mut parts = s.trim().split('.');
        let major = parts
            .next()
            .ok_or_else(|| format!("invalid version `{s}`"))?
            .parse::<u64>()
            .map_err(|_| format!("invalid major in `{s}`"))?;
        let minor = parts
            .next()
            .unwrap_or("0")
            .parse::<u64>()
            .map_err(|_| format!("invalid minor in `{s}`"))?;
        let patch = parts
            .next()
            .unwrap_or("0")
            .parse::<u64>()
            .map_err(|_| format!("invalid patch in `{s}`"))?;
        if parts.next().is_some() {
            return Err(format!("too many components in `{s}`"));
        }
        Ok(Self { major, minor, patch })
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
        let mut clauses = Vec::new();
        for part in s.split(',') {
            let p = part.trim();
            if p.is_empty() || p == "*" {
                clauses.push(ConstraintClause::Any);
            } else if let Some(rest) = p.strip_prefix(">=") {
                clauses.push(ConstraintClause::Gte(Version::parse(rest)?));
            } else if let Some(rest) = p.strip_prefix('<') {
                clauses.push(ConstraintClause::Lt(Version::parse(rest)?));
            } else if let Some(rest) = p.strip_prefix('^') {
                clauses.push(ConstraintClause::Caret(Version::parse(rest)?));
            } else if let Some(rest) = p.strip_prefix('~') {
                clauses.push(ConstraintClause::Tilde(Version::parse(rest)?));
            } else if let Some(rest) = p.strip_prefix('=') {
                clauses.push(ConstraintClause::Exact(Version::parse(rest)?));
            } else {
                clauses.push(ConstraintClause::Exact(Version::parse(p)?));
            }
        }
        Ok(Self { clauses })
    }

    pub fn matches(&self, v: &Version) -> bool {
        self.clauses.iter().all(|c| match c {
            ConstraintClause::Any => true,
            ConstraintClause::Exact(t) => v == t,
            ConstraintClause::Gte(t) => v >= t,
            ConstraintClause::Lt(t) => v < t,
            ConstraintClause::Caret(t) => {
                let upper = if t.major > 0 {
                    Version::new(t.major + 1, 0, 0)
                } else if t.minor > 0 {
                    Version::new(0, t.minor + 1, 0)
                } else {
                    Version::new(0, 0, t.patch + 1)
                };
                v >= t && *v < upper
            }
            ConstraintClause::Tilde(t) => {
                let upper = Version::new(t.major, t.minor + 1, 0);
                v >= t && *v < upper
            }
        })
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
        Self::default()
    }

    pub fn publish(&mut self, pkg: Package) {
        let entry = self.packages.entry(pkg.name.clone()).or_default();
        entry.push(pkg);
        entry.sort_by(|a, b| b.version.cmp(&a.version));
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ResolveError {
    MissingPackage(String),
    Unsatisfiable { package: String },
}

fn solve_rec(
    registry: &Registry,
    queue: &[(String, Constraint)],
    chosen: &mut BTreeMap<String, Version>,
) -> Result<(), ResolveError> {
    let Some((name, constraint)) = queue.first() else {
        return Ok(());
    };
    let rest = &queue[1..];

    if let Some(existing) = chosen.get(name) {
        return if constraint.matches(existing) {
            solve_rec(registry, rest, chosen)
        } else {
            Err(ResolveError::Unsatisfiable {
                package: name.clone(),
            })
        };
    }

    let candidates = registry
        .packages
        .get(name)
        .ok_or_else(|| ResolveError::MissingPackage(name.clone()))?;

    for pkg in candidates {
        if !constraint.matches(&pkg.version) {
            continue;
        }
        chosen.insert(name.clone(), pkg.version);
        let mut next_queue = Vec::with_capacity(pkg.deps.len() + rest.len());
        next_queue.extend(pkg.deps.iter().cloned());
        next_queue.extend_from_slice(rest);
        if solve_rec(registry, &next_queue, chosen).is_ok() {
            return Ok(());
        }
        chosen.remove(name);
    }

    Err(ResolveError::Unsatisfiable {
        package: name.clone(),
    })
}

pub fn resolve(
    registry: &Registry,
    roots: &[(String, Constraint)],
) -> Result<BTreeMap<String, Version>, ResolveError> {
    let mut chosen = BTreeMap::new();
    solve_rec(registry, roots, &mut chosen)?;
    Ok(chosen)
}
