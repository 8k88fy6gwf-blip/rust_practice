use super::*;

#[test]
fn passive_book_best_prices_and_spread() {
    let mut book = OrderBook::new();
    assert_eq!(book.best_bid(), None);
    book.limit_order(1, Side::Buy, 99, 10);
    book.limit_order(2, Side::Buy, 100, 5);
    book.limit_order(3, Side::Sell, 102, 7);
    book.limit_order(4, Side::Sell, 101, 4);
    assert_eq!(book.best_bid(), Some(100));
    assert_eq!(book.best_ask(), Some(101));
    assert_eq!(book.spread(), Some(1));
    assert_eq!(book.level_qty(Side::Buy, 99), 10);
    assert_eq!(book.order_count(), 4);
    assert_eq!(book.total_qty(), 26);
}

#[test]
fn crossing_limit_orders_trade_at_resting_price_and_rest_remainder() {
    let mut book = OrderBook::new();
    book.limit_order(1, Side::Sell, 101, 10);
    book.limit_order(2, Side::Sell, 102, 10);
    let trades = book.limit_order(3, Side::Buy, 102, 15);
    assert_eq!(trades.len(), 2);
    assert_eq!(trades[0], Trade { buy_id: 3, sell_id: 1, price: 101, qty: 10 });
    assert_eq!(trades[1], Trade { buy_id: 3, sell_id: 2, price: 102, qty: 5 });
    assert_eq!(book.best_bid(), None);
    assert_eq!(book.level_qty(Side::Buy, 102), 0, "fully filled limit buy does not rest");
    // Now a sell crosses the resting remainder? It was fully filled so book buy side empty.
    assert_eq!(book.best_bid(), None);
    assert_eq!(book.level_qty(Side::Sell, 102), 5);
}

#[test]
fn time_priority_fifo_and_market_orders_and_cancel() {
    let mut book = OrderBook::new();
    book.limit_order(1, Side::Buy, 100, 5);
    book.limit_order(2, Side::Buy, 100, 7);
    book.limit_order(3, Side::Sell, 101, 4);
    let sell = book.market_order(4, Side::Sell, 10);
    assert_eq!(sell.len(), 2);
    assert_eq!(sell[0].buy_id, 1);
    assert_eq!(sell[0].qty, 5);
    assert_eq!(sell[1].buy_id, 2);
    assert_eq!(sell[1].qty, 5);
    assert_eq!(book.level_qty(Side::Buy, 100), 2);
    assert!(book.cancel(2));
    assert!(!book.cancel(2));
    assert_eq!(book.best_bid(), None);
    // Market buy consumes asks across levels; remainder discarded.
    book.limit_order(5, Side::Sell, 105, 3);
    let buy = book.market_order(6, Side::Buy, 10);
    assert_eq!(buy.len(), 2);
    assert_eq!(buy[0].qty, 4);
    assert_eq!(buy[1].qty, 3);
    assert_eq!(book.best_ask(), None);
}
