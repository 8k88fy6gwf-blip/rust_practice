#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn example_1() {
        let mut range_module = RangeModule::new();
        range_module.add_range(10, 20);
        range_module.remove_range(14, 16);
        assert!(range_module.query_range(10, 14));
        assert!(! range_module.query_range(13, 15));
        assert!(range_module.query_range(16, 17));
    }
    #[test]
    fn merging_and_splitting() {
        let mut rm = RangeModule::new();
        rm.add_range(0, 5);
        rm.add_range(3, 8);
        assert!(rm.query_range(0, 8));
        rm.add_range(10, 12);
        rm.add_range(8, 10);
        assert!(rm.query_range(0, 12));
        rm.remove_range(4, 6);
        assert!(rm.query_range(0, 4));
        assert!(! rm.query_range(4, 6));
        assert!(rm.query_range(6, 12));
        assert!(! rm.query_range(0, 12));
        rm.remove_range(0, 100);
        assert!(! rm.query_range(0, 12));
    }
    #[test]
    fn touching_and_edge_cases() {
        let mut rm = RangeModule::new();
        assert!(! rm.query_range(0, 1));
        assert!(rm.query_range(5, 5));
        rm.add_range(10, 20);
        rm.remove_range(14, 16);
        rm.add_range(14, 15);
        assert!(rm.query_range(10, 15));
        assert!(! rm.query_range(15, 16));
        rm.add_range(15, 16);
        assert!(rm.query_range(10, 20));
        rm.add_range(30, 30);
        assert!(! rm.query_range(30, 31));
        rm.remove_range(20, 20);
        assert!(rm.query_range(10, 20));
    }
}
