//! Project 82: Type-1 Hypervisor / Virtual Machine Monitor (VMM)
//!
//! Pure-`std` guest physical memory (GPA) region mapper modeling slot registration,
//! overlap detection, and bounds-checked reads/writes.

/// Errors produced when mapping or accessing guest physical memory.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MemoryError {
    ZeroSize,
    AddressOverflow,
    Overlap,
    Unmapped { gpa: u64, len: usize },
}

/// A contiguous guest physical memory slot backed by host bytes.
#[derive(Debug, Clone)]
pub struct MemoryRegion {
    pub slot: u32,
    pub guest_addr: u64,
    pub data: Vec<u8>,
}

/// Manages non-overlapping guest physical memory regions.
#[derive(Debug, Default)]
pub struct GuestMemory {
    // Sorted or linear list of mapped MemoryRegion slots.
}

impl GuestMemory {
    pub fn new() -> Self {
        todo!("initialize empty guest memory map")
    }

    /// Maps a zero-initialized guest physical memory region of `size` bytes at `guest_addr`.
    pub fn map_region(&mut self, slot: u32, guest_addr: u64, size: usize) -> Result<(), MemoryError> {
        let _ = (slot, guest_addr, size);
        todo!("validate non-zero, no overflow, no overlap, and insert region")
    }

    /// Returns the slot ID containing the entire `[gpa, gpa + len)` range, if mapped.
    pub fn find_slot(&self, gpa: u64, len: usize) -> Option<u32> {
        let _ = (gpa, len);
        todo!("locate region fully containing the address range")
    }

    /// Writes `bytes` to guest physical address `gpa`.
    pub fn write(&mut self, gpa: u64, bytes: &[u8]) -> Result<(), MemoryError> {
        let _ = (gpa, bytes);
        todo!("copy bytes into mapped guest region")
    }

    /// Reads `buf.len()` bytes from guest physical address `gpa` into `buf`.
    pub fn read(&self, gpa: u64, buf: &mut [u8]) -> Result<(), MemoryError> {
        let _ = (gpa, buf);
        todo!("copy bytes out of mapped guest region")
    }

    /// Total mapped guest physical bytes across all regions.
    pub fn total_bytes(&self) -> usize {
        todo!("sum region sizes")
    }
}
