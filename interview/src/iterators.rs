//! Iterators and closures: custom iterators, lazy adapters, borrowing closures.

/// Infinite Fibonacci iterator.
pub struct Fibonacci {
    a: u64,
    b: u64,
}

impl Fibonacci {
    pub fn new() -> Self {
        Fibonacci { a: 0, b: 1 }
    }
}

impl Default for Fibonacci {
    fn default() -> Self {
        Self::new()
    }
}

impl Iterator for Fibonacci {
    type Item = u64;
    fn next(&mut self) -> Option<u64> {
        let cur = self.a;
        self.a = self.b;
        self.b = cur + self.a;
        Some(cur)
    }
}

/// Returns an iterator borrowing `text`; the hidden type is tied to `'a`.
pub fn word_lengths<'a>(text: &'a str) -> impl Iterator<Item = usize> + 'a {
    text.split_whitespace().map(str::len)
}

/// Lazy adapter chain: filters even numbers, squares them, stops after `take`.
pub fn first_even_squares(limit: usize) -> Vec<u64> {
    (1u64..)
        .filter(|n| n % 2 == 0)
        .map(|n| n * n)
        .take(limit)
        .collect()
}

/// Closure kinds: `Fn`, `FnMut`, `FnOnce`.
pub fn apply_n<F: FnMut(usize) -> usize>(f: F, n: usize) -> Vec<usize> {
    (0..n).map(f).collect()
}

/// Demonstrates `scan` and stateful closure folding.
pub fn running_sum(values: &[i32]) -> Vec<i32> {
    values
        .iter()
        .scan(0, |acc, &v| {
            *acc += v;
            Some(*acc)
        })
        .collect()
}

/// Iterator of `(item, count)` runs.
pub fn run_lengths<T: PartialEq + Clone>(items: &[T]) -> Vec<(T, usize)> {
    let mut out: Vec<(T, usize)> = Vec::new();
    for item in items {
        match out.last_mut() {
            Some((last, count)) if last == item => *count += 1,
            _ => out.push((item.clone(), 1)),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn custom_fibonacci() {
        let vals: Vec<u64> = Fibonacci::new().take(10).collect();
        assert_eq!(vals, vec![0, 1, 1, 2, 3, 5, 8, 13, 21, 34]);
    }

    #[test]
    fn borrowed_iterator_lifetime() {
        let text = String::from("hello world ok");
        let lens = word_lengths(&text).collect::<Vec<_>>();
        assert_eq!(lens, vec![5, 5, 2]);
    }

    #[test]
    fn lazy_adapters() {
        assert_eq!(first_even_squares(4), vec![4, 16, 36, 64]);
        assert_eq!(running_sum(&[1, 2, -1, 4]), vec![1, 3, 2, 6]);
    }

    #[test]
    fn closures_and_runs() {
        let pow = apply_n(|i| i * i, 4);
        assert_eq!(pow, vec![0, 1, 4, 9]);
        assert_eq!(
            run_lengths(&[1, 1, 2, 3, 3, 3]),
            vec![(1, 2), (2, 1), (3, 3)]
        );
    }
}
