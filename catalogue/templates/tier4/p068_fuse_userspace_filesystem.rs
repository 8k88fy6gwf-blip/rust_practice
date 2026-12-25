//! Project 68: FUSE Userspace Filesystem
//!
//! Pure-`std` in-memory FUSE-style inode table supporting POSIX-like
//! `lookup`, `mkdir`, `create`, `read`, `write`, `readdir`, `unlink`, and `rmdir`.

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

/// In-memory virtual filesystem indexed by inode number.
pub struct InodeFs {
    // Internal inode map and next_ino counter.
}

impl Default for InodeFs {
    fn default() -> Self {
        Self::new()
    }
}

impl InodeFs {
    pub fn new() -> Self {
        todo!("initialize filesystem with ROOT_INO directory")
    }

    pub fn getattr(&self, ino: InodeId) -> Result<Attr, FsError> {
        let _ = ino;
        todo!("return node attributes")
    }

    pub fn lookup(&self, parent: InodeId, name: &str) -> Result<InodeId, FsError> {
        let _ = (parent, name);
        todo!("look up child entry in directory")
    }

    pub fn mkdir(&mut self, parent: InodeId, name: &str, mode: u16) -> Result<InodeId, FsError> {
        let _ = (parent, name, mode);
        todo!("create subdirectory under parent")
    }

    pub fn create(&mut self, parent: InodeId, name: &str, mode: u16) -> Result<InodeId, FsError> {
        let _ = (parent, name, mode);
        todo!("create regular file under parent")
    }

    pub fn write(&mut self, ino: InodeId, offset: usize, data: &[u8]) -> Result<usize, FsError> {
        let _ = (ino, offset, data);
        todo!("write bytes at offset, zero-extending if needed")
    }

    pub fn read(&self, ino: InodeId, offset: usize, size: usize) -> Result<Vec<u8>, FsError> {
        let _ = (ino, offset, size);
        todo!("read up to size bytes starting at offset")
    }

    /// Returns sorted `(name, ino, kind)` entries for a directory.
    pub fn readdir(&self, ino: InodeId) -> Result<Vec<(String, InodeId, NodeKind)>, FsError> {
        let _ = ino;
        todo!("list directory entries sorted by name")
    }

    pub fn unlink(&mut self, parent: InodeId, name: &str) -> Result<(), FsError> {
        let _ = (parent, name);
        todo!("remove regular file entry and drop unreferenced inode")
    }

    pub fn rmdir(&mut self, parent: InodeId, name: &str) -> Result<(), FsError> {
        let _ = (parent, name);
        todo!("remove empty directory entry")
    }

    pub fn resolve_path(&self, path: &str) -> Result<InodeId, FsError> {
        let _ = path;
        todo!("walk absolute path components from ROOT_INO")
    }
}
