#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn example_1() {
        let mut cal = MyCalendarThree::new();
        assert_eq!(cal.book(10, 20), 1);
        assert_eq!(cal.book(50, 60), 1);
        assert_eq!(cal.book(10, 40), 2);
        assert_eq!(cal.book(5, 15), 3);
        assert_eq!(cal.book(5, 10), 3);
        assert_eq!(cal.book(25, 55), 3);
    }
    #[test]
    fn repeated_and_disjoint_events() {
        let mut cal = MyCalendarThree::new();
        assert_eq!(cal.book(0, 10), 1);
        assert_eq!(cal.book(10, 20), 1);
        assert_eq!(cal.book(0, 10), 2);
        assert_eq!(cal.book(0, 10), 3);
        assert_eq!(cal.book(5, 10), 4);
        assert_eq!(cal.book(5, 15), 5);
    }
    #[test]
    fn boundary_cases() {
        let mut cal = MyCalendarThree::new();
        assert_eq!(cal.book(0, 1), 1);
        assert_eq!(cal.book(1, 2), 1);
        assert_eq!(cal.book(0, 1_000_000_000), 2);
        assert_eq!(cal.book(0, 1_000_000_000), 3);
        assert_eq!(cal.book(999_999_999, 1_000_000_000), 3);
    }
}
