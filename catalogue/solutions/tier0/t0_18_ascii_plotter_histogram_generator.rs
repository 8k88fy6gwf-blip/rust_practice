//! Project 0.18: ASCII Plotter & Histogram Generator — Reference Solution.

use std::io::{self, Write};

pub fn write_bar_chart(
    out: &mut impl Write,
    data: &[(&str, f64)],
    max_width: usize,
) -> io::Result<()> {
    if data.is_empty() {
        return Ok(());
    }
    let label_width = data.iter().map(|(l, _)| l.len()).max().unwrap_or(0);
    let max_val = data
        .iter()
        .map(|(_, v)| v.max(0.0))
        .fold(0.0_f64, |a, b| if a.total_cmp(&b).is_gt() { a } else { b });

    for &(label, val) in data {
        let clamped = val.max(0.0);
        let bar_len = if max_val == 0.0 || max_width == 0 {
            0
        } else {
            ((clamped / max_val) * max_width as f64).round() as usize
        };
        let bar = "#".repeat(bar_len);
        writeln!(out, "{label:<label_width$} | {bar} ({val:.1})")?;
    }
    Ok(())
}

pub fn histogram_counts(values: &[f64], bins: usize) -> Vec<usize> {
    if values.is_empty() || bins == 0 {
        return Vec::new();
    }
    let min_v = values.iter().copied().min_by(f64::total_cmp).unwrap();
    let max_v = values.iter().copied().max_by(f64::total_cmp).unwrap();
    let mut counts = vec![0usize; bins];
    let span = max_v - min_v;
    if span == 0.0 {
        counts[0] = values.len();
        return counts;
    }
    for &v in values {
        let ratio = (v - min_v) / span;
        let mut idx = (ratio * bins as f64) as usize;
        if idx >= bins {
            idx = bins - 1;
        }
        counts[idx] += 1;
    }
    counts
}

pub fn sparkline(values: &[f64]) -> String {
    const TICKS: [char; 8] = ['▁', '▂', '▃', '▄', '▅', '▆', '▇', '█'];
    if values.is_empty() {
        return String::new();
    }
    let min_v = values.iter().copied().min_by(f64::total_cmp).unwrap();
    let max_v = values.iter().copied().max_by(f64::total_cmp).unwrap();
    let span = max_v - min_v;
    values
        .iter()
        .map(|&v| {
            if span == 0.0 {
                TICKS[0]
            } else {
                let norm = (v - min_v) / span;
                let idx = (norm * (TICKS.len() - 1) as f64).round() as usize;
                TICKS[idx.min(TICKS.len() - 1)]
            }
        })
        .collect()
}
