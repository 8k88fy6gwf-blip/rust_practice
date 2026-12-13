use std::cmp::Ordering;

/// Sorts a slice in ascending order.
pub fn sort<T: Ord>(slice: &mut [T]) {
    sort_by(slice, T::cmp);
}

/// Sorts a slice using a custom comparator function.
pub fn sort_by<T, F>(slice: &mut [T], mut compare: F)
where
    F: FnMut(&T, &T) -> Ordering,
{
    quicksort(slice, &mut compare);
}

fn quicksort<T, F>(slice: &mut [T], compare: &mut F)
where
    F: FnMut(&T, &T) -> Ordering,
{
    const INSERTION_SORT_THRESHOLD: usize = 16;

    if slice.len() <= INSERTION_SORT_THRESHOLD {
        insertion_sort(slice, compare);
        return;
    }

    // Median-of-three pivot selection to avoid O(n^2) on sorted/reversed slices.
    let len = slice.len();
    let mid = len / 2;
    let last = len - 1;

    if compare(&slice[mid], &slice[0]) == Ordering::Less {
        slice.swap(0, mid);
    }
    if compare(&slice[last], &slice[0]) == Ordering::Less {
        slice.swap(0, last);
    }
    if compare(&slice[last], &slice[mid]) == Ordering::Less {
        slice.swap(mid, last);
    }
    slice.swap(0, mid); // Place pivot at index 0

    // 3-way (Dutch National Flag) partition:
    // slice[..lt] < pivot, slice[lt..i] == pivot, slice[i..] > pivot
    let mut lt = 0;
    let mut i = 1;
    let mut gt = last;

    while i <= gt {
        match compare(&slice[i], &slice[lt]) {
            Ordering::Less => {
                slice.swap(lt, i);
                lt += 1;
                i += 1;
            }
            Ordering::Greater => {
                slice.swap(i, gt);
                gt -= 1;
            }
            Ordering::Equal => {
                i += 1;
            }
        }
    }

    let (left, rest) = slice.split_at_mut(lt);
    let right = &mut rest[i - lt..];

    quicksort(left, compare);
    quicksort(right, compare);
}

fn insertion_sort<T, F>(slice: &mut [T], compare: &mut F)
where
    F: FnMut(&T, &T) -> Ordering,
{
    for i in 1..slice.len() {
        let mut j = i;
        while j > 0 && compare(&slice[j], &slice[j - 1]) == Ordering::Less {
            slice.swap(j, j - 1);
            j -= 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{sort, sort_by};

    #[test]
    fn empty_and_single() {
        let mut empty: [i32; 0] = [];
        sort(&mut empty);
        assert_eq!(empty, []);

        let mut single = [42];
        sort(&mut single);
        assert_eq!(single, [42]);
    }

    #[test]
    fn small_slices() {
        let mut data = [5, 1, 4, 2, 8, 0, 2];
        sort(&mut data);
        assert_eq!(data, [0, 1, 2, 2, 4, 5, 8]);
    }

    #[test]
    fn already_sorted_and_reversed_large() {
        let mut sorted: Vec<i32> = (0..100).collect();
        sort(&mut sorted);
        assert!(sorted.is_sorted());

        let mut reversed: Vec<i32> = (0..100).rev().collect();
        sort(&mut reversed);
        assert_eq!(reversed, (0..100).collect::<Vec<_>>());
    }

    #[test]
    fn all_equal_and_duplicates() {
        let mut all_equal = vec![7; 50];
        sort(&mut all_equal);
        assert_eq!(all_equal, vec![7; 50]);

        let mut dupes: Vec<i32> = (0..200).map(|i| (i * 37) % 5).collect();
        let mut expected = dupes.clone();
        expected.sort();
        sort(&mut dupes);
        assert_eq!(dupes, expected);
    }

    #[test]
    fn deterministic_shuffled_matches_std() {
        let mut state: u64 = 0x1234_5678_9abc_def0;
        let mut values: Vec<u64> = (0..500)
            .map(|_| {
                // Simple xorshift64 for deterministic test data
                state ^= state << 13;
                state ^= state >> 7;
                state ^= state << 17;
                state % 1_000
            })
            .collect();

        let mut expected = values.clone();
        expected.sort();

        sort(&mut values);
        assert_eq!(values, expected);
    }

    #[test]
    fn strings_and_custom_comparator() {
        let mut words = ["pear", "apple", "orange", "banana"];
        sort(&mut words);
        assert_eq!(words, ["apple", "banana", "orange", "pear"]);

        let mut nums = [3, 1, 4, 1, 5, 9, 2, 6];
        sort_by(&mut nums, |a, b| b.cmp(a));
        assert_eq!(nums, [9, 6, 5, 4, 3, 2, 1, 1]);
    }
}
