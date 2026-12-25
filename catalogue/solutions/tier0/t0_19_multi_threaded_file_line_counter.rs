//! Project 0.19: Multi-Threaded File Line Counter — Reference Solution.

use std::fs::File;
use std::io::{self, BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::thread;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct FileCounts {
    pub lines: usize,
    pub words: usize,
    pub bytes: usize,
}

pub fn count_file(path: &Path) -> io::Result<FileCounts> {
    let file = File::open(path)?;
    let mut reader = BufReader::new(file);
    let mut line = String::new();
    let mut counts = FileCounts::default();

    loop {
        line.clear();
        let n = reader.read_line(&mut line)?;
        if n == 0 {
            break;
        }
        counts.lines += 1;
        counts.words += line.split_whitespace().count();
        counts.bytes += n;
    }
    Ok(counts)
}

pub fn count_files_parallel(paths: &[PathBuf], num_threads: usize) -> io::Result<FileCounts> {
    if paths.is_empty() {
        return Ok(FileCounts::default());
    }
    let workers = num_threads.max(1).min(paths.len());
    let chunk_size = (paths.len() + workers - 1) / workers;
    let (tx, rx) = mpsc::channel();
    let mut handles = Vec::with_capacity(workers);

    for chunk in paths.chunks(chunk_size) {
        let owned_chunk: Vec<PathBuf> = chunk.to_vec();
        let tx = tx.clone();
        handles.push(thread::spawn(move || {
            let mut local = FileCounts::default();
            for path in owned_chunk {
                match count_file(&path) {
                    Ok(c) => {
                        local.lines += c.lines;
                        local.words += c.words;
                        local.bytes += c.bytes;
                    }
                    Err(e) => {
                        let _ = tx.send(Err(e));
                        return;
                    }
                }
            }
            let _ = tx.send(Ok(local));
        }));
    }
    drop(tx);

    let mut total = FileCounts::default();
    let mut first_err: Option<io::Error> = None;
    for msg in rx {
        match msg {
            Ok(c) => {
                total.lines += c.lines;
                total.words += c.words;
                total.bytes += c.bytes;
            }
            Err(e) => {
                if first_err.is_none() {
                    first_err = Some(e);
                }
            }
        }
    }

    for h in handles {
        let _ = h.join();
    }

    match first_err {
        Some(e) => Err(e),
        None => Ok(total),
    }
}
