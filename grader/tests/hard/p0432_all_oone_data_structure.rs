#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn leetcode_example() {
        let mut obj = AllOne::new();
        obj.inc("hello".to_string());
        obj.inc("hello".to_string());
        assert_eq!(obj.get_max_key(), "hello");
        assert_eq!(obj.get_min_key(), "hello");
        obj.inc("leet".to_string());
        assert_eq!(obj.get_max_key(), "hello");
        assert_eq!(obj.get_min_key(), "leet");
        obj.inc("leet".to_string());
        obj.inc("leet".to_string());
        assert_eq!(obj.get_max_key(), "leet");
        assert_eq!(obj.get_min_key(), "hello");
        obj.dec("leet".to_string());
        let max = obj.get_max_key();
        let min = obj.get_min_key();
        assert!(max == "hello" || max == "leet");
        assert!(min == "hello" || min == "leet");
        obj.dec("hello".to_string());
        obj.dec("leet".to_string());
        let max = obj.get_max_key();
        let min = obj.get_min_key();
        assert!(max == "hello" || max == "leet");
        assert!(min == "hello" || min == "leet");
    }
    #[test]
    fn ties_and_empty() {
        let mut obj = AllOne::new();
        assert_eq!(obj.get_max_key(), "");
        assert_eq!(obj.get_min_key(), "");
        obj.inc("a".to_string());
        obj.inc("b".to_string());
        let max = obj.get_max_key();
        let min = obj.get_min_key();
        assert!(max == "a" || max == "b");
        assert!(min == "a" || min == "b");
        obj.inc("a".to_string());
        assert_eq!(obj.get_max_key(), "a");
        assert_eq!(obj.get_min_key(), "b");
        obj.dec("a".to_string());
        obj.dec("b".to_string());
        assert_eq!(obj.get_max_key(), "a");
        assert_eq!(obj.get_min_key(), "a");
        obj.dec("a".to_string());
        assert_eq!(obj.get_max_key(), "");
        assert_eq!(obj.get_min_key(), "");
    }
    #[test]
    fn count_gaps() {
        let mut obj = AllOne::new();
        obj.inc("a".to_string());
        for _ in 0..4 {
            obj.inc("x".to_string());
        }
        obj.inc("a".to_string());
        assert_eq!(obj.get_min_key(), "a");
        assert_eq!(obj.get_max_key(), "x");
        obj.dec("x".to_string());
        assert_eq!(obj.get_min_key(), "a");
        assert_eq!(obj.get_max_key(), "x");
        obj.dec("x".to_string());
        let min = obj.get_min_key();
        let max = obj.get_max_key();
        assert!(min == "a" || min == "x");
        assert!(max == "a" || max == "x");
        obj.dec("x".to_string());
        assert_eq!(obj.get_min_key(), "x");
        assert_eq!(obj.get_max_key(), "a");
    }
}
