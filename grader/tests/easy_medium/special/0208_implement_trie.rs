#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn examples() {

        let mut t = Trie::new();
        t.insert("apple".into());
        assert!(t.search("apple".into()));
        assert!(!t.search("app".into()));
        assert!(t.starts_with("app".into()));
        t.insert("app".into());
        assert!(t.search("app".into()));
    }
}
