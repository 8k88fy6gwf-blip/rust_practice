//! Project 07 — Typestate Protocol & Zero-Cost Builder Library
//!
//! Compile-time checked HTTP request builder using zero-sized marker types and
//! `PhantomData` so `.build()` is only callable once both method and URL are set.

use std::marker::PhantomData;

/// Marker type indicating the HTTP method has not been provided yet.
pub struct NoMethod;
/// Marker type indicating the HTTP method has been provided.
pub struct HasMethod;
/// Marker type indicating the URL has not been provided yet.
pub struct NoUrl;
/// Marker type indicating the URL has been provided.
pub struct HasUrl;

/// Immutable built HTTP request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HttpRequest {
    pub method: String,
    pub url: String,
    pub headers: Vec<(String, String)>,
    pub body: Option<String>,
}

/// Zero-cost typestate builder parameterized by method and URL state markers.
pub struct RequestBuilder<M, U> {
    method: Option<String>,
    url: Option<String>,
    headers: Vec<(String, String)>,
    body: Option<String>,
    _state: PhantomData<(M, U)>,
}

impl RequestBuilder<NoMethod, NoUrl> {
    /// Creates a new unconfigured request builder.
    pub fn new() -> Self {
        todo!("initialize empty RequestBuilder with PhantomData")
    }
}

impl Default for RequestBuilder<NoMethod, NoUrl> {
    fn default() -> Self {
        Self::new()
    }
}

impl<M, U> RequestBuilder<M, U> {
    /// Transitions the builder into the `HasMethod` state.
    pub fn method(self, method: impl Into<String>) -> RequestBuilder<HasMethod, U> {
        todo!("set method and preserve url/headers/body")
    }

    /// Transitions the builder into the `HasUrl` state.
    pub fn url(self, url: impl Into<String>) -> RequestBuilder<M, HasUrl> {
        todo!("set url and preserve method/headers/body")
    }

    /// Appends a request header in any builder state.
    pub fn header(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        todo!("push (key, value) to self.headers")
    }

    /// Sets the optional request body in any builder state.
    pub fn body(mut self, body: impl Into<String>) -> Self {
        todo!("store Some(body.into()) in self.body")
    }
}

impl RequestBuilder<HasMethod, HasUrl> {
    /// Consumes the builder and produces an `HttpRequest`.
    /// Only available when both `method` and `url` have been set.
    pub fn build(self) -> HttpRequest {
        todo!("unwrap method/url guaranteed by typestate markers")
    }
}
