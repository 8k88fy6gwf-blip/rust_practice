//! Price-time priority limit order book with limit/market orders and cancellations.

use std::collections::{BTreeMap, VecDeque};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side { Buy, Sell }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Resting { id: u64, qty: u64 }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Trade { pub buy_id: u64, pub sell_id: u64, pub price: i64, pub qty: u64 }

#[derive(Debug, Clone, Default)]
pub struct OrderBook {
    bids: BTreeMap<i64, VecDeque<Resting>>,
    asks: BTreeMap<i64, VecDeque<Resting>>,
}

impl OrderBook {
    pub fn new() -> Self { Self::default() }
    pub fn best_bid(&self) -> Option<i64> { self.bids.keys().next_back().copied() }
    pub fn best_ask(&self) -> Option<i64> { self.asks.keys().next().copied() }
    pub fn spread(&self) -> Option<i64> { Some(self.best_ask()? - self.best_bid()?) }
    pub fn level_qty(&self, side: Side, price: i64) -> u64 {
        let book = match side { Side::Buy => &self.bids, Side::Sell => &self.asks };
        book.get(&price).map_or(0, |q| q.iter().map(|o| o.qty).sum())
    }
    pub fn total_qty(&self) -> u64 {
        self.bids.values().chain(self.asks.values()).flatten().map(|o| o.qty).sum()
    }
    pub fn order_count(&self) -> usize {
        self.bids.values().chain(self.asks.values()).map(|q| q.len()).sum()
    }
    fn match_buy(&mut self, incoming_id: u64, limit: Option<i64>, mut qty: u64) -> Vec<Trade> {
        let mut trades = Vec::new();
        while qty > 0 {
            let Some(&ask) = self.asks.keys().next() else { break; };
            if limit.map_or(false, |l| ask > l) { break; }
            let resting = self.asks.get_mut(&ask).unwrap().pop_front().unwrap();
            let fill = qty.min(resting.qty);
            trades.push(Trade { buy_id: incoming_id, sell_id: resting.id, price: ask, qty: fill });
            qty -= fill;
            if resting.qty > fill {
                self.asks.get_mut(&ask).unwrap().push_front(Resting { id: resting.id, qty: resting.qty - fill });
                break;
            }
            if self.asks.get(&ask).map_or(false, |q| q.is_empty()) { self.asks.remove(&ask); }
        }
        trades
    }
    fn match_sell(&mut self, incoming_id: u64, limit: Option<i64>, mut qty: u64) -> Vec<Trade> {
        let mut trades = Vec::new();
        while qty > 0 {
            let Some((&bid, _)) = self.bids.iter().next_back() else { break; };
            if limit.map_or(false, |l| bid < l) { break; }
            let resting = self.bids.get_mut(&bid).unwrap().pop_front().unwrap();
            let fill = qty.min(resting.qty);
            trades.push(Trade { buy_id: resting.id, sell_id: incoming_id, price: bid, qty: fill });
            qty -= fill;
            if resting.qty > fill {
                self.bids.get_mut(&bid).unwrap().push_front(Resting { id: resting.id, qty: resting.qty - fill });
                break;
            }
            if self.bids.get(&bid).map_or(false, |q| q.is_empty()) { self.bids.remove(&bid); }
        }
        trades
    }
    fn rest(&mut self, id: u64, side: Side, price: i64, qty: u64) {
        if qty == 0 { return; }
        match side {
            Side::Buy => self.bids.entry(price).or_default().push_back(Resting { id, qty }),
            Side::Sell => self.asks.entry(price).or_default().push_back(Resting { id, qty }),
        }
    }
    pub fn limit_order(&mut self, id: u64, side: Side, price: i64, qty: u64) -> Vec<Trade> {
        if qty == 0 { return Vec::new(); }
        match side {
            Side::Buy => {
                let trades = self.match_buy(id, Some(price), qty);
                let filled: u64 = trades.iter().map(|t| t.qty).sum();
                self.rest(id, Side::Buy, price, qty - filled);
                trades
            }
            Side::Sell => {
                let trades = self.match_sell(id, Some(price), qty);
                let filled: u64 = trades.iter().map(|t| t.qty).sum();
                self.rest(id, Side::Sell, price, qty - filled);
                trades
            }
        }
    }
    pub fn market_order(&mut self, id: u64, side: Side, qty: u64) -> Vec<Trade> {
        match side {
            Side::Buy => self.match_buy(id, None, qty),
            Side::Sell => self.match_sell(id, None, qty),
        }
    }
    pub fn cancel(&mut self, id: u64) -> bool {
        for book in [&mut self.bids, &mut self.asks] {
            let mut empty_keys = Vec::new();
            for (&price, level) in book.iter_mut() {
                if let Some(pos) = level.iter().position(|o| o.id == id) {
                    level.remove(pos);
                    if level.is_empty() { empty_keys.push(price); }
                    for k in empty_keys { book.remove(&k); }
                    return true;
                }
            }
        }
        false
    }
}


#[cfg(test)]
mod tests {
    use super::*;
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

}
