//! Project 56: Low-Latency Limit Order Book & Matching Engine
//!
//! Price-time priority matching engine supporting limit order submission,
//! partial/full fills, FIFO queues per price level, and order cancellation.

use std::collections::{BTreeMap, VecDeque};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Bid,
    Ask,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Order {
    pub id: u64,
    pub side: Side,
    pub price: u64,
    pub qty: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Fill {
    pub maker_id: u64,
    pub taker_id: u64,
    pub price: u64,
    pub qty: u64,
}

#[derive(Debug, Default)]
pub struct OrderBook {
    bids: BTreeMap<u64, VecDeque<Order>>,
    asks: BTreeMap<u64, VecDeque<Order>>,
}

impl OrderBook {
    pub fn new() -> Self {
        todo!("initialize empty OrderBook")
    }

    /// Submits a limit order, matching against crossing resting orders in price-time order.
    pub fn submit(&mut self, order: Order) -> Vec<Fill> {
        let _ = order;
        todo!("match crossing liquidity then rest any remaining qty")
    }

    /// Cancels a resting order by ID, returning `true` if found and removed.
    pub fn cancel(&mut self, order_id: u64) -> bool {
        let _ = order_id;
        todo!("remove order from its price level and drop empty levels")
    }

    pub fn best_bid(&self) -> Option<u64> {
        todo!("return highest resting bid price")
    }

    pub fn best_ask(&self) -> Option<u64> {
        todo!("return lowest resting ask price")
    }
}
