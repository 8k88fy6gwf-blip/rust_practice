#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn leetcode_example() {
        let mut c = RandomizedCollection::new();
        assert!(c.insert(1));
        assert!(! c.insert(1));
        assert!(c.insert(2));
        for _ in 0..50 {
            let v = c.get_random();
            assert!(v == 1 || v == 2);
        }
        assert!(c.remove(1));
        for _ in 0..50 {
            let v = c.get_random();
            assert!(v == 1 || v == 2);
        }
        assert!(c.remove(2));
        assert_eq!(c.get_random(), 1);
        assert!(c.remove(1));
        assert!(! c.remove(1));
    }
    #[test]
    fn duplicates_removal_and_membership() {
        let mut c = RandomizedCollection::new();
        assert!(c.insert(1));
        assert!(c.insert(2));
        assert!(! c.insert(2));
        assert!(c.insert(3));
        assert!(c.remove(2));
        assert!(c.remove(2));
        assert!(! c.remove(2));
        let mut seen = [false; 4];
        for _ in 0..1000 {
            let v = c.get_random();
            assert!(v == 1 || v == 3);
            seen[v as usize] = true;
        }
        assert!(seen[1] && seen[3]);
        assert!(c.remove(1));
        assert!(c.remove(3));
        assert!(! c.remove(1));
    }
    #[test]
    fn duplicate_of_last_element_removed() {
        let mut c = RandomizedCollection::new();
        assert!(c.insert(7));
        assert!(! c.insert(7));
        assert!(c.remove(7));
        assert_eq!(c.get_random(), 7);
        assert!(c.remove(7));
        assert!(! c.remove(7));
        assert!(c.insert(5));
        assert_eq!(c.get_random(), 5);
    }
}
