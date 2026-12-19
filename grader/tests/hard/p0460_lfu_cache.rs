#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn leetcode_example() {
        let mut cache = LFUCache::new(2);
        cache.put(1, 1);
        cache.put(2, 2);
        assert_eq!(cache.get(1), 1);
        cache.put(3, 3);
        assert_eq!(cache.get(2), - 1);
        assert_eq!(cache.get(3), 3);
        cache.put(4, 4);
        assert_eq!(cache.get(1), - 1);
        assert_eq!(cache.get(3), 3);
        assert_eq!(cache.get(4), 4);
    }
    #[test]
    fn tie_breaking_uses_lru() {
        let mut cache = LFUCache::new(2);
        cache.put(1, 1);
        cache.put(2, 2);
        assert_eq!(cache.get(1), 1);
        assert_eq!(cache.get(2), 2);
        cache.put(3, 3);
        assert_eq!(cache.get(1), - 1);
        assert_eq!(cache.get(2), 2);
        assert_eq!(cache.get(3), 3);
    }
    #[test]
    fn updating_existing_key_increments_frequency() {
        let mut cache = LFUCache::new(2);
        cache.put(1, 1);
        cache.put(1, 10);
        cache.put(2, 2);
        cache.put(3, 3);
        assert_eq!(cache.get(1), 10);
        assert_eq!(cache.get(2), - 1);
        assert_eq!(cache.get(3), 3);
    }
    #[test]
    fn capacity_one_and_zero() {
        let mut cache = LFUCache::new(1);
        cache.put(1, 1);
        cache.put(2, 2);
        assert_eq!(cache.get(1), - 1);
        assert_eq!(cache.get(2), 2);
        cache.put(3, 3);
        assert_eq!(cache.get(2), - 1);
        assert_eq!(cache.get(3), 3);
        let mut empty = LFUCache::new(0);
        empty.put(1, 1);
        assert_eq!(empty.get(1), - 1);
    }
    #[test]
    fn lru_within_same_frequency() {
        let mut cache = LFUCache::new(3);
        cache.put(1, 1);
        cache.put(2, 2);
        cache.put(3, 3);
        assert_eq!(cache.get(1), 1);
        assert_eq!(cache.get(2), 2);
        assert_eq!(cache.get(3), 3);
        cache.put(4, 4);
        assert_eq!(cache.get(1), - 1);
        assert_eq!(cache.get(2), 2);
        assert_eq!(cache.get(3), 3);
        assert_eq!(cache.get(4), 4);
    }
}
