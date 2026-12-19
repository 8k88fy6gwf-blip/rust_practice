#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn examples() {

        let mut rs = RandomizedSet::new();
        assert!(rs.insert(1));
        assert!(!rs.insert(1));
        assert!(rs.insert(2));
        assert!(rs.remove(1));
        assert!(!rs.remove(1));
        assert_eq!(rs.get_random(), 2);
    }
}
