#[test]
fn empty_and_singleton() {
    let mut a: Vec<i32> = vec![];
    quicksort_3way(&mut a);
    natural_mergesort(&mut a);
    assert!(a.is_empty());

    let mut b = vec![42];
    quicksort_3way(&mut b);
    assert_eq!(b, vec![42]);
    natural_mergesort(&mut b);
    assert_eq!(b, vec![42]);
}

#[test]
fn all_equal_and_few_unique_keys() {
    let mut data = vec![5; 200];
    quicksort_3way(&mut data);
    assert!(data.windows(2).all(|w| w[0] <= w[1]));

    let mut few: Vec<i32> = (0..300).map(|i| (i * 17) % 4).collect();
    let mut expected = few.clone();
    expected.sort();

    let mut q = few.clone();
    quicksort_3way(&mut q);
    assert_eq!(q, expected);

    natural_mergesort(&mut few);
    assert_eq!(few, expected);
}

#[test]
fn sorted_reverse_and_sawtooth_inputs() {
    let asc: Vec<i32> = (0..120).collect();
    let desc: Vec<i32> = (0..120).rev().collect();
    let mut saw: Vec<i32> = (0..100).map(|i| (i % 13) * 3 - (i / 20)).collect();
    let mut expected = saw.clone();
    expected.sort();

    let mut q1 = asc.clone();
    quicksort_3way(&mut q1);
    assert_eq!(q1, asc);

    let mut q2 = desc.clone();
    quicksort_3way(&mut q2);
    assert_eq!(q2, asc);

    let mut m1 = desc;
    natural_mergesort(&mut m1);
    assert_eq!(m1, asc);

    let mut q3 = saw.clone();
    quicksort_3way(&mut q3);
    assert_eq!(q3, expected);

    natural_mergesort(&mut saw);
    assert_eq!(saw, expected);
}

#[test]
fn natural_mergesort_is_stable() {
    #[derive(Clone, Debug, PartialEq, Eq)]
    struct Item {
        key: i32,
        tag: usize,
    }
    impl PartialOrd for Item {
        fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
            Some(self.cmp(other))
        }
    }
    impl Ord for Item {
        fn cmp(&self, other: &Self) -> std::cmp::Ordering {
            self.key.cmp(&other.key)
        }
    }

    let mut items: Vec<Item> = (0..64)
        .map(|i| Item {
            key: ((i * 7 + 3) % 5) as i32,
            tag: i,
        })
        .collect();
    let mut expected = items.clone();
    expected.sort();
    natural_mergesort(&mut items);
    assert_eq!(items, expected);
}
