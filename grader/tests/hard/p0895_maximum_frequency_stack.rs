#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn example() {
        let mut stack = FreqStack::new();
        for value in [5, 7, 5, 7, 4, 5] {
            stack.push(value);
        }
        assert_eq!(stack.pop(), 5);
        assert_eq!(stack.pop(), 7);
        assert_eq!(stack.pop(), 5);
        assert_eq!(stack.pop(), 4);
    }
    #[test]
    fn edge_cases() {
        let mut stack = FreqStack::new();
        stack.push(1);
        stack.push(1);
        stack.push(1);
        stack.push(2);
        stack.push(2);
        stack.push(3);
        assert_eq!(stack.pop(), 1);
        assert_eq!(stack.pop(), 2);
        assert_eq!(stack.pop(), 1);
        assert_eq!(stack.pop(), 3);
        assert_eq!(stack.pop(), 2);
        assert_eq!(stack.pop(), 1);
    }
    #[test]
    fn single_value() {
        let mut stack = FreqStack::default();
        stack.push(42);
        assert_eq!(stack.pop(), 42);
        stack.push(42);
        assert_eq!(stack.pop(), 42);
    }
}
