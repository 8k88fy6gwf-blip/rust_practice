#[test]
fn matches_in_price_time_priority() {
    let mut book = OrderBook::new();
    assert!(book.submit(Order { id: 1, side: Side::Ask, price: 100, qty: 10 }).is_empty());
    assert!(book.submit(Order { id: 2, side: Side::Ask, price: 100, qty: 5 }).is_empty());
    assert!(book.submit(Order { id: 3, side: Side::Ask, price: 99, qty: 7 }).is_empty());
    assert_eq!(book.best_ask(), Some(99));

    let fills = book.submit(Order { id: 4, side: Side::Bid, price: 100, qty: 12 });
    assert_eq!(
        fills,
        vec![
            Fill { maker_id: 3, taker_id: 4, price: 99, qty: 7 },
            Fill { maker_id: 1, taker_id: 4, price: 100, qty: 5 },
        ]
    );
    assert_eq!(book.best_ask(), Some(100));
    assert_eq!(book.best_bid(), None);
}

#[test]
fn resting_remainder_updates_bbo() {
    let mut book = OrderBook::new();
    book.submit(Order { id: 1, side: Side::Bid, price: 50, qty: 4 });
    let fills = book.submit(Order { id: 2, side: Side::Ask, price: 48, qty: 10 });
    assert_eq!(fills, vec![Fill { maker_id: 1, taker_id: 2, price: 50, qty: 4 }]);
    assert_eq!(book.best_bid(), None);
    assert_eq!(book.best_ask(), Some(48));
}

#[test]
fn cancel_removes_order_and_empty_level() {
    let mut book = OrderBook::new();
    book.submit(Order { id: 10, side: Side::Bid, price: 101, qty: 5 });
    assert_eq!(book.best_bid(), Some(101));
    assert!(book.cancel(10));
    assert!(!book.cancel(10));
    assert_eq!(book.best_bid(), None);
}
