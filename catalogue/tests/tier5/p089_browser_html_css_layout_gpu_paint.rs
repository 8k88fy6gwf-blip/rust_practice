#[test]
fn parses_simple_and_compound_selectors() {
    assert_eq!(
        parse_specificity("*"),
        Specificity { ids: 0, classes: 0, elements: 0 }
    );
    assert_eq!(
        parse_specificity("div"),
        Specificity { ids: 0, classes: 0, elements: 1 }
    );
    assert_eq!(
        parse_specificity("nav#main > ul.links li a[href]:hover::after"),
        Specificity { ids: 1, classes: 3, elements: 5 }
    );
}

#[test]
fn specificity_ordering_beats_element_count() {
    let many_elems = parse_specificity("html body div div div div div p");
    let one_class = parse_specificity(".card");
    let one_id = parse_specificity("#hero");
    assert!(one_class > many_elems);
    assert!(one_id > one_class);
}

#[test]
fn cascade_picks_highest_specificity_then_last_rule() {
    let rules = [
        ("#nav a", "blue"),
        ("div.bar a.item", "green"),
        ("#nav a", "red"),
    ];
    assert_eq!(cascade_winner(&rules), Some("red"));
    assert_eq!(cascade_winner(&[]), None);
}
