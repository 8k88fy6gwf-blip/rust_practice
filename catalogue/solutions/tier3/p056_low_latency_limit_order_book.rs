//! Project 56: Low-Latency Limit Order Book & Matching Engine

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
        Self::default()
    }

    /// Submits a limit order, matching against crossing resting orders in price-time order.
    pub fn submit(&mut self, mut order: Order) -> Vec<Fill> {
        let mut fills = Vec::new();
        if order.qty == 0 {
            return fills;
        }
        match order.side {
            Side::Bid => {
                while order.qty > 0 {
                    let Some(&best_ask) = self.asks.keys().next() else {
                        break;
                    };
                    if best_ask > order.price {
                        break;
                    }
                    let remove_level = {
                        let queue = self.asks.get_mut(&best_ask).unwrap();
                        while order.qty > 0 {
                            let Some(maker) = queue.front_mut() else {
                                break;
                            };
                            let traded = order.qty.min(maker.qty);
                            fills.push(Fill {
                                maker_id: maker.id,
                                taker_id: order.id,
                                price: maker.price,
                                qty: traded,
                            });
                            order.qty -= traded;
                            maker.qty -= traded;
                            if maker.qty == 0 {
                                queue.pop_front();
                            }
                        }
                        queue.is_empty()
                    };
                    if remove_level {
                        self.asks.remove(&best_ask);
                    }
                }
                if order.qty > 0 {
                    self.bids.entry(order.price).or_default().push_back(order);
                }
            }
            Side::Ask => {
                while order.qty > 0 {
                    let Some(&best_bid) = self.bids.keys().next_back() else {
                        break;
                    };
                    if best_bid < order.price {
                        break;
                    }
                    let remove_level = {
                        let queue = self.bids.get_mut(&best_bid).unwrap();
                        while order.qty > 0 {
                            let Some(maker) = queue.front_mut() else {
                                break;
                            };
                            let traded = order.qty.min(maker.qty);
                            fills.push(Fill {
                                maker_id: maker.id,
                                taker_id: order.id,
                                price: maker.price,
                                qty: traded,
                            });
                            order.qty -= traded;
                            maker.qty -= traded;
                            if maker.qty == 0 {
                                queue.pop_front();
                            }
                        }
                        queue.is_empty()
                    };
                    if remove_level {
                        self.bids.remove(&best_bid);
                    }
                }
                if order.qty > 0 {
                    self.asks.entry(order.price).or_default().push_back(order);
                }
            }
        }
        fills
    }

    /// Cancels a resting order by ID, returning `true` if found and removed.
    pub fn cancel(&mut self, order_id: u64) -> bool {
        for book in [&mut self.bids, &mut self.asks] {
            let mut empty_price = None;
            for (&price, queue) in book.iter_mut() {
                if let Some(pos) = queue.iter().position(|o| o.id == order_id) {
                    queue.remove(pos);
                    if queue.is_empty() {
                        empty_price = Some(price);
                    }
                    if let Some(p) = empty_price {
                        book.remove(&p);
                    }
                    return true;
                }
            }
        }
        false
    }

    pub fn best_bid(&self) -> Option<u64> {
        self.bids.keys().next_back().copied()
    }

    pub fn best_ask(&self) -> Option<u64> {
        self.asks.keys().next().copied()
    }
}
