//! Project 94: GPU Compute Fluid & Particle Physics Engine
//!
//! Pure-`std` 3D spatial hash grid cell key computation and 27-neighbor
//! radius query for SPH/MPM particle neighborhoods.

/// Converts a 3D world position into integer grid cell coordinates.
pub fn cell_coords(pos: [f64; 3], cell_size: f64) -> (i32, i32, i32) {
    let _ = (pos, cell_size);
    todo!("floor(pos / cell_size) along each axis")
}

/// Computes a deterministic hash bucket index in `0..table_size` for a 3D cell coordinate.
pub fn hash_cell(cell: (i32, i32, i32), table_size: usize) -> usize {
    let _ = (cell, table_size);
    todo!("mix integer coordinates with large primes modulo table_size")
}

/// Spatial hash grid accelerating particle neighbor queries.
#[derive(Debug)]
pub struct SpatialHashGrid {
    // cell_size and buckets mapping cell coords -> particle indices.
}

impl SpatialHashGrid {
    pub fn new(cell_size: f64) -> Self {
        let _ = cell_size;
        todo!("initialize spatial hash grid")
    }

    /// Inserts all particle positions (indexed `0..positions.len()`) into the grid.
    pub fn rebuild(&mut self, positions: &[[f64; 3]]) {
        let _ = positions;
        todo!("clear and re-bucket all particles")
    }

    /// Returns indices of particles whose cell is within the 3x3x3 neighborhood of `query_pos`.
    pub fn query_neighbors(&self, query_pos: [f64; 3]) -> Vec<usize> {
        let _ = query_pos;
        todo!("collect particle indices from all 27 neighboring cells")
    }
}
