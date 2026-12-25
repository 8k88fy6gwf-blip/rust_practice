//! Project 0.19: Multi-Threaded File Line Counter.
//!
//! Distribute file paths across worker threads using `std::thread::spawn` and
//! `std::sync::mpsc`, then aggregate total line, word, and byte counts.

use std::io;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct FileCounts {
    pub lines: usize,
    pub words: usize,
    pub bytes: usize,
}

/// Count lines, words, and bytes in a single file.
pub fn count_file(path: &Path) -> io::Result<FileCounts> {
    let _ = path;
    todo!()
}

/// Count all `paths` in parallel using up to `num_threads` worker threads and
/// return the aggregated total.
pub fn count_files_parallel(paths: &[PathBuf], num_threads: usize) -> io::Result<FileCounts> {
    let _ = (paths, num_threads);
    todo!()
}
