//! Starter for price-time priority order book.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side { Buy, Sell }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Trade { pub buy_id: u64, pub sell_id: u64, pub price: i64, pub qty: u64 }
#[derive(Debug, Clone, Default)]
pub struct OrderBook { bids: std::collections::BTreeMap<i64, std::collections::VecDeque<(u64, u64)>>, asks: std::collections::BTreeMap<i64, std::collections::VecDeque<(u64, u64)>> }
impl OrderBook {
    pub fn new() -> Self { todo!() }
    pub fn best_bid(&self) -> Option<i64> { todo!() }
    pub fn best_ask(&self) -> Option<i64> { todo!() }
    pub fn spread(&self) -> Option<i64> { todo!() }
    pub fn level_qty(&self, side: Side, price: i64) -> u64 { todo!() }
    pub fn total_qty(&self) -> u64 { todo!() }
    pub fn order_count(&self) -> usize { todo!() }
    pub fn limit_order(&mut self, id: u64, side: Side, price: i64, qty: u64) -> Vec<Trade> { todo!() }
    pub fn market_order(&mut self, id: u64, side: Side, qty: u64) -> Vec<Trade> { todo!() }
    pub fn cancel(&mut self, id: u64) -> bool { todo!() }
}
