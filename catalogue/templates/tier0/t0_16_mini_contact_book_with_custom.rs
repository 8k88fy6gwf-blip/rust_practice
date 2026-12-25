//! Project 0.16: Mini Contact Book with Custom Search Traits.
//!
//! Store contacts and query them using a custom `Matcher` trait (`&dyn Matcher`)
//! as well as generic predicate closures (`impl Fn(&Contact) -> bool`).

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Contact {
    pub name: String,
    pub email: String,
    pub tags: Vec<String>,
}

/// Custom trait for pluggable contact search filters.
pub trait Matcher {
    fn matches(&self, contact: &Contact) -> bool;
}

pub struct TagMatcher {
    pub tag: String,
}

impl Matcher for TagMatcher {
    fn matches(&self, contact: &Contact) -> bool {
        let _ = contact;
        todo!()
    }
}

pub struct DomainMatcher {
    pub domain: String,
}

impl Matcher for DomainMatcher {
    fn matches(&self, contact: &Contact) -> bool {
        let _ = contact;
        todo!()
    }
}

#[derive(Debug, Default)]
pub struct ContactBook {
    contacts: Vec<Contact>,
}

impl ContactBook {
    pub fn new() -> Self {
        todo!()
    }

    pub fn add(&mut self, contact: Contact) {
        let _ = contact;
        todo!()
    }

    pub fn len(&self) -> usize {
        todo!()
    }

    pub fn is_empty(&self) -> bool {
        todo!()
    }

    /// Filter using a dynamically dispatched `&dyn Matcher`.
    pub fn search_with(&self, matcher: &dyn Matcher) -> Vec<&Contact> {
        let _ = matcher;
        todo!()
    }

    /// Filter using a statically dispatched closure predicate.
    pub fn filter(&self, pred: impl Fn(&Contact) -> bool) -> Vec<&Contact> {
        let _ = pred;
        todo!()
    }

    /// Return all contacts sorted by name (case-insensitive ASCII).
    pub fn sorted_by_name(&self) -> Vec<&Contact> {
        todo!()
    }
}
