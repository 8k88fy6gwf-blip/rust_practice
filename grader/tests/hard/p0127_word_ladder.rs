#[cfg(test)]
mod tests {
    use super::*;
    fn strings(words: &[&str]) -> Vec<String> {
        words.iter().map(|word| word.to_string()).collect()
    }
    #[test]
    fn example_1() {
        assert_eq!(
            Solution::ladder_length("hit".to_string(), "cog".to_string(), strings(&
            ["hot", "dot", "dog", "lot", "log", "cog"])), 5
        );
    }
    #[test]
    fn example_2() {
        assert_eq!(
            Solution::ladder_length("hit".to_string(), "cog".to_string(), strings(&
            ["hot", "dot", "dog", "lot", "log"])), 0
        );
    }
    #[test]
    fn edge_cases() {
        assert_eq!(
            Solution::ladder_length("hit".to_string(), "hot".to_string(), strings(&
            ["hot"])), 2
        );
        assert_eq!(
            Solution::ladder_length("hot".to_string(), "dog".to_string(), strings(&
            ["hot", "dot", "dog"])), 3
        );
        assert_eq!(
            Solution::ladder_length("hot".to_string(), "hot".to_string(), strings(&
            ["hot"])), 1
        );
        assert_eq!(
            Solution::ladder_length("hot".to_string(), "hot".to_string(), strings(&
            ["dog"])), 0
        );
        assert_eq!(
            Solution::ladder_length("a".to_string(), "c".to_string(), strings(& ["a",
            "b", "c"])), 2
        );
    }
}
