//! Second-price (Vickrey) auction and truthful-bidding utility checks.

#[derive(Debug, Clone, PartialEq)]
pub struct AuctionResult { pub winner: Option<usize>, pub payment: f64 }

pub fn second_price_auction(bids: &[f64], reserve: f64) -> AuctionResult {
    let valid: Vec<(usize, f64)> = bids.iter().enumerate()
        .filter(|(_, &b)| b >= reserve && b > 0.0)
        .map(|(i, &b)| (i, b)).collect();
    if valid.is_empty() { return AuctionResult { winner: None, payment: 0.0 }; }
    let mut sorted = valid.clone();
    sorted.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap().then(a.0.cmp(&b.0)));
    let (winner, _) = sorted[0];
    let second = if sorted.len() > 1 { sorted[1].1 } else { reserve };
    AuctionResult { winner: Some(winner), payment: second.max(reserve) }
}

/// Utility of bidding `bid` in a second-price auction against `competitor_max`.
pub fn vickrey_bidder_utility(bid: f64, value: f64, competitor_max: f64, reserve: f64) -> f64 {
    if bid >= reserve && bid > competitor_max {
        value - competitor_max.max(reserve)
    } else {
        0.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vickrey_pays_second_highest_or_reserve() {
        let r = second_price_auction(&[5.0, 12.0, 9.0], 1.0);
        assert_eq!(r, AuctionResult { winner: Some(1), payment: 9.0 });
        let single = second_price_auction(&[4.0], 2.5);
        assert_eq!(single, AuctionResult { winner: Some(0), payment: 2.5 });
        let none = second_price_auction(&[1.0, 2.0], 5.0);
        assert_eq!(none.winner, None);
    }

    #[test]
    fn truthful_bidding_maximizes_utility() {
        let value = 10.0;
        let competitor = 7.0;
        let reserve = 2.0;
        let truthful = vickrey_bidder_utility(value, value, competitor, reserve);
        assert!((truthful - 3.0).abs() < 1e-12);
        for bid in [0.0, 5.0, 7.5, 9.0, 20.0] {
            assert!(vickrey_bidder_utility(bid, value, competitor, reserve) <= truthful + 1e-12);
        }
    }
}
