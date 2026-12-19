//! Design problems: LRU cache, MinStack, Trie, WordDictionary, Twitter, RandomizedSet.

use std::collections::{BTreeMap, HashMap, HashSet};

pub struct LruCache {
    cap: usize,
    tick: u64,
    map: HashMap<i32, (i32, u64)>,
    order: BTreeMap<u64, i32>,
}

impl LruCache {
    pub fn new(capacity: i32) -> Self {
        let cap = capacity.max(0) as usize;
        Self {
            cap,
            tick: 0,
            map: HashMap::new(),
            order: BTreeMap::new(),
        }
    }

    pub fn get(&mut self, key: i32) -> i32 {
        if let Some(&(val, old_tick)) = self.map.get(&key) {
            self.order.remove(&old_tick);
            self.tick += 1;
            self.map.insert(key, (val, self.tick));
            self.order.insert(self.tick, key);
            val
        } else {
            -1
        }
    }

    pub fn put(&mut self, key: i32, value: i32) {
        if self.cap == 0 {
            return;
        }
        if let Some(&(_, old_tick)) = self.map.get(&key) {
            self.order.remove(&old_tick);
        } else if self.map.len() >= self.cap {
            if let Some((&oldest_tick, &old_key)) = self.order.iter().next() {
                self.order.remove(&oldest_tick);
                self.map.remove(&old_key);
            }
        }
        self.tick += 1;
        self.map.insert(key, (value, self.tick));
        self.order.insert(self.tick, key);
    }
}

pub struct MinStack {
    data: Vec<(i32, i32)>,
}

impl MinStack {
    pub fn new() -> Self {
        Self { data: Vec::new() }
    }
    pub fn push(&mut self, val: i32) {
        let min = self.data.last().map_or(val, |&(_, m)| m.min(val));
        self.data.push((val, min));
    }
    pub fn pop(&mut self) {
        self.data.pop();
    }
    pub fn top(&self) -> i32 {
        self.data.last().unwrap().0
    }
    pub fn get_min(&self) -> i32 {
        self.data.last().unwrap().1
    }
}

impl Default for MinStack {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Default)]
struct TrieNode {
    children: HashMap<u8, usize>,
    end: bool,
}

pub struct Trie {
    nodes: Vec<TrieNode>,
}

impl Default for Trie {
    fn default() -> Self {
        Self::new()
    }
}

impl Trie {
    pub fn new() -> Self {
        Self {
            nodes: vec![TrieNode::default()],
        }
    }
    pub fn insert(&mut self, word: String) {
        let mut cur = 0;
        for b in word.bytes() {
            let next = if let Some(&idx) = self.nodes[cur].children.get(&b) {
                idx
            } else {
                let idx = self.nodes.len();
                self.nodes.push(TrieNode::default());
                self.nodes[cur].children.insert(b, idx);
                idx
            };
            cur = next;
        }
        self.nodes[cur].end = true;
    }
    pub fn search(&self, word: String) -> bool {
        self.walk(&word, false)
    }
    pub fn starts_with(&self, prefix: String) -> bool {
        self.walk(&prefix, true)
    }
    fn walk(&self, s: &str, prefix_only: bool) -> bool {
        let mut cur = 0;
        for b in s.bytes() {
            match self.nodes[cur].children.get(&b) {
                Some(&idx) => cur = idx,
                None => return false,
            }
        }
        prefix_only || self.nodes[cur].end
    }
}

pub struct WordDictionary {
    nodes: Vec<TrieNode>,
}

impl Default for WordDictionary {
    fn default() -> Self {
        Self::new()
    }
}

impl WordDictionary {
    pub fn new() -> Self {
        Self {
            nodes: vec![TrieNode::default()],
        }
    }
    pub fn add_word(&mut self, word: String) {
        let mut cur = 0;
        for b in word.bytes() {
            let next = if let Some(&idx) = self.nodes[cur].children.get(&b) {
                idx
            } else {
                let idx = self.nodes.len();
                self.nodes.push(TrieNode::default());
                self.nodes[cur].children.insert(b, idx);
                idx
            };
            cur = next;
        }
        self.nodes[cur].end = true;
    }
    pub fn search(&self, word: String) -> bool {
        let chars: Vec<u8> = word.bytes().collect();
        self.dfs(0, 0, &chars)
    }
    fn dfs(&self, node: usize, pos: usize, chars: &[u8]) -> bool {
        if pos == chars.len() {
            return self.nodes[node].end;
        }
        if chars[pos] == b'.' {
            self.nodes[node]
                .children
                .values()
                .any(|&child| self.dfs(child, pos + 1, chars))
        } else {
            self.nodes[node]
                .children
                .get(&chars[pos])
                .is_some_and(|&child| self.dfs(child, pos + 1, chars))
        }
    }
}

