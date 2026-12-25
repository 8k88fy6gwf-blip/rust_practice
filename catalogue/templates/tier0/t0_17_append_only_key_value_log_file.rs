//! Project 0.17: Append-Only Key-Value Log File.
//!
//! Persistent key-value store backed by an append-only log file of `SET` and
//! `DEL` records replayed on open, with an explicit `compact()` operation.

use std::collections::HashMap;
use std::io;
use std::path::{Path, PathBuf};

pub struct KvLog {
    path: PathBuf,
    map: HashMap<String, String>,
}

impl KvLog {
    /// Open or create the log file at `path` and replay all existing records.
    pub fn open(path: impl AsRef<Path>) -> io::Result<Self> {
        let _ = path;
        todo!()
    }

    pub fn get(&self, key: &str) -> Option<&str> {
        let _ = key;
        todo!()
    }

    /// Append a `SET` record and update the in-memory index.
    pub fn set(&mut self, key: &str, value: &str) -> io::Result<()> {
        let _ = (key, value);
        todo!()
    }

    /// Append a `DEL` record and remove the key from the in-memory index.
    pub fn remove(&mut self, key: &str) -> io::Result<Option<String>> {
        let _ = key;
        todo!()
    }

    pub fn len(&self) -> usize {
        todo!()
    }

    pub fn is_empty(&self) -> bool {
        todo!()
    }

    /// Rewrite the log file containing only the latest live keys.
    pub fn compact(&mut self) -> io::Result<()> {
        todo!()
    }
}
