#[test]
fn review_schedules_intervals_and_resets_on_again() {
    let mut card = Flashcard::new("ownership", "single owner rule", 0);
    card.review(Quality::Good, 0);
    assert_eq!(card.interval_days, 1);
    assert_eq!(card.due_day, 1);

    card.review(Quality::Good, 1);
    assert_eq!(card.interval_days, 6);
    assert_eq!(card.due_day, 7);

    card.review(Quality::Again, 7);
    assert_eq!(card.repetitions, 0);
    assert_eq!(card.interval_days, 1);
    assert_eq!(card.due_day, 8);
    assert!(card.ease_factor < 2.5);
}

#[test]
fn due_cards_filters_by_day() {
    let c1 = Flashcard::new("a", "1", 0);
    let mut c2 = Flashcard::new("b", "2", 0);
    c2.review(Quality::Easy, 0);
    let deck = vec![c1, c2];
    assert_eq!(due_cards(&deck, 2).len(), 1);
    assert_eq!(due_cards(&deck, 10).len(), 2);
}

#[test]
fn encode_decode_round_trip_with_escaping() {
    let deck = vec![
        Flashcard::new("a|b", "line1\nline2\\end", 3),
        Flashcard::new("borrow", "&T or &mut T", 5),
    ];
    let encoded = encode_deck(&deck);
    let decoded = decode_deck(&encoded).unwrap();
    assert_eq!(decoded, deck);
    assert!(decode_deck("only|two").is_err());
}
