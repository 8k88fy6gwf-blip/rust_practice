//! Project 20 — Knuth-Plass Line Breaker & Minimal PDF Writer — Reference Solution

/// Breaks `words` into lines of at most `max_width` characters, minimizing the
/// sum of `(max_width - line_len)^3` across all non-final lines.
pub fn knuth_plass_wrap(words: &[&str], max_width: usize) -> Vec<String> {
    let n = words.len();
    if n == 0 {
        return Vec::new();
    }
    let lengths: Vec<usize> = words.iter().map(|w| w.chars().count()).collect();
    let mut dp = vec![u128::MAX; n + 1];
    let mut next_break = vec![n; n];
    dp[n] = 0;

    for i in (0..n).rev() {
        let mut line_len = 0usize;
        for j in i..n {
            if j == i {
                line_len = lengths[j];
            } else {
                line_len += 1 + lengths[j];
            }

            if j > i && line_len > max_width {
                break;
            }

            let badness = if j == n - 1 {
                0u128
            } else if line_len > max_width {
                // Single oversized word forced onto its own line.
                1u128 << 60
            } else {
                let slack = (max_width - line_len) as u128;
                slack * slack * slack
            };

            let cost = badness.saturating_add(dp[j + 1]);
            if cost <= dp[i] {
                dp[i] = cost;
                next_break[i] = j + 1;
            }
        }
    }

    let mut lines = Vec::new();
    let mut i = 0;
    while i < n {
        let end = next_break[i];
        lines.push(words[i..end].join(" "));
        i = end;
    }
    lines
}

fn escape_pdf_text(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '(' => out.push_str("\\("),
            ')' => out.push_str("\\)"),
            c => out.push(c),
        }
    }
    out
}

/// Emits a minimal valid single-page PDF 1.4 containing `lines` in Helvetica
/// with accurate 10-digit byte offsets in the `xref` table.
pub fn build_minimal_pdf(lines: &[String]) -> Vec<u8> {
    let mut stream = String::from("BT\n/F1 12 Tf\n72 720 Td\n14 TL\n");
    for (idx, line) in lines.iter().enumerate() {
        if idx > 0 {
            stream.push_str("T*\n");
        }
        stream.push_str(&format!("({}) Tj\n", escape_pdf_text(line)));
    }
    stream.push_str("ET\n");

    let objects = [
        "1 0 obj\n<< /Type /Catalog /Pages 2 0 R >>\nendobj\n".to_string(),
        "2 0 obj\n<< /Type /Pages /Kids [3 0 R] /Count 1 >>\nendobj\n".to_string(),
        "3 0 obj\n<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Resources << /Font << /F1 4 0 R >> >> /Contents 5 0 R >>\nendobj\n".to_string(),
        "4 0 obj\n<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>\nendobj\n".to_string(),
        format!(
            "5 0 obj\n<< /Length {} >>\nstream\n{stream}endstream\nendobj\n",
            stream.len()
        ),
    ];

    let mut out = Vec::from(b"%PDF-1.4\n".as_slice());
    let mut offsets = vec![0usize];
    for obj in &objects {
        offsets.push(out.len());
        out.extend_from_slice(obj.as_bytes());
    }

    let xref_offset = out.len();
    out.extend_from_slice(format!("xref\n0 {}\n", offsets.len()).as_bytes());
    out.extend_from_slice(b"0000000000 65535 f \n");
    for &off in &offsets[1..] {
        out.extend_from_slice(format!("{off:010} 00000 n \n").as_bytes());
    }
    out.extend_from_slice(
        format!(
            "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref_offset}\n%%EOF\n",
            offsets.len()
        )
        .as_bytes(),
    );
    out
}
