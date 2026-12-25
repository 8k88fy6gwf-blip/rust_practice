//! Project 0.10: Recursive Directory Tree & Disk Usage CLI (mini-tree).
//!
//! Walk a directory recursively, compute file/dir counts and total bytes,
//! format human-readable sizes, and render an ASCII tree.

use std::io;
use std::path::Path;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct TreeSummary {
    pub files: usize,
    pub dirs: usize,
    pub total_bytes: u64,
    pub lines: Vec<String>,
}

/// Format a byte count into a human-readable string (`B`, `KiB`, `MiB`, `GiB`).
pub fn format_bytes(bytes: u64) -> String {
    let _ = bytes;
    todo!()
}

/// Walk `root` recursively (respecting optional `max_depth` relative to `root`)
/// and return summary counts plus indented ASCII tree lines.
pub fn scan_tree(root: &Path, max_depth: Option<usize>) -> io::Result<TreeSummary> {
    let _ = (root, max_depth);
    todo!()
}
