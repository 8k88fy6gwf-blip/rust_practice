//! Minimal RDF-style triple store with pattern queries and transitive closure.

use std::collections::{BTreeSet, HashSet, VecDeque};

#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Triple { pub subject: String, pub predicate: String, pub object: String }

#[derive(Debug, Clone, Default)]
pub struct TripleStore { triples: Vec<Triple> }

impl TripleStore {
    pub fn new() -> Self { Self::default() }
    pub fn add(&mut self, subject: &str, predicate: &str, object: &str) {
        let t = Triple { subject: subject.into(), predicate: predicate.into(), object: object.into() };
        if !self.triples.contains(&t) { self.triples.push(t); }
    }
    pub fn query(&self, s: Option<&str>, p: Option<&str>, o: Option<&str>) -> Vec<Triple> {
        self.triples.iter().filter(|t| {
            s.map_or(true, |x| t.subject == x)
                && p.map_or(true, |x| t.predicate == x)
                && o.map_or(true, |x| t.object == x)
        }).cloned().collect()
    }
    pub fn subjects(&self) -> BTreeSet<String> {
        self.triples.iter().map(|t| t.subject.clone()).chain(self.triples.iter().map(|t| t.object.clone())).collect()
    }
    /// All (start, reachable) pairs via one or more edges with `predicate`.
    pub fn transitive_closure(&self, predicate: &str) -> BTreeSet<(String, String)> {
        let mut out = BTreeSet::new();
        for start in self.subjects() {
            let mut seen: HashSet<String> = HashSet::new();
            let mut queue: VecDeque<String> = VecDeque::new();
            for t in &self.triples {
                if t.subject == start && t.predicate == predicate && seen.insert(t.object.clone()) {
                    queue.push_back(t.object.clone());
                    out.insert((start.clone(), t.object.clone()));
                }
            }
            while let Some(node) = queue.pop_front() {
                for t in &self.triples {
                    if t.subject == node && t.predicate == predicate && seen.insert(t.object.clone()) {
                        out.insert((start.clone(), t.object.clone()));
                        queue.push_back(t.object.clone());
                    }
                }
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pattern_queries_and_deduplication() {
        let mut kg = TripleStore::new();
        kg.add("rust", "is_a", "language");
        kg.add("rust", "is_a", "language");
        kg.add("cargo", "part_of", "rust");
        assert_eq!(kg.query(None, Some("is_a"), None).len(), 1);
        assert_eq!(kg.query(Some("cargo"), None, None)[0].object, "rust");
        assert_eq!(kg.query(None, None, Some("rust")).len(), 1);
    }

    #[test]
    fn transitive_closure_handles_paths_and_cycles() {
        let mut kg = TripleStore::new();
        for (s, o) in [("a", "b"), ("b", "c"), ("c", "d"), ("d", "a"), ("x", "a")] {
            kg.add(s, "links", o);
        }
        let closure = kg.transitive_closure("links");
        assert!(closure.contains(&("a".into(), "d".into())));
        assert!(closure.contains(&("a".into(), "a".into())));
        assert!(closure.contains(&("x".into(), "c".into())));
        assert!(!closure.contains(&("d".into(), "x".into())));
    }
}
