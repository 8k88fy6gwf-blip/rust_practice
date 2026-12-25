//! Project 0.10: Recursive Directory Tree & Disk Usage CLI (mini-tree) — Reference Solution.

use std::fs;
use std::io;
use std::path::Path;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct TreeSummary {
    pub files: usize,
    pub dirs: usize,
    pub total_bytes: u64,
    pub lines: Vec<String>,
}

pub fn format_bytes(bytes: u64) -> String {
    const KIB: f64 = 1024.0;
    const MIB: f64 = KIB * 1024.0;
    const GIB: f64 = MIB * 1024.0;
    let b = bytes as f64;
    if bytes < 1024 {
        format!("{bytes} B")
    } else if b < MIB {
        format!("{:.1} KiB", b / KIB)
    } else if b < GIB {
        format!("{:.1} MiB", b / MIB)
    } else {
        format!("{:.1} GiB", b / GIB)
    }
}

fn walk_dir(
    dir: &Path,
    depth: usize,
    max_depth: Option<usize>,
    prefix: &str,
    summary: &mut TreeSummary,
) -> io::Result<()> {
    if let Some(limit) = max_depth {
        if depth >= limit {
            return Ok(());
        }
    }
    let read_dir = match fs::read_dir(dir) {
        Ok(rd) => rd,
        Err(_) => return Ok(()),
    };
    let mut entries: Vec<_> = read_dir.filter_map(Result::ok).collect();
    entries.sort_by_key(|e| e.file_name());

    let count = entries.len();
    for (idx, entry) in entries.into_iter().enumerate() {
        let is_last = idx + 1 == count;
        let branch = if is_last { "└── " } else { "├── " };
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().into_owned();
        let Ok(meta) = fs::symlink_metadata(&path) else {
            continue;
        };

        if meta.is_dir() {
            summary.dirs += 1;
            summary.lines.push(format!("{prefix}{branch}{name}/"));
            let next_prefix = format!("{prefix}{}", if is_last { "    " } else { "│   " });
            walk_dir(&path, depth + 1, max_depth, &next_prefix, summary)?;
        } else {
            let size = meta.len();
            summary.files += 1;
            summary.total_bytes += size;
            summary
                .lines
                .push(format!("{prefix}{branch}{name} ({})", format_bytes(size)));
        }
    }
    Ok(())
}

pub fn scan_tree(root: &Path, max_depth: Option<usize>) -> io::Result<TreeSummary> {
    let mut summary = TreeSummary::default();
    let label = root
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| root.display().to_string());
    summary.lines.push(format!("{label}/"));
    walk_dir(root, 0, max_depth, "", &mut summary)?;
    Ok(summary)
}
