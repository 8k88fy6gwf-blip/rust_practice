#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn examples() {

        let mut c = LruCache::new(2);
        c.put(1, 1);
        c.put(2, 2);
        assert_eq!(c.get(1), 1);
        c.put(3, 3);
        assert_eq!(c.get(2), -1);
        assert_eq!(c.get(1), 1);
        assert_eq!(c.get(3), 3);
    }
}
