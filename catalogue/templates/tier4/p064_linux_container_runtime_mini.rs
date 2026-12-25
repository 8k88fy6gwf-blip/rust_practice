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
    let _ = input;
    todo!("parse cgroups v2 memory.max")
}

/// Formats a `MemoryLimit` back into its cgroups v2 string representation.
pub fn format_memory_max(limit: MemoryLimit) -> String {
    let _ = limit;
    todo!("format MemoryLimit")
}

/// Parses a cgroups v2 `memory.events` file (`"key count"` lines) into a map.
pub fn parse_memory_events(input: &str) -> Result<BTreeMap<String, u64>, ParseError> {
    let _ = input;
    todo!("parse key value lines from memory.events")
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
        todo!("return Linux CLONE_NEW* constant")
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
        todo!("OR all namespace clone flags")
    }

    /// Validates basic container safety invariants.
    pub fn validate(&self) -> Result<(), ParseError> {
        todo!("validate hostname, absolute rootfs, and positive memory limit")
    }
}
