//! Project 0.16: Mini Contact Book with Custom Search Traits — Reference Solution.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Contact {
    pub name: String,
    pub email: String,
    pub tags: Vec<String>,
}

pub trait Matcher {
    fn matches(&self, contact: &Contact) -> bool;
}

pub struct TagMatcher {
    pub tag: String,
}

impl Matcher for TagMatcher {
    fn matches(&self, contact: &Contact) -> bool {
        contact
            .tags
            .iter()
            .any(|t| t.eq_ignore_ascii_case(&self.tag))
    }
}

pub struct DomainMatcher {
    pub domain: String,
}

impl Matcher for DomainMatcher {
    fn matches(&self, contact: &Contact) -> bool {
        contact
            .email
            .rsplit_once('@')
            .map(|(_, d)| d.eq_ignore_ascii_case(&self.domain))
            .unwrap_or(false)
    }
}

#[derive(Debug, Default)]
pub struct ContactBook {
    contacts: Vec<Contact>,
}

impl ContactBook {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add(&mut self, contact: Contact) {
        self.contacts.push(contact);
    }

    pub fn len(&self) -> usize {
        self.contacts.len()
    }

    pub fn is_empty(&self) -> bool {
        self.contacts.is_empty()
    }

    pub fn search_with(&self, matcher: &dyn Matcher) -> Vec<&Contact> {
        self.contacts.iter().filter(|c| matcher.matches(c)).collect()
    }

    pub fn filter(&self, pred: impl Fn(&Contact) -> bool) -> Vec<&Contact> {
        self.contacts.iter().filter(|c| pred(c)).collect()
    }

    pub fn sorted_by_name(&self) -> Vec<&Contact> {
        let mut refs: Vec<&Contact> = self.contacts.iter().collect();
        refs.sort_by_key(|c| c.name.to_ascii_lowercase());
        refs
    }
}
