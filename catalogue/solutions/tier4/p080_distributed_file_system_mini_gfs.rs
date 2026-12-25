//! Project 80: Distributed File System (Mini-GFS / Ceph)
//!
//! Rack-aware chunk replica placement selector balancing capacity utilization
//! across healthy chunk servers, plus pure-`std` FNV-1a chunk checksum verification.

use std::collections::BTreeSet;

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

fn utilization_cmp(a: &ChunkServer, b: &ChunkServer) -> std::cmp::Ordering {
    // Compare used_a / cap_a vs used_b / cap_b without floating point.
    let lhs = (a.used_bytes as u128) * (b.capacity_bytes as u128);
    let rhs = (b.used_bytes as u128) * (a.capacity_bytes as u128);
    lhs.cmp(&rhs).then_with(|| a.id.cmp(&b.id))
}

/// Selects `replication` healthy servers with sufficient free capacity for `chunk_size`.
/// Prefers placing replicas on distinct racks first, choosing lowest utilization first.
pub fn select_replicas(
    chunk_id: u64,
    chunk_size: u64,
    servers: &[ChunkServer],
    replication: usize,
) -> Result<ReplicaPlan, PlacementError> {
    if replication == 0 {
        return Err(PlacementError::ZeroReplicas);
    }
    let mut eligible: Vec<&ChunkServer> = servers
        .iter()
        .filter(|s| {
            s.healthy
                && s.capacity_bytes > 0
                && s.used_bytes.checked_add(chunk_size).map_or(false, |u| u <= s.capacity_bytes)
        })
        .collect();

    if eligible.len() < replication {
        return Err(PlacementError::InsufficientServers {
            requested: replication,
            available: eligible.len(),
        });
    }

    eligible.sort_by(|a, b| utilization_cmp(a, b));

    let mut chosen: Vec<String> = Vec::with_capacity(replication);
    let mut used_racks: BTreeSet<&str> = BTreeSet::new();
    let mut leftovers: Vec<&ChunkServer> = Vec::new();

    for srv in eligible {
        if chosen.len() == replication {
            break;
        }
        if used_racks.insert(srv.rack.as_str()) {
            chosen.push(srv.id.clone());
        } else {
            leftovers.push(srv);
        }
    }

    for srv in leftovers {
        if chosen.len() == replication {
            break;
        }
        chosen.push(srv.id.clone());
    }

    let primary = chosen[0].clone();
    Ok(ReplicaPlan {
        chunk_id,
        primary,
        replicas: chosen,
    })
}

/// Computes a 32-bit FNV-1a checksum over chunk bytes.
pub fn fnv1a_32(data: &[u8]) -> u32 {
    let mut hash: u32 = 0x811c_9dc5;
    for &b in data {
        hash ^= b as u32;
        hash = hash.wrapping_mul(0x0100_0193);
    }
    hash
}

/// Verifies chunk integrity against an expected 32-bit FNV-1a checksum.
pub fn verify_chunk_checksum(data: &[u8], expected: u32) -> bool {
    fnv1a_32(data) == expected
}
