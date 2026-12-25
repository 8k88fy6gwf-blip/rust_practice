//! Project 80: Distributed File System (Mini-GFS / Ceph)
//!
//! Rack-aware chunk replica placement selector balancing capacity utilization
//! across healthy chunk servers, plus pure-`std` FNV-1a chunk checksum verification.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChunkServer {
    pub id: String,
    pub rack: String,
    pub used_bytes: u64,
    pub capacity_bytes: u64,
    pub healthy: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReplicaPlan {
    pub chunk_id: u64,
    pub primary: String,
    pub replicas: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlacementError {
    ZeroReplicas,
    InsufficientServers { requested: usize, available: usize },
}

/// Selects `replication` healthy servers with sufficient free capacity for `chunk_size`.
/// Prefers placing replicas on distinct racks first, choosing lowest utilization first.
pub fn select_replicas(
    chunk_id: u64,
    chunk_size: u64,
    servers: &[ChunkServer],
    replication: usize,
) -> Result<ReplicaPlan, PlacementError> {
    let _ = (chunk_id, chunk_size, servers, replication);
    todo!("filter eligible servers, prefer distinct racks and lowest utilization")
}

/// Computes a 32-bit FNV-1a checksum over chunk bytes.
pub fn fnv1a_32(data: &[u8]) -> u32 {
    let _ = data;
    todo!("compute FNV-1a 32-bit checksum")
}

/// Verifies chunk integrity against an expected 32-bit FNV-1a checksum.
pub fn verify_chunk_checksum(data: &[u8], expected: u32) -> bool {
    fnv1a_32(data) == expected
}
