#[cfg(test)]
mod tests {
    use super::*;
    fn digits(items: &[&str]) -> Vec<String> {
        items.iter().map(|item| item.to_string()).collect()
    }
    #[test]
    fn examples() {
        assert_eq!(
            Solution::at_most_n_given_digit_set(digits(& ["1", "3", "5", "7"]), 100), 20
        );
        assert_eq!(
            Solution::at_most_n_given_digit_set(digits(& ["1", "4", "9"]),
            1_000_000_000), 29_523
        );
    }
    #[test]
    fn edge_cases() {
        assert_eq!(
            Solution::at_most_n_given_digit_set(digits(& ["1", "3", "5", "7"]), 1), 1
        );
        assert_eq!(
            Solution::at_most_n_given_digit_set(digits(& ["1", "3", "5", "7"]), 2), 1
        );
        assert_eq!(
            Solution::at_most_n_given_digit_set(digits(& ["1", "3", "5", "7"]), 10), 4
        );
        assert_eq!(Solution::at_most_n_given_digit_set(digits(& ["7"]), 100), 2);
        assert_eq!(Solution::at_most_n_given_digit_set(digits(& ["7"]), 6), 0);
        assert_eq!(Solution::at_most_n_given_digit_set(digits(& ["1"]), 0), 0);
    }
}
