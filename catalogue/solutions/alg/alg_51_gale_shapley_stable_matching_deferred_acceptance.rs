//! Gale-Shapley deferred acceptance: proposer-optimal matching, receiver-optimal
//! matching via role reversal, and blocking-pair stability verification.

pub fn gale_shapley(proposers_prefs: &[Vec<usize>], receivers_prefs: &[Vec<usize>]) -> Vec<usize> {
    let n = proposers_prefs.len();
    assert_eq!(receivers_prefs.len(), n, "equal market sides expected");
    let mut rank = vec![vec![usize::MAX; n]; n];
    for (r, prefs) in receivers_prefs.iter().enumerate() {
        assert_eq!(prefs.len(), n);
        for (pos, &p) in prefs.iter().enumerate() { rank[r][p] = pos; }
    }
    let mut next = vec![0usize; n];
    let mut receiver_match: Vec<Option<usize>> = vec![None; n];
    let mut free: Vec<usize> = (0..n).rev().collect();
    while let Some(p) = free.pop() {
        if next[p] >= n { continue; }
        let r = proposers_prefs[p][next[p]];
        next[p] += 1;
        match receiver_match[r] {
            None => receiver_match[r] = Some(p),
            Some(old) => {
                if rank[r][p] < rank[r][old] {
                    receiver_match[r] = Some(p);
                    free.push(old);
                } else {
                    free.push(p);
                }
            }
        }
    }
    let mut matching = vec![usize::MAX; n];
    for (r, m) in receiver_match.into_iter().enumerate() {
        if let Some(p) = m { matching[p] = r; }
    }
    matching
}

pub fn receiver_optimal(proposers_prefs: &[Vec<usize>], receivers_prefs: &[Vec<usize>]) -> Vec<usize> {
    let n = proposers_prefs.len();
    let receiver_to_proposer = gale_shapley(receivers_prefs, proposers_prefs);
    let mut proposer_to_receiver = vec![usize::MAX; n];
    for (r, &p) in receiver_to_proposer.iter().enumerate() { proposer_to_receiver[p] = r; }
    proposer_to_receiver
}

fn prefers(prefs: &[usize], a: usize, b: usize) -> bool {
    prefs.iter().position(|&x| x == a).unwrap_or(usize::MAX)
        < prefs.iter().position(|&x| x == b).unwrap_or(usize::MAX)
}

pub fn is_stable(proposers_prefs: &[Vec<usize>], receivers_prefs: &[Vec<usize>], matching: &[usize]) -> bool {
    let n = proposers_prefs.len();
    if matching.len() != n { return false; }
    let mut inverse = vec![usize::MAX; n];
    for (p, &r) in matching.iter().enumerate() {
        if r >= n || inverse[r] != usize::MAX { return false; }
        inverse[r] = p;
    }
    for p in 0..n {
        for &r in &proposers_prefs[p] {
            if r == matching[p] { break; }
            let current = inverse[r];
            if current == usize::MAX || prefers(&receivers_prefs[r], p, current) { return false; }
        }
    }
    true
}
