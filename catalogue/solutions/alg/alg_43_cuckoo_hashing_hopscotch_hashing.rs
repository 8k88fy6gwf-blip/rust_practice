//! Cuckoo hashing (two tables / single table with two hash functions, eviction
//! chains and rehash) and Hopscotch hashing (probe-displacement neighborhoods).

fn mix(mut x: u64) -> u64 {
    x = (x ^ (x >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94d049bb133111eb);
    x ^ (x >> 31)
}

#[derive(Debug, Clone)]
pub struct CuckooMap {
    slots: Vec<Option<(u64, u64)>>,
    size: usize,
    mask: usize,
}

impl CuckooMap {
    pub fn new(capacity: usize) -> Self {
        let cap = capacity.next_power_of_two().max(4);
        Self { slots: vec![None; cap], size: 0, mask: cap - 1 }
    }
    pub fn len(&self) -> usize { self.size }
    pub fn is_empty(&self) -> bool { self.size == 0 }
    fn h1(&self, k: u64) -> usize { (mix(k) as usize) & self.mask }
    fn h2(&self, k: u64) -> usize { (mix(k ^ 0xd6e8feb86659fd93) as usize) & self.mask }

    pub fn get(&self, key: u64) -> Option<u64> {
        let a = self.h1(key);
        let b = self.h2(key);
        if let Some((k, v)) = self.slots[a] { if k == key { return Some(v); } }
        if let Some((k, v)) = self.slots[b] { if k == key { return Some(v); } }
        None
    }

    fn place(&mut self, mut entry: (u64, u64)) -> Result<(), (u64, u64)> {
        for step in 0..256usize {
            let a = self.h1(entry.0);
            let b = self.h2(entry.0);
            if self.slots[a].is_none() { self.slots[a] = Some(entry); self.size += 1; return Ok(()); }
            if self.slots[b].is_none() { self.slots[b] = Some(entry); self.size += 1; return Ok(()); }
            let slot = if step % 2 == 0 { a } else { b };
            let displaced = self.slots[slot].unwrap();
            self.slots[slot] = Some(entry);
            entry = displaced;
        }
        Err(entry)
    }

    pub fn insert(&mut self, key: u64, value: u64) -> Option<u64> {
        if self.get(key).is_some() {
            let a = self.h1(key);
            if matches!(self.slots[a], Some((k, _)) if k == key) {
                let old = self.slots[a].as_ref().unwrap().1;
                self.slots[a] = Some((key, value));
                return Some(old);
            }
            let b = self.h2(key);
            let old = self.slots[b].as_ref().unwrap().1;
            self.slots[b] = Some((key, value));
            return Some(old);
        }
        if (self.size + 1) * 2 > self.slots.len() { self.rehash(); }
        let mut pending = (key, value);
        loop {
            match self.place(pending) {
                Ok(()) => return None,
                Err(spilled) => {
                    self.rehash();
                    pending = spilled;
                }
            }
        }
    }

    fn rehash(&mut self) {
        let cap = (self.slots.len() * 2).max(8);
        let old = std::mem::replace(&mut self.slots, vec![None; cap]);
        self.mask = cap - 1;
        self.size = 0;
        for (k, v) in old.into_iter().flatten() {
            if self.place((k, v)).is_err() {
                let saved = self.slots.clone();
                self.slots = vec![None; cap * 2];
                self.mask = self.slots.len() - 1;
                self.size = 0;
                for e in saved.into_iter().flatten() { let _ = self.place(e); }
                let _ = self.place((k, v));
            }
        }
    }

    pub fn remove(&mut self, key: u64) -> Option<u64> {
        for slot in [self.h1(key), self.h2(key)] {
            if matches!(self.slots[slot], Some((k, _)) if k == key) {
                self.size -= 1;
                return self.slots[slot].take().map(|(_, v)| v);
            }
        }
        None
    }

    pub fn capacity(&self) -> usize { self.slots.len() }
}

#[derive(Debug, Clone)]
pub struct HopscotchMap {
    slots: Vec<Option<(u64, u64, usize)>>,
    size: usize,
    mask: usize,
}

impl HopscotchMap {
    pub const NEIGHBORHOOD: usize = 32;
    pub fn new(capacity: usize) -> Self {
        let cap = capacity.next_power_of_two().max(64);
        Self { slots: vec![None; cap], size: 0, mask: cap - 1 }
    }
    pub fn len(&self) -> usize { self.size }
    fn home(&self, key: u64) -> usize { (mix(key) as usize) & self.mask }
    fn dist(&self, home: usize, pos: usize) -> usize { (pos.wrapping_sub(home)) & self.mask }

    pub fn get(&self, key: u64) -> Option<u64> {
        let home = self.home(key);
        for off in 0..Self::NEIGHBORHOOD {
            let pos = (home + off) & self.mask;
            if let Some((k, v, d)) = self.slots[pos] {
                if d == off && k == key { return Some(v); }
            }
        }
        None
    }

    pub fn insert(&mut self, key: u64, value: u64) -> Option<u64> {
        let home = self.home(key);
        for off in 0..Self::NEIGHBORHOOD {
            let pos = (home + off) & self.mask;
            if let Some((k, ref mut v, d)) = self.slots[pos] {
                if d == off && k == key {
                    let old = *v; *v = value; return Some(old);
                }
            }
        }
        if (self.size + 1) * 10 > self.slots.len() * 7 { self.grow(); }
        self.insert_into(key, value);
        None
    }

    fn insert_into(&mut self, key: u64, value: u64) {
        let home = self.home(key);
        let mut free = None;
        for off in 0..Self::NEIGHBORHOOD {
            let pos = (home + off) & self.mask;
            if self.slots[pos].is_none() { free = Some(pos); break; }
        }
        let mut free = match free {
            Some(p) => p,
            None => { self.grow(); return self.insert_into(key, value); }
        };
        let mut off = self.dist(home, free);
        while off >= Self::NEIGHBORHOOD {
            let mut moved = false;
            for cand_off in (0..Self::NEIGHBORHOOD).rev() {
                let cand = (free.wrapping_sub(cand_off)) & self.mask;
                if let Some((k, v, d)) = self.slots[cand] {
                    let target_off = self.dist(home_of(&self.mask, k), free);
                    if d < cand_off && target_off < Self::NEIGHBORHOOD {
                        self.slots[free] = Some((k, v, target_off));
                        self.slots[cand] = None;
                        free = cand;
                        off = self.dist(home, free);
                        moved = true;
                        break;
                    }
                }
            }
            if !moved { self.grow(); return self.insert_into(key, value); }
        }
        self.slots[free] = Some((key, value, self.dist(home, free)));
        self.size += 1;
    }

    fn grow(&mut self) {
        let cap = self.slots.len() * 2;
        let old = std::mem::replace(&mut self.slots, vec![None; cap]);
        self.mask = cap - 1;
        self.size = 0;
        for slot in old.into_iter().flatten() { self.insert_into(slot.0, slot.1); }
    }

    pub fn remove(&mut self, key: u64) -> Option<u64> {
        let home = self.home(key);
        for off in 0..Self::NEIGHBORHOOD {
            let pos = (home + off) & self.mask;
            if matches!(self.slots[pos], Some((k, _, d)) if k == key && d == off) {
                self.size -= 1;
                return self.slots[pos].take().map(|(_, v, _)| v);
            }
        }
        None
    }
}

fn home_of(mask: &usize, key: u64) -> usize { (mix(key) as usize) & *mask }
