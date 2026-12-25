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
    regions: Vec<MemoryRegion>,
}

impl GuestMemory {
    pub fn new() -> Self {
        Self {
            regions: Vec::new(),
        }
    }

    /// Maps a zero-initialized guest physical memory region of `size` bytes at `guest_addr`.
    pub fn map_region(&mut self, slot: u32, guest_addr: u64, size: usize) -> Result<(), MemoryError> {
        if size == 0 {
            return Err(MemoryError::ZeroSize);
        }
        let end = guest_addr
            .checked_add(size as u64)
            .ok_or(MemoryError::AddressOverflow)?;

        for r in &self.regions {
            let r_end = r.guest_addr + r.data.len() as u64;
            if guest_addr < r_end && r.guest_addr < end {
                return Err(MemoryError::Overlap);
            }
        }

        self.regions.push(MemoryRegion {
            slot,
            guest_addr,
            data: vec![0; size],
        });
        self.regions.sort_by_key(|r| r.guest_addr);
        Ok(())
    }

    /// Returns the slot ID containing the entire `[gpa, gpa + len)` range, if mapped.
    pub fn find_slot(&self, gpa: u64, len: usize) -> Option<u32> {
        let end = gpa.checked_add(len as u64)?;
        self.regions.iter().find_map(|r| {
            let r_end = r.guest_addr + r.data.len() as u64;
            if gpa >= r.guest_addr && end <= r_end {
                Some(r.slot)
            } else {
                None
            }
        })
    }

    /// Writes `bytes` to guest physical address `gpa`.
    pub fn write(&mut self, gpa: u64, bytes: &[u8]) -> Result<(), MemoryError> {
        let end = gpa
            .checked_add(bytes.len() as u64)
            .ok_or(MemoryError::AddressOverflow)?;
        let region = self
            .regions
            .iter_mut()
            .find(|r| {
                let r_end = r.guest_addr + r.data.len() as u64;
                gpa >= r.guest_addr && end <= r_end
            })
            .ok_or(MemoryError::Unmapped {
                gpa,
                len: bytes.len(),
            })?;
        let offset = (gpa - region.guest_addr) as usize;
        region.data[offset..offset + bytes.len()].copy_from_slice(bytes);
        Ok(())
    }

    /// Reads `buf.len()` bytes from guest physical address `gpa` into `buf`.
    pub fn read(&self, gpa: u64, buf: &mut [u8]) -> Result<(), MemoryError> {
        let end = gpa
            .checked_add(buf.len() as u64)
            .ok_or(MemoryError::AddressOverflow)?;
        let region = self
            .regions
            .iter()
            .find(|r| {
                let r_end = r.guest_addr + r.data.len() as u64;
                gpa >= r.guest_addr && end <= r_end
            })
            .ok_or(MemoryError::Unmapped {
                gpa,
                len: buf.len(),
            })?;
        let offset = (gpa - region.guest_addr) as usize;
        buf.copy_from_slice(&region.data[offset..offset + buf.len()]);
        Ok(())
    }

    /// Total mapped guest physical bytes across all regions.
    pub fn total_bytes(&self) -> usize {
        self.regions.iter().map(|r| r.data.len()).sum()
    }
}
