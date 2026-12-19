#[cfg(test)]
mod tests {
    use super::Solution;
    #[test]
    fn examples() {
        assert_eq!(Solution::count_digit_one(13), 6);
        assert_eq!(Solution::count_digit_one(0), 0);
    }
    #[test]
    fn edge_cases() {
        assert_eq!(Solution::count_digit_one(1), 1);
        assert_eq!(Solution::count_digit_one(9), 1);
        assert_eq!(Solution::count_digit_one(10), 2);
        assert_eq!(Solution::count_digit_one(100), 21);
        assert_eq!(Solution::count_digit_one(1000), 301);
        assert_eq!(Solution::count_digit_one(824883294), 767944060);
    }
    #[test]
    fn brute_force_small() {
        for n in 0..=200 {
            let expected: i32 = (1..=n)
                .flat_map(|x| x.to_string().chars().collect::<Vec<_>>())
                .filter(|&c| c == '1')
                .count() as i32;
            assert_eq!(Solution::count_digit_one(n), expected, "n = {n}");
        }
    }
}
