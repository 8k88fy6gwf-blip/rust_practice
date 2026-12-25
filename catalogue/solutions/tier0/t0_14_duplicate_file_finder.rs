//! Project 0.14: Duplicate File Finder — Reference Solution.

use std::collections::HashMap;
use std::fs::{self, File};
use std::io::{self, BufReader, Read};
use std::path::{Path, PathBuf};

pub fn files_equal(a: &Path, b: &Path) -> io::Result<bool> {
    let mut ra = BufReader::new(File::open(a)?);
    let mut rb = BufReader::new(File::open(b)?);
    let mut buf_a = [0u8; 8192];
    let mut buf_b = [0u8; 8192];
    loop {
        let na = ra.read(&mut buf_a)?;
        let nb = rb.read(&mut buf_b)?;
        if na == 0 && nb == 0 {
            return Ok(true);
        }
        if na != nb || buf_a[..na] != buf_b[..nb] {
            return Ok(false);
        }
    }
}

fn collect_by_size(dir: &Path, by_size: &mut HashMap<u64, Vec<PathBuf>>) -> io::Result<()> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        let meta = fs::symlink_metadata(&path)?;
        if meta.is_dir() {
            collect_by_size(&path, by_size)?;
        } else if meta.is_file() {
            by_size.entry(meta.len()).or_default().push(path);
        }
    }
    Ok(())
}

pub fn find_duplicates(root: &Path) -> io::Result<Vec<Vec<PathBuf>>> {
    let mut by_size: HashMap<u64, Vec<PathBuf>> = HashMap::new();
    collect_by_size(root, &mut by_size)?;

    let mut duplicate_groups: Vec<Vec<PathBuf>> = Vec::new();
    for (_size, mut paths) in by_size {
        if paths.len() < 2 {
            continue;
        }
        paths.sort();
        let mut subgroups: Vec<Vec<PathBuf>> = Vec::new();
        for path in paths {
            let mut matched = false;
            for group in &mut subgroups {
                if files_equal(&group[0], &path)? {
                    group.push(path.clone());
                    matched = true;
                    break;
                }
            }
            if !matched {
                subgroups.push(vec![path]);
            }
        }
        for group in subgroups {
            if group.len() >= 2 {
                duplicate_groups.push(group);
            }
        }
    }

    duplicate_groups.sort_by(|a, b| a[0].cmp(&b[0]));
    Ok(duplicate_groups)
}
