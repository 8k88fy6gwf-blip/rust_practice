#[cfg(test)]
mod tests {
    use super::MedianFinder;
    #[test]
    fn example() {
        let mut mf = MedianFinder::new();
        mf.add_num(1);
        mf.add_num(2);
        assert!((mf.find_median() - 1.5).abs() < 1e-9);
        mf.add_num(3);
        assert!((mf.find_median() - 2.0).abs() < 1e-9);
    }
    #[test]
    fn descending_and_duplicates() {
        let mut mf = MedianFinder::new();
        for x in [6, 10, 2, 6, 5, 0, 6, 3, 1, 0] {
            mf.add_num(x);
        }
        assert!((mf.find_median() - 4.0).abs() < 1e-9);
        let mut mf = MedianFinder::new();
        mf.add_num(5);
        assert!((mf.find_median() - 5.0).abs() < 1e-9);
        mf.add_num(-5);
        assert!((mf.find_median() - 0.0).abs() < 1e-9);
        mf.add_num(-5);
        assert!((mf.find_median() + 5.0).abs() < 1e-9);
    }
    #[test]
    fn interleaved() {
        let mut mf = MedianFinder::new();
        mf.add_num(1);
        mf.add_num(1);
        assert!((mf.find_median() - 1.0).abs() < 1e-9);
        mf.add_num(3);
        mf.add_num(9);
        assert!((mf.find_median() - 2.0).abs() < 1e-9);
        mf.add_num(2);
        assert!((mf.find_median() - 2.0).abs() < 1e-9);
    }
}
