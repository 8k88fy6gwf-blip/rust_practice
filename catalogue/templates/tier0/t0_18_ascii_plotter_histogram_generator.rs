//! Project 0.18: ASCII Plotter & Histogram Generator.
//!
//! Render horizontal bar charts, equal-width histograms, and Unicode
//! sparklines into any `impl std::io::Write` sink.

use std::io::{self, Write};

/// Render a horizontal bar chart scaled to `max_width` `#` characters.
pub fn write_bar_chart(
    out: &mut impl Write,
    data: &[(&str, f64)],
    max_width: usize,
) -> io::Result<()> {
    let _ = (out, data, max_width);
    todo!()
}

/// Bucket `values` into `bins` equal-width histogram counts covering `[min, max]`.
pub fn histogram_counts(values: &[f64], bins: usize) -> Vec<usize> {
    let _ = (values, bins);
    todo!()
}

/// Map `values` to Unicode block sparkline characters (`▁`..`█`).
pub fn sparkline(values: &[f64]) -> String {
    let _ = values;
    todo!()
}
