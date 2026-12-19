//! LeetCode 895. Maximum Frequency Stack (Hard)
//!
//! Keep one stack per frequency level. Each value is pushed onto the stack
//! matching its new frequency, and `pop` always takes from the highest
//! non-empty level; this is exactly the most frequent, most recently pushed
//! element.
//! Time: O(1) per operation. Space: O(total pushes).

use std::collections::HashMap;

pub struct FreqStack {
    freq: HashMap<i32, usize>,
    groups: Vec<Vec<i32>>,
    max_freq: usize,
}

impl FreqStack {
    pub fn new() -> Self {
        Self {
            freq: HashMap::new(),
            groups: Vec::new(),
            max_freq: 0,
        }
    }

    pub fn push(&mut self, val: i32) {
        let count = self.freq.entry(val).or_insert(0);
        *count += 1;
        let f = *count;

        if self.groups.len() < f {
            self.groups.push(Vec::new());
        }
        self.groups[f - 1].push(val);
        if f > self.max_freq {
            self.max_freq = f;
        }
    }

    pub fn pop(&mut self) -> i32 {
        let val = self.groups[self.max_freq - 1]
            .pop()
            .expect("pop called on non-empty stack");

        let remaining = {
            let count = self.freq.get_mut(&val).expect("value must be tracked");
            *count -= 1;
            *count
        };
        if remaining == 0 {
            self.freq.remove(&val);
        }

        if self.groups[self.max_freq - 1].is_empty() {
            self.max_freq -= 1;
        }

        val
    }
}

impl Default for FreqStack {
    fn default() -> Self {
        Self::new()
    }
}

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
        assert_eq!(stack.pop(), 1); // freq 3
        assert_eq!(stack.pop(), 2); // freq 2, newer than 1
        assert_eq!(stack.pop(), 1); // freq 2
        assert_eq!(stack.pop(), 3); // freq 1, newest among freq 1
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
