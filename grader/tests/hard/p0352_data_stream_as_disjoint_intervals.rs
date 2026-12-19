#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn leetcode_example() {
        let mut sr = SummaryRanges::new();
        sr.add_num(1);
        assert_eq!(sr.get_intervals(), vec![vec![1, 1]]);
        sr.add_num(3);
        assert_eq!(sr.get_intervals(), vec![vec![1, 1], vec![3, 3]]);
        sr.add_num(7);
        assert_eq!(sr.get_intervals(), vec![vec![1, 1], vec![3, 3], vec![7, 7]]);
        sr.add_num(2);
        assert_eq!(sr.get_intervals(), vec![vec![1, 3], vec![7, 7]]);
        sr.add_num(6);
        assert_eq!(sr.get_intervals(), vec![vec![1, 3], vec![6, 7]]);
    }
    #[test]
    fn merges_both_sides_and_ignores_duplicates() {
        let mut sr = SummaryRanges::new();
        sr.add_num(5);
        sr.add_num(3);
        sr.add_num(4);
        assert_eq!(sr.get_intervals(), vec![vec![3, 5]]);
        sr.add_num(4);
        sr.add_num(3);
        sr.add_num(5);
        assert_eq!(sr.get_intervals(), vec![vec![3, 5]]);
    }
    #[test]
    fn extreme_values() {
        let mut sr = SummaryRanges::new();
        sr.add_num(i32::MAX);
        sr.add_num(i32::MAX - 1);
        sr.add_num(i32::MIN);
        sr.add_num(i32::MIN + 1);
        assert_eq!(
            sr.get_intervals(), vec![vec![i32::MIN, i32::MIN + 1], vec![i32::MAX - 1,
            i32::MAX]]
        );
    }
    #[test]
    fn empty_intervals() {
        let mut sr = SummaryRanges::new();
        assert_eq!(sr.get_intervals(), Vec::< Vec < i32 >>::new());
    }
}
