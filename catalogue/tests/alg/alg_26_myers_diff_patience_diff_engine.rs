#[test]
fn myers_classic_abcabba_to_cbabac() {
    let a: Vec<char> = "ABCABBA".chars().collect();
    let b: Vec<char> = "CBABAC".chars().collect();
    let script = myers_diff(&a, &b);
    let dist = script.iter().filter(|e| !matches!(e, Edit::Equal(_))).count();
    assert_eq!(dist, 5);
    assert_eq!(apply_diff(&script), b);
}

#[test]
fn myers_identical_and_empty_inputs() {
    let a = [1, 2, 3];
    let script = myers_diff(&a, &a);
    assert!(script.iter().all(|e| matches!(e, Edit::Equal(_))));
    assert_eq!(edit_distance(&a, &a), 0);

    let empty: [i32; 0] = [];
    assert_eq!(edit_distance(&empty, &empty), 0);
    assert_eq!(edit_distance(&empty, &a), 3);
    assert_eq!(edit_distance(&a, &empty), 3);
}

#[test]
fn diff_lines_round_trips() {
    let old = "fn main() {\n    let x = 1;\n    println!(\"{}\", x);\n}\n";
    let new = "fn main() {\n    let x = 2;\n    let y = 3;\n    println!(\"{}\", x);\n}\n";
    let edits = diff_lines(old, new);
    let rebuilt: Vec<&str> = edits
        .iter()
        .filter_map(|e| match e {
            Edit::Equal(s) | Edit::Insert(s) => Some(*s),
            Edit::Delete(_) => None,
        })
        .collect();
    assert_eq!(rebuilt, new.lines().collect::<Vec<_>>());
    let changes = edits.iter().filter(|e| !matches!(e, Edit::Equal(_))).count();
    assert_eq!(changes, 3); // delete x=1, insert x=2, insert y=3
}
