//! Project 68: FUSE Userspace Filesystem
//!
//! Pure-`std` in-memory FUSE-style inode table supporting POSIX-like
//! `lookup`, `mkdir`, `create`, `read`, `write`, `readdir`, `unlink`, and `rmdir`.

use std::collections::{BTreeMap, HashMap};

pub type InodeId = u64;
pub const ROOT_INO: InodeId = 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NodeKind {
    File,
    Dir,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Attr {
    pub ino: InodeId,
    pub kind: NodeKind,
    pub size: usize,
    pub mode: u16,
    pub nlink: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FsError {
    NotFound,
    AlreadyExists,
    NotDir,
    IsDir,
    NotEmpty,
    InvalidName,
}

enum Payload {
    File(Vec<u8>),
    Dir(BTreeMap<String, InodeId>),
}

struct Inode {
    ino: InodeId,
    mode: u16,
    nlink: u32,
    payload: Payload,
}

impl Inode {
    fn attr(&self) -> Attr {
        let (kind, size) = match &self.payload {
            Payload::File(bytes) => (NodeKind::File, bytes.len()),
            Payload::Dir(entries) => (NodeKind::Dir, entries.len()),
        };
        Attr {
            ino: self.ino,
            kind,
            size,
            mode: self.mode,
            nlink: self.nlink,
        }
    }
}

fn validate_name(name: &str) -> Result<(), FsError> {
    if name.is_empty() || name.contains('/') || name == "." || name == ".." {
        Err(FsError::InvalidName)
    } else {
        Ok(())
    }
}

/// In-memory virtual filesystem indexed by inode number.
pub struct InodeFs {
    next_ino: InodeId,
    inodes: HashMap<InodeId, Inode>,
}

impl Default for InodeFs {
    fn default() -> Self {
        Self::new()
    }
}

impl InodeFs {
    pub fn new() -> Self {
        let mut inodes = HashMap::new();
        inodes.insert(
            ROOT_INO,
            Inode {
                ino: ROOT_INO,
                mode: 0o755,
                nlink: 2,
                payload: Payload::Dir(BTreeMap::new()),
            },
        );
        Self {
            next_ino: ROOT_INO + 1,
            inodes,
        }
    }

    pub fn getattr(&self, ino: InodeId) -> Result<Attr, FsError> {
        self.inodes.get(&ino).map(Inode::attr).ok_or(FsError::NotFound)
    }

    pub fn lookup(&self, parent: InodeId, name: &str) -> Result<InodeId, FsError> {
        let dir = self.inodes.get(&parent).ok_or(FsError::NotFound)?;
        match &dir.payload {
            Payload::Dir(entries) => entries.get(name).copied().ok_or(FsError::NotFound),
            Payload::File(_) => Err(FsError::NotDir),
        }
    }

    fn insert_child(
        &mut self,
        parent: InodeId,
        name: &str,
        mode: u16,
        is_dir: bool,
    ) -> Result<InodeId, FsError> {
        validate_name(name)?;
        {
            let dir = self.inodes.get(&parent).ok_or(FsError::NotFound)?;
            match &dir.payload {
                Payload::Dir(entries) => {
                    if entries.contains_key(name) {
                        return Err(FsError::AlreadyExists);
                    }
                }
                Payload::File(_) => return Err(FsError::NotDir),
            }
        }
        let ino = self.next_ino;
        self.next_ino += 1;
        let payload = if is_dir {
            Payload::Dir(BTreeMap::new())
        } else {
            Payload::File(Vec::new())
        };
        let nlink = if is_dir { 2 } else { 1 };
        self.inodes.insert(
            ino,
            Inode {
                ino,
                mode,
                nlink,
                payload,
            },
        );
        let parent_node = self.inodes.get_mut(&parent).ok_or(FsError::NotFound)?;
        if let Payload::Dir(entries) = &mut parent_node.payload {
            entries.insert(name.to_string(), ino);
            if is_dir {
                parent_node.nlink += 1;
            }
        }
        Ok(ino)
    }

    pub fn mkdir(&mut self, parent: InodeId, name: &str, mode: u16) -> Result<InodeId, FsError> {
        self.insert_child(parent, name, mode, true)
    }

    pub fn create(&mut self, parent: InodeId, name: &str, mode: u16) -> Result<InodeId, FsError> {
        self.insert_child(parent, name, mode, false)
    }

    pub fn write(&mut self, ino: InodeId, offset: usize, data: &[u8]) -> Result<usize, FsError> {
        let node = self.inodes.get_mut(&ino).ok_or(FsError::NotFound)?;
        match &mut node.payload {
            Payload::File(bytes) => {
                let end = offset + data.len();
                if end > bytes.len() {
                    bytes.resize(end, 0);
                }
                bytes[offset..end].copy_from_slice(data);
                Ok(data.len())
            }
            Payload::Dir(_) => Err(FsError::IsDir),
        }
    }

    pub fn read(&self, ino: InodeId, offset: usize, size: usize) -> Result<Vec<u8>, FsError> {
        let node = self.inodes.get(&ino).ok_or(FsError::NotFound)?;
        match &node.payload {
            Payload::File(bytes) => {
                if offset >= bytes.len() {
                    return Ok(Vec::new());
                }
                let end = offset.saturating_add(size).min(bytes.len());
                Ok(bytes[offset..end].to_vec())
            }
            Payload::Dir(_) => Err(FsError::IsDir),
        }
    }

    /// Returns sorted `(name, ino, kind)` entries for a directory.
    pub fn readdir(&self, ino: InodeId) -> Result<Vec<(String, InodeId, NodeKind)>, FsError> {
        let dir = self.inodes.get(&ino).ok_or(FsError::NotFound)?;
        match &dir.payload {
            Payload::Dir(entries) => {
                let mut out = Vec::with_capacity(entries.len());
                for (name, &child_ino) in entries {
                    if let Some(child) = self.inodes.get(&child_ino) {
                        out.push((name.clone(), child_ino, child.attr().kind));
                    }
                }
                Ok(out)
            }
            Payload::File(_) => Err(FsError::NotDir),
        }
    }

    pub fn unlink(&mut self, parent: InodeId, name: &str) -> Result<(), FsError> {
        let child_ino = self.lookup(parent, name)?;
        let kind = self.getattr(child_ino)?.kind;
        if kind == NodeKind::Dir {
            return Err(FsError::IsDir);
        }
        if let Some(Inode {
            payload: Payload::Dir(entries),
            ..
        }) = self.inodes.get_mut(&parent)
        {
            entries.remove(name);
        }
        if let Some(node) = self.inodes.get_mut(&child_ino) {
            node.nlink = node.nlink.saturating_sub(1);
            if node.nlink == 0 {
                self.inodes.remove(&child_ino);
            }
        }
        Ok(())
    }

    pub fn rmdir(&mut self, parent: InodeId, name: &str) -> Result<(), FsError> {
        let child_ino = self.lookup(parent, name)?;
        match &self.inodes.get(&child_ino).ok_or(FsError::NotFound)?.payload {
            Payload::File(_) => return Err(FsError::NotDir),
            Payload::Dir(entries) if !entries.is_empty() => return Err(FsError::NotEmpty),
            Payload::Dir(_) => {}
        }
        if let Some(p) = self.inodes.get_mut(&parent) {
            if let Payload::Dir(entries) = &mut p.payload {
                entries.remove(name);
                p.nlink = p.nlink.saturating_sub(1);
            }
        }
        self.inodes.remove(&child_ino);
        Ok(())
    }

    pub fn resolve_path(&self, path: &str) -> Result<InodeId, FsError> {
        if !path.starts_with('/') {
            return Err(FsError::NotFound);
        }
        let mut cur = ROOT_INO;
        for part in path.split('/').filter(|s| !s.is_empty()) {
            cur = self.lookup(cur, part)?;
        }
        Ok(cur)
    }
}