pub struct Twitter {
    time: u64,
    tweets: HashMap<i32, Vec<(u64, i32)>>,
    following: HashMap<i32, HashSet<i32>>,
}

impl Default for Twitter {
    fn default() -> Self {
        Self::new()
    }
}

impl Twitter {
    pub fn new() -> Self {
        Self {
            time: 0,
            tweets: HashMap::new(),
            following: HashMap::new(),
        }
    }
    pub fn post_tweet(&mut self, user_id: i32, tweet_id: i32) {
        self.time += 1;
        self.tweets
            .entry(user_id)
            .or_default()
            .push((self.time, tweet_id));
    }
    pub fn get_news_feed(&self, user_id: i32) -> Vec<i32> {
        let mut all = Vec::new();
        let mut users: Vec<i32> = self
            .following
            .get(&user_id)
            .map(|s| s.iter().copied().collect())
            .unwrap_or_default();
        users.push(user_id);
        for u in users {
            if let Some(ts) = self.tweets.get(&u) {
                all.extend(ts.iter().copied());
            }
        }
        all.sort_unstable_by(|a, b| b.0.cmp(&a.0));
        all.iter().take(10).map(|&(_, id)| id).collect()
    }
    pub fn follow(&mut self, follower_id: i32, followee_id: i32) {
        if follower_id != followee_id {
            self.following
                .entry(follower_id)
                .or_default()
                .insert(followee_id);
        }
    }
    pub fn unfollow(&mut self, follower_id: i32, followee_id: i32) {
        if let Some(s) = self.following.get_mut(&follower_id) {
            s.remove(&followee_id);
        }
    }
}

pub struct RandomizedSet {
    vals: Vec<i32>,
    pos: HashMap<i32, usize>,
    rng: u64,
}

impl Default for RandomizedSet {
    fn default() -> Self {
        Self::new()
    }
}

impl RandomizedSet {
    pub fn new() -> Self {
        Self {
            vals: Vec::new(),
            pos: HashMap::new(),
            rng: 0x1234_5678_9ABC_DEF0,
        }
    }
    pub fn insert(&mut self, val: i32) -> bool {
        if self.pos.contains_key(&val) {
            return false;
        }
        self.pos.insert(val, self.vals.len());
        self.vals.push(val);
        true
    }
    pub fn remove(&mut self, val: i32) -> bool {
        let Some(idx) = self.pos.remove(&val) else {
            return false;
        };
        let last = self.vals.pop().unwrap();
        if idx < self.vals.len() {
            self.vals[idx] = last;
            self.pos.insert(last, idx);
        }
        true
    }
    pub fn get_random(&mut self) -> i32 {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 7;
        self.rng ^= self.rng << 17;
        self.vals[(self.rng as usize) % self.vals.len()]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cache_and_stack() {
        let mut c = LruCache::new(2);
        c.put(1, 1);
        c.put(2, 2);
        assert_eq!(c.get(1), 1);
        c.put(3, 3);
        assert_eq!(c.get(2), -1);
        assert_eq!(c.get(1), 1);

        let mut s = MinStack::new();
        s.push(-2);
        s.push(0);
        s.push(-3);
        assert_eq!(s.get_min(), -3);
        s.pop();
        assert_eq!(s.top(), 0);
        assert_eq!(s.get_min(), -2);
    }

    #[test]
    fn tries() {
        let mut t = Trie::new();
        t.insert("apple".into());
        assert!(t.search("apple".into()));
        assert!(!t.search("app".into()));
        assert!(t.starts_with("app".into()));

        let mut w = WordDictionary::new();
        w.add_word("bad".into());
        w.add_word("dad".into());
        w.add_word("mad".into());
        assert!(!w.search("pad".into()));
        assert!(w.search(".ad".into()));
        assert!(w.search("b..".into()));
    }

    #[test]
    fn twitter_and_randomized() {
        let mut tw = Twitter::new();
        tw.post_tweet(1, 5);
        tw.post_tweet(1, 3);
        tw.follow(1, 2);
        tw.post_tweet(2, 6);
        assert_eq!(tw.get_news_feed(1), vec![6, 3, 5]);
        tw.unfollow(1, 2);
        assert_eq!(tw.get_news_feed(1), vec![3, 5]);

        let mut rs = RandomizedSet::new();
        assert!(rs.insert(1));
        assert!(!rs.insert(1));
        assert!(rs.insert(2));
        assert!(rs.remove(1));
        assert_eq!(rs.get_random(), 2);
    }
}
