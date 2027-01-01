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
