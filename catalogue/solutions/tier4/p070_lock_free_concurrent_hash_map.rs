//! Project 70: Lock-Free Concurrent Hash Map
//!
//! Pure-safe-Rust fixed-capacity open-addressing hash table using atomic CAS
//! loops on keys/values (reserved sentinels: `0` = empty, `u64::MAX` = tombstone).

use std::sync::atomic::{AtomicU64, AtomicU8, AtomicUsize, Ordering};

const EMPTY_KEY: u64 = 0;
const STATE_EMPTY: u8 = 0;
const STATE_LIVE: u8 = 1;
const STATE_DELETED: u8 = 2;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CasError {
    ReservedKey,
    TableFull,
}

struct Slot {
    key: AtomicU64,
    value: AtomicU64,
    state: AtomicU8,
}

fn hash_u64(mut x: u64) -> usize {
    x ^= x >> 30;
    x = x.wrapping_mul(0xbf58_476d_1ce4_e5b9);
    x ^= x >> 27;
    x = x.wrapping_mul(0x94d0_49bb_1331_11eb);
    x ^= x >> 31;
    x as usize
}

/// Lock-free open-addressing `u64 -> u64` hash table backed by atomics.
///
/// Keys remain bound to their claimed slot once inserted, allowing lock-free
/// linear probing without duplicate keys under concurrent writers.
pub struct CasTable {
    slots: Box<[Slot]>,
    mask: usize,
    live: AtomicUsize,
}

impl CasTable {
    /// Creates a table with `capacity` rounded up to a power of two (minimum 4).
    pub fn new(capacity: usize) -> Self {
        let cap = capacity.max(4).next_power_of_two();
        let slots = (0..cap)
            .map(|_| Slot {
                key: AtomicU64::new(EMPTY_KEY),
                value: AtomicU64::new(0),
                state: AtomicU8::new(STATE_EMPTY),
            })
            .collect::<Vec<_>>()
            .into_boxed_slice();
        Self {
            slots,
            mask: cap - 1,
            live: AtomicUsize::new(0),
        }
    }

    pub fn capacity(&self) -> usize {
        self.slots.len()
    }

    /// Inserts or updates `key -> value` using atomic compare-and-exchange.
    pub fn insert(&self, key: u64, value: u64) -> Result<(), CasError> {
        if key == EMPTY_KEY || key == u64::MAX {
            return Err(CasError::ReservedKey);
        }
        let start = hash_u64(key);
        for probe in 0..self.slots.len() {
            let slot = &self.slots[(start + probe) & self.mask];
            let mut cur_key = slot.key.load(Ordering::Acquire);
            if cur_key == EMPTY_KEY {
                match slot.key.compare_exchange(
                    EMPTY_KEY,
                    key,
                    Ordering::AcqRel,
                    Ordering::Acquire,
                ) {
                    Ok(_) => {
                        slot.value.store(value, Ordering::Release);
                        slot.state.store(STATE_LIVE, Ordering::Release);
                        self.live.fetch_add(1, Ordering::Relaxed);
                        return Ok(());
                    }
                    Err(actual) => {
                        cur_key = actual;
                    }
                }
            }
            if cur_key == key {
                slot.value.store(value, Ordering::Release);
                let prev = slot.state.swap(STATE_LIVE, Ordering::AcqRel);
                if prev != STATE_LIVE {
                    self.live.fetch_add(1, Ordering::Relaxed);
                }
                return Ok(());
            }
        }
        Err(CasError::TableFull)
    }

    /// Looks up the current value for `key` without taking any locks.
    pub fn get(&self, key: u64) -> Option<u64> {
        if key == EMPTY_KEY || key == u64::MAX {
            return None;
        }
        let start = hash_u64(key);
        for probe in 0..self.slots.len() {
            let slot = &self.slots[(start + probe) & self.mask];
            let k = slot.key.load(Ordering::Acquire);
            if k == EMPTY_KEY {
                return None;
            }
            if k == key {
                return if slot.state.load(Ordering::Acquire) == STATE_LIVE {
                    Some(slot.value.load(Ordering::Acquire))
                } else {
                    None
                };
            }
        }
        None
    }

    /// Removes `key` by marking its slot deleted. Returns previous value if present.
    pub fn remove(&self, key: u64) -> Option<u64> {
        if key == EMPTY_KEY || key == u64::MAX {
            return None;
        }
        let start = hash_u64(key);
        for probe in 0..self.slots.len() {
            let slot = &self.slots[(start + probe) & self.mask];
            let k = slot.key.load(Ordering::Acquire);
            if k == EMPTY_KEY {
                return None;
            }
            if k == key {
                let prev = slot.state.swap(STATE_DELETED, Ordering::AcqRel);
                return if prev == STATE_LIVE {
                    self.live.fetch_sub(1, Ordering::Relaxed);
                    Some(slot.value.load(Ordering::Acquire))
                } else {
                    None
                };
            }
        }
        None
    }

    /// Approximate count of live entries.
    pub fn len(&self) -> usize {
        self.live.load(Ordering::Relaxed)
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}
