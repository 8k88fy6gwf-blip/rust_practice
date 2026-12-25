//! Project 0.14: Duplicate File Finder.
//!
//! Group files by byte size first and compare file contents in fixed-size
//! buffered chunks only when sizes collide.

use std::io;
use std::path::{Path, PathBuf};

/// Return true if two files contain identical bytes (comparing via `BufReader`).
pub fn files_equal(a: &Path, b: &Path) -> io::Result<bool> {
    let _ = (a, b);
    todo!()
}

/// Recursively scan `root` and return groups of byte-identical files (each
/// group has length >= 2, sorted by path; groups sorted by first path).
pub fn find_duplicates(root: &Path) -> io::Result<Vec<Vec<PathBuf>>> {
    let _ = root;
    todo!()
}
