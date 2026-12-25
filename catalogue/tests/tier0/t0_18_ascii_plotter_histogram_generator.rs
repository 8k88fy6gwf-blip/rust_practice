#[test]
fn writes_scaled_bar_chart_into_buffer() {
    let mut buf = Vec::new();
    write_bar_chart(&mut buf, &[("A", 5.0), ("BB", 10.0)], 10).unwrap();
    let out = String::from_utf8(buf).unwrap();
    let lines: Vec<&str> = out.lines().collect();
    assert_eq!(lines.len(), 2);
    assert!(lines[0].contains("#####"));
    assert!(lines[1].contains("##########"));
}

#[test]
fn computes_histogram_bins_and_handles_constant_data() {
    assert_eq!(histogram_counts(&[0.0, 1.0, 2.0, 3.0, 4.0], 2), vec![2, 3]);
    assert_eq!(histogram_counts(&[5.0, 5.0, 5.0], 3), vec![3, 0, 0]);
    assert!(histogram_counts(&[], 4).is_empty());
    assert!(histogram_counts(&[1.0], 0).is_empty());
}

#[test]
fn renders_unicode_sparkline() {
    assert_eq!(sparkline(&[]), "");
    assert_eq!(sparkline(&[3.0, 3.0, 3.0]), "▁▁▁");
    let s = sparkline(&[0.0, 5.0, 10.0]);
    let chars: Vec<char> = s.chars().collect();
    assert_eq!(chars.len(), 3);
    assert_eq!(chars[0], '▁');
    assert_eq!(chars[2], '█');
}
