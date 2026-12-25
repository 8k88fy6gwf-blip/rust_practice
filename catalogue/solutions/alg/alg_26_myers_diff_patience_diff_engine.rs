//! ALG-26: Myers Diff & Patience Diff Engine.
//!
//! Pure-`std` implementation of Eugene Myers' `O(ND)` shortest edit script
//! algorithm over generic slices.

/// A single edit operation transforming sequence `a` into sequence `b`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Edit<T> {
    Equal(T),
    Delete(T),
    Insert(T),
}

/// Compute a shortest edit script transforming `a` into `b` using Myers'
/// greedy diagonal search (`O(ND)` time).
pub fn myers_diff<'a, T: Eq>(a: &'a [T], b: &'a [T]) -> Vec<Edit<&'a T>> {
    let n = a.len();
    let m = b.len();
    let max = n + m;
    if max == 0 {
        return Vec::new();
    }

    let offset = max as isize;
    let mut v = vec![0isize; 2 * max + 1];
    let mut trace: Vec<Vec<isize>> = Vec::new();

    'outer: for d in 0..=max as isize {
        trace.push(v.clone());
        let mut k = -d;
        while k <= d {
            let idx = (k + offset) as usize;
            let mut x = if k == -d || (k != d && v[idx - 1] < v[idx + 1]) {
                v[idx + 1]
            } else {
                v[idx - 1] + 1
            };
            let mut y = x - k;
            while (x as usize) < n && (y as usize) < m && a[x as usize] == b[y as usize] {
                x += 1;
                y += 1;
            }
            v[idx] = x;
            if x as usize >= n && y as usize >= m {
                break 'outer;
            }
            k += 2;
        }
    }

    // Backtrack through saved V-arrays to recover the edit script.
    let mut edits = Vec::new();
    let mut x = n as isize;
    let mut y = m as isize;

    for (d, prev_v) in trace.iter().enumerate().rev() {
        let d = d as isize;
        let k = x - y;
        let idx = (k + offset) as usize;
        let prev_k = if d == 0 {
            0
        } else if k == -d || (k != d && prev_v[idx - 1] < prev_v[idx + 1]) {
            k + 1
        } else {
            k - 1
        };
        let prev_x = if d == 0 {
            0
        } else {
            prev_v[(prev_k + offset) as usize]
        };
        let prev_y = prev_x - prev_k;

        while x > prev_x && y > prev_y {
            x -= 1;
            y -= 1;
            edits.push(Edit::Equal(&a[x as usize]));
        }
        if d > 0 {
            if x == prev_x {
                y -= 1;
                edits.push(Edit::Insert(&b[y as usize]));
            } else {
                x -= 1;
                edits.push(Edit::Delete(&a[x as usize]));
            }
        }
    }

    edits.reverse();
    edits
}

/// Return the minimum edit distance (number of insertions + deletions) between
/// `a` and `b`.
pub fn edit_distance<T: Eq>(a: &[T], b: &[T]) -> usize {
    myers_diff(a, b)
        .iter()
        .filter(|e| !matches!(e, Edit::Equal(_)))
        .count()
}

/// Reconstruct the target sequence from an edit script produced by `myers_diff`.
pub fn apply_diff<T: Clone>(script: &[Edit<&T>]) -> Vec<T> {
    let mut out = Vec::new();
    for edit in script {
        match edit {
            Edit::Equal(v) | Edit::Insert(v) => out.push((*v).clone()),
            Edit::Delete(_) => {}
        }
    }
    out
}

/// Compute a line-by-line Myers diff over two strings.
pub fn diff_lines<'a>(old: &'a str, new: &'a str) -> Vec<Edit<&'a str>> {
    let a: Vec<&'a str> = old.lines().collect();
    let b: Vec<&'a str> = new.lines().collect();
    myers_diff(&a, &b)
        .into_iter()
        .map(|e| match e {
            Edit::Equal(s) => Edit::Equal(*s),
            Edit::Delete(s) => Edit::Delete(*s),
            Edit::Insert(s) => Edit::Insert(*s),
        })
        .collect()
}
