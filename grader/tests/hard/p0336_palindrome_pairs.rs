#[cfg(test)]
mod tests {
    use super::*;
    fn words(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| s.to_string()).collect()
    }
    #[test]
    fn example_1() {
        let input = words(&["abcd", "dcba", "lls", "s", "sssll"]);
        let mut expected = vec![vec![0, 1], vec![1, 0], vec![3, 2], vec![2, 4]];
        expected.sort_unstable();
        assert_eq!(Solution::palindrome_pairs(input), expected);
    }
    #[test]
    fn example_2() {
        let input = words(&["bat", "tab", "cat"]);
        let mut expected = vec![vec![0, 1], vec![1, 0]];
        expected.sort_unstable();
        assert_eq!(Solution::palindrome_pairs(input), expected);
    }
    #[test]
    fn edge_cases() {
        assert_eq!(
            Solution::palindrome_pairs(words(& ["a"])), Vec::< Vec < i32 >>::new()
        );
        let input = words(&["a", "", "aba"]);
        let mut expected = vec![vec![0, 1], vec![1, 0], vec![1, 2], vec![2, 1]];
        expected.sort_unstable();
        assert_eq!(Solution::palindrome_pairs(input), expected);
        let input = words(&["aa", "aa"]);
        let mut expected = vec![vec![0, 1], vec![1, 0]];
        expected.sort_unstable();
        assert_eq!(Solution::palindrome_pairs(input), expected);
    }
}
