#[cfg(test)]
mod tests {
    use super::*;
    fn is_valid(mut x: i32) -> bool {
        if x == 0 {
            return true;
        }
        let mut prev = 0;
        while x > 0 {
            let bit = x & 1;
            if bit == 1 && prev == 1 {
                return false;
            }
            prev = bit;
            x >>= 1;
        }
        true
    }
    #[test]
    fn examples() {
        assert_eq!(Solution::find_integers(5), 5);
        assert_eq!(Solution::find_integers(1), 2);
    }
    #[test]
    fn edge_cases_and_brute_force() {
        assert_eq!(Solution::find_integers(0), 1);
        assert_eq!(Solution::find_integers(2), 3);
        assert_eq!(Solution::find_integers(3), 3);
        assert_eq!(Solution::find_integers(10), 8);
        assert_eq!(Solution::find_integers(i32::MAX), 3524578);
        let mut expected = 0;
        for n in 0..=5000 {
            if is_valid(n) {
                expected += 1;
            }
            assert_eq!(Solution::find_integers(n), expected, "n = {}", n);
        }
    }
}
