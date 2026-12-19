#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn examples() {

        let mut w = WordDictionary::new();
        w.add_word("bad".into());
        w.add_word("dad".into());
        w.add_word("mad".into());
        assert!(!w.search("pad".into()));
        assert!(w.search("bad".into()));
        assert!(w.search(".ad".into()));
        assert!(w.search("b..".into()));
    }
}
