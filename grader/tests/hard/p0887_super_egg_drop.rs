#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn examples() {
        assert_eq!(Solution::super_egg_drop(1, 2), 2);
        assert_eq!(Solution::super_egg_drop(2, 6), 3);
        assert_eq!(Solution::super_egg_drop(3, 14), 4);
    }
    #[test]
    fn edge_cases() {
        assert_eq!(Solution::super_egg_drop(1, 1), 1);
        assert_eq!(Solution::super_egg_drop(1, 10_000), 10_000);
        assert_eq!(Solution::super_egg_drop(100, 1), 1);
        assert_eq!(Solution::super_egg_drop(2, 0), 0);
        assert_eq!(Solution::super_egg_drop(2, 100), 14);
    }
}
