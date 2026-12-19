#[cfg(test)]
mod tests {
    use super::*;
    fn brute_count(n: i32) -> i32 {
        (1..=n)
            .filter(|&x| {
                let mut mask = 0u16;
                let mut v = x;
                while v > 0 {
                    let digit = (v % 10) as u16;
                    if mask & (1 << digit) != 0 {
                        return false;
                    }
                    mask |= 1 << digit;
                    v /= 10;
                }
                true
            })
            .count() as i32
    }
    #[test]
    fn example_1() {
        assert_eq!(Solution::count_special_numbers(20), 19);
    }
    #[test]
    fn example_2() {
        assert_eq!(Solution::count_special_numbers(135), 110);
    }
    #[test]
    fn edge_cases() {
        assert_eq!(Solution::count_special_numbers(0), 0);
        assert_eq!(Solution::count_special_numbers(5), 5);
        assert_eq!(Solution::count_special_numbers(10), 10);
        assert_eq!(Solution::count_special_numbers(11), 10);
    }
    #[test]
    fn matches_brute_force_for_small_values() {
        for n in 0..=3000 {
            assert_eq!(
                Solution::count_special_numbers(n), brute_count(n), "mismatch at n = {n}"
            );
        }
    }
}
