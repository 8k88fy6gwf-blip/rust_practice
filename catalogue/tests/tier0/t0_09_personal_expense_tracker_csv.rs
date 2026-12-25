#[test]
fn parses_csv_with_header_and_optional_note() {
    let csv = "\
date,category,amount,note
2026-01-05,food,12.50,lunch
2026-01-05,transit,3.5,metro
2026-02-01,food,20,
";
    let items = parse_csv(csv).unwrap();
    assert_eq!(items.len(), 3);
    assert_eq!(items[0].amount_cents, 1250);
    assert_eq!(items[1].amount_cents, 350);
    assert_eq!(items[2].amount_cents, 2000);
    assert_eq!(items[2].note, "");
}

#[test]
fn aggregates_monthly_category_and_top_days() {
    let csv = "\
2026-01-05,food,12.50,lunch
2026-01-05,transit,3.50,bus
2026-01-12,rent,1000.00,apt
2026-02-02,food,25.00,dinner
";
    let items = parse_csv(csv).unwrap();
    let monthly = monthly_totals(&items);
    assert_eq!(monthly.get("2026-01"), Some(&101600));
    assert_eq!(monthly.get("2026-02"), Some(&2500));

    let cats = category_totals(&items);
    assert_eq!(cats.get("food"), Some(&3750));
    assert_eq!(cats.get("rent"), Some(&100000));

    let top = top_spending_days(&items, 2);
    assert_eq!(
        top,
        vec![
            ("2026-01-12".to_string(), 100000),
            ("2026-02-02".to_string(), 2500),
        ]
    );
}

#[test]
fn rejects_bad_rows_and_amounts() {
    assert!(matches!(
        parse_csv("2026-01-01,food,12.345,too many decimals"),
        Err(ExpenseError::InvalidAmount(_))
    ));
    assert!(matches!(
        parse_csv("short,row"),
        Err(ExpenseError::MalformedRow(_))
    ));
}
