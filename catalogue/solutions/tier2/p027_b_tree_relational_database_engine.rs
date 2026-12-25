//! Project 27: B-Tree Relational Database Engine (Mini-SQLite)

#[derive(Debug, Clone)]
pub struct SlottedPage {
    buf: Vec<u8>,
}

const HEADER_LEN: usize = 4;
const SLOT_LEN: usize = 4;

impl SlottedPage {
    pub fn new(page_size: usize) -> Self {
        assert!(page_size >= HEADER_LEN && page_size <= u16::MAX as usize);
        let mut buf = vec![0u8; page_size];
        buf[0..2].copy_from_slice(&0u16.to_le_bytes());
        buf[2..4].copy_from_slice(&(page_size as u16).to_le_bytes());
        Self { buf }
    }

    fn read_u16(&self, off: usize) -> u16 {
        u16::from_le_bytes([self.buf[off], self.buf[off + 1]])
    }

    fn write_u16(&mut self, off: usize, val: u16) {
        self.buf[off..off + 2].copy_from_slice(&val.to_le_bytes());
    }

    pub fn slot_count(&self) -> u16 {
        self.read_u16(0)
    }

    fn free_end(&self) -> usize {
        self.read_u16(2) as usize
    }

    pub fn free_space(&self) -> usize {
        let dir_end = HEADER_LEN + self.slot_count() as usize * SLOT_LEN;
        self.free_end().saturating_sub(dir_end)
    }

    pub fn insert(&mut self, record: &[u8]) -> Option<u16> {
        let needed = SLOT_LEN + record.len();
        if self.free_space() < needed {
            return None;
        }
        let slot = self.slot_count();
        let new_end = self.free_end() - record.len();
        self.buf[new_end..new_end + record.len()].copy_from_slice(record);
        let slot_off = HEADER_LEN + slot as usize * SLOT_LEN;
        self.write_u16(slot_off, new_end as u16);
        self.write_u16(slot_off + 2, record.len() as u16);
        self.write_u16(0, slot + 1);
        self.write_u16(2, new_end as u16);
        Some(slot)
    }

    pub fn get(&self, slot: u16) -> Option<&[u8]> {
        if slot >= self.slot_count() {
            return None;
        }
        let slot_off = HEADER_LEN + slot as usize * SLOT_LEN;
        let off = self.read_u16(slot_off) as usize;
        let len = self.read_u16(slot_off + 2) as usize;
        if len == 0 {
            return None;
        }
        Some(&self.buf[off..off + len])
    }

    pub fn delete(&mut self, slot: u16) -> bool {
        if slot >= self.slot_count() {
            return false;
        }
        let slot_off = HEADER_LEN + slot as usize * SLOT_LEN;
        if self.read_u16(slot_off + 2) == 0 {
            return false;
        }
        self.write_u16(slot_off + 2, 0);
        true
    }

    pub fn as_bytes(&self) -> &[u8] {
        &self.buf
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BPlusLeaf {
    pub order: usize,
    pub keys: Vec<i64>,
    pub values: Vec<String>,
}

impl BPlusLeaf {
    pub fn new(order: usize) -> Self {
        assert!(order >= 2);
        Self {
            order,
            keys: Vec::new(),
            values: Vec::new(),
        }
    }

    pub fn get(&self, key: i64) -> Option<&str> {
        self.keys
            .binary_search(&key)
            .ok()
            .map(|idx| self.values[idx].as_str())
    }

    pub fn insert(&mut self, key: i64, value: String) -> Option<(i64, BPlusLeaf)> {
        match self.keys.binary_search(&key) {
            Ok(idx) => {
                self.values[idx] = value;
                return None;
            }
            Err(idx) => {
                self.keys.insert(idx, key);
                self.values.insert(idx, value);
            }
        }
        if self.keys.len() > self.order {
            let mid = self.keys.len() / 2;
            let right = BPlusLeaf {
                order: self.order,
                keys: self.keys.split_off(mid),
                values: self.values.split_off(mid),
            };
            let sep = right.keys[0];
            Some((sep, right))
        } else {
            None
        }
    }
}
