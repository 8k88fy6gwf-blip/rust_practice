//! Project 64: Linux Container Runtime (Mini-Docker)
//!
//! Pure-`std` cgroups v2 memory limit/event parser, Linux namespace clone flag
//! builder, and container configuration validator.

use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MemoryLimit {
    Max,
    Bytes(u64),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseError(pub String);

/// Parses a cgroups v2 `memory.max` value (`"max"` or unsigned decimal bytes).
pub fn parse_memory_max(input: &str) -> Result<MemoryLimit, ParseError> {
    let trimmed = input.trim();
    if trimmed == "max" {
        return Ok(MemoryLimit::Max);
    }
    if trimmed.is_empty() || !trimmed.bytes().all(|b| b.is_ascii_digit()) {
        return Err(ParseError(format!("invalid memory.max value: {trimmed:?}")));
    }
    let bytes = trimmed
        .parse::<u64>()
        .map_err(|e| ParseError(format!("memory.max overflow: {e}")))?;
    Ok(MemoryLimit::Bytes(bytes))
}

/// Formats a `MemoryLimit` back into its cgroups v2 string representation.
pub fn format_memory_max(limit: MemoryLimit) -> String {
    match limit {
        MemoryLimit::Max => "max".to_string(),
        MemoryLimit::Bytes(b) => b.to_string(),
    }
}

/// Parses a cgroups v2 `memory.events` file (`"key count"` lines) into a map.
pub fn parse_memory_events(input: &str) -> Result<BTreeMap<String, u64>, ParseError> {
    let mut map = BTreeMap::new();
    for (idx, line) in input.lines().enumerate() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let mut parts = trimmed.split_whitespace();
        let key = parts
            .next()
            .ok_or_else(|| ParseError(format!("line {}: missing key", idx + 1)))?;
        let val_str = parts
            .next()
            .ok_or_else(|| ParseError(format!("line {}: missing value", idx + 1)))?;
        if parts.next().is_some() {
            return Err(ParseError(format!("line {}: unexpected extra token", idx + 1)));
        }
        let val = val_str
            .parse::<u64>()
            .map_err(|e| ParseError(format!("line {}: invalid count: {e}", idx + 1)))?;
        map.insert(key.to_string(), val);
    }
    Ok(map)
}

/// Linux namespace isolation primitives mapped to `clone(2)` flags.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Namespace {
    Mount,
    Uts,
    Ipc,
    User,
    Pid,
    Net,
}

impl Namespace {
    /// Returns the Linux `CLONE_NEW*` bitflag value.
    pub fn clone_flag(self) -> u64 {
        match self {
            Namespace::Mount => 0x0002_0000,
            Namespace::Uts => 0x0400_0000,
            Namespace::Ipc => 0x0800_0000,
            Namespace::User => 0x1000_0000,
            Namespace::Pid => 0x2000_0000,
            Namespace::Net => 0x4000_0000,
        }
    }
}

/// Minimal container isolation specification.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContainerConfig {
    pub hostname: String,
    pub rootfs: String,
    pub memory_limit: MemoryLimit,
    pub namespaces: Vec<Namespace>,
}

impl ContainerConfig {
    /// Computes the combined bitwise-OR `clone(2)` flags.
    pub fn clone_flags(&self) -> u64 {
        self.namespaces
            .iter()
            .fold(0u64, |acc, ns| acc | ns.clone_flag())
    }

    /// Validates basic container safety invariants.
    pub fn validate(&self) -> Result<(), ParseError> {
        if self.hostname.is_empty()
            || self.hostname.len() > 64
            || !self
                .hostname
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-')
        {
            return Err(ParseError("invalid container hostname".into()));
        }
        if !self.rootfs.starts_with('/') || self.rootfs.contains("..") {
            return Err(ParseError("rootfs must be an absolute path without '..'".into()));
        }
        if let MemoryLimit::Bytes(0) = self.memory_limit {
            return Err(ParseError("memory limit cannot be zero bytes".into()));
        }
        Ok(())
    }
}
