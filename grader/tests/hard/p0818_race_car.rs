#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn examples() {
        assert_eq!(Solution::racecar(3), 2);
        assert_eq!(Solution::racecar(6), 5);
    }
    #[test]
    fn edge_cases() {
        assert_eq!(Solution::racecar(1), 1);
        assert_eq!(Solution::racecar(2), 4);
        assert_eq!(Solution::racecar(4), 5);
        assert_eq!(Solution::racecar(10), 7);
        assert_eq!(Solution::racecar(15), 4);
        assert_eq!(Solution::racecar(0), 0);
    }
}
