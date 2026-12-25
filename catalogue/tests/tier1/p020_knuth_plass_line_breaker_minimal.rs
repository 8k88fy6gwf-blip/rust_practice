#[test]
fn dp_beats_greedy_on_classic_paragraph() {
    // Greedy gives: ["aaa bb cc", "ddddd"] -> slack^3 = 1^3 = 1
    // Actually let's use width 12 where greedy gives bad balance:
    // ["a", "b", "c", "d", "eeeeeee"] -> greedy: "a b c d" (7, slack 5 -> 125) vs "a b" (3) / "c d" (3)
    let words = ["aaa", "bb", "cc", "dddd"];
    let lines = knuth_plass_wrap(&words, 6);
    assert_eq!(lines, vec!["aaa", "bb cc", "dddd"]);
    for line in &lines {
        assert!(line.len() <= 6);
    }
}

#[test]
fn handles_empty_and_oversized_words() {
    assert!(knuth_plass_wrap(&[], 10).is_empty());
    assert_eq!(
        knuth_plass_wrap(&["supercalifragilistic", "ok"], 8),
        vec!["supercalifragilistic", "ok"]
    );
}

#[test]
fn minimal_pdf_has_valid_header_and_exact_xref_offsets() {
    let lines = vec!["Hello (PDF)".to_string(), "Line 2".to_string()];
    let pdf = build_minimal_pdf(&lines);
    let text = String::from_utf8(pdf).unwrap();
    assert!(text.starts_with("%PDF-1.4\n"));
    assert!(text.contains("(Hello \\(PDF\\)) Tj"));
    assert!(text.ends_with("%%EOF\n"));

    // Verify startxref points directly at "xref\n".
    let sx_idx = text.rfind("startxref\n").unwrap() + "startxref\n".len();
    let xref_pos: usize = text[sx_idx..].lines().next().unwrap().parse().unwrap();
    assert!(text[xref_pos..].starts_with("xref\n0 6\n"));

    // Verify object 1 offset points directly at "1 0 obj\n".
    // Line 0: "xref", Line 1: "0 6", Line 2: obj 0 (free), Line 3: obj 1.
    let obj1_line = text[xref_pos..].lines().nth(3).unwrap();
    let obj1_off: usize = obj1_line[..10].parse().unwrap();
    assert!(text[obj1_off..].starts_with("1 0 obj\n"));
}
