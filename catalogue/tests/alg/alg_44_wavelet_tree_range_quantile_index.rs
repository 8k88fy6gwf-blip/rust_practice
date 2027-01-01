#[test]
fn kth_matches_sorted_oracle() {
    let data: Vec<u32> = (0..200).map(|i| (i * 37 % 91) as u32).collect();
    let wm = WaveletMatrix::build(&data);
    for (l, r) in [(0, 200), (10, 60), (50, 51), (7, 133)] {
        let mut s = data[l..r].to_vec(); s.sort_unstable();
        for k in [0, (r - l) / 2, r - l - 1] {
            assert_eq!(wm.kth(l, r, k), s[k], "range {l}..{r} k={k}");
        }
    }
}

#[test]
fn count_less_and_rank() {
    let data = vec![5, 2, 8, 2, 9, 5, 1, 7, 2];
    let wm = WaveletMatrix::build(&data);
    assert_eq!(wm.rank(0, 9, 2), 3);
    assert_eq!(wm.rank(1, 6, 5), 1);
    assert_eq!(wm.count_less(0, 9, 5), data.iter().filter(|&&v| v < 5).count());
    assert_eq!(wm.count_less(2, 7, 9), 4);
    assert_eq!(wm.count_less(0, 9, 0), 0);
}

#[test]
fn edge_cases_single_and_uniform_values() {
    let wm = WaveletMatrix::build(&[7]);
    assert_eq!(wm.len(), 1);
    assert_eq!(wm.kth(0, 1, 0), 7);
    assert_eq!(wm.rank(0, 1, 7), 1);
    let same = WaveletMatrix::build(&[4; 50]);
    assert_eq!(same.kth(5, 45, 20), 4);
    assert_eq!(same.count_less(0, 50, 5), 50);
}
