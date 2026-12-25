//! Project 94: GPU Compute Fluid & Particle Physics Engine
//!
//! Pure-`std` 3D spatial hash grid cell key computation and 27-neighbor
//! radius query for SPH/MPM particle neighborhoods.

use std::collections::HashMap;

/// Converts a 3D world position into integer grid cell coordinates.
pub fn cell_coords(pos: [f64; 3], cell_size: f64) -> (i32, i32, i32) {
    assert!(cell_size > 0.0, "cell_size must be positive");
    (
        (pos[0] / cell_size).floor() as i32,
        (pos[1] / cell_size).floor() as i32,
        (pos[2] / cell_size).floor() as i32,
    )
}

/// Computes a deterministic hash bucket index in `0..table_size` for a 3D cell coordinate.
pub fn hash_cell(cell: (i32, i32, i32), table_size: usize) -> usize {
    assert!(table_size > 0, "table_size must be > 0");
    let x = cell.0 as u64;
    let y = cell.1 as u64;
    let z = cell.2 as u64;
    let mixed = x
        .wrapping_mul(73_856_093)
        ^ y.wrapping_mul(19_349_663)
        ^ z.wrapping_mul(83_492_791);
    (mixed as usize) % table_size
}

/// Spatial hash grid accelerating particle neighbor queries.
#[derive(Debug)]
pub struct SpatialHashGrid {
    cell_size: f64,
    buckets: HashMap<(i32, i32, i32), Vec<usize>>,
}

impl SpatialHashGrid {
    pub fn new(cell_size: f64) -> Self {
        assert!(cell_size > 0.0, "cell_size must be positive");
        Self {
            cell_size,
            buckets: HashMap::new(),
        }
    }

    /// Inserts all particle positions (indexed `0..positions.len()`) into the grid.
    pub fn rebuild(&mut self, positions: &[[f64; 3]]) {
        self.buckets.clear();
        for (idx, &pos) in positions.iter().enumerate() {
            let key = cell_coords(pos, self.cell_size);
            self.buckets.entry(key).or_default().push(idx);
        }
    }

    /// Returns indices of particles whose cell is within the 3x3x3 neighborhood of `query_pos`.
    pub fn query_neighbors(&self, query_pos: [f64; 3]) -> Vec<usize> {
        let (cx, cy, cz) = cell_coords(query_pos, self.cell_size);
        let mut out = Vec::new();
        for dx in -1..=1 {
            for dy in -1..=1 {
                for dz in -1..=1 {
                    if let Some(list) = self.buckets.get(&(cx + dx, cy + dy, cz + dz)) {
                        out.extend_from_slice(list);
                    }
                }
            }
        }
        out
    }
}
