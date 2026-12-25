//! Project 07 — Typestate Protocol & Zero-Cost Builder Library — Reference Solution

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
        Self {
            method: None,
            url: None,
            headers: Vec::new(),
            body: None,
            _state: PhantomData,
        }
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
        RequestBuilder {
            method: Some(method.into()),
            url: self.url,
            headers: self.headers,
            body: self.body,
            _state: PhantomData,
        }
    }

    /// Transitions the builder into the `HasUrl` state.
    pub fn url(self, url: impl Into<String>) -> RequestBuilder<M, HasUrl> {
        RequestBuilder {
            method: self.method,
            url: Some(url.into()),
            headers: self.headers,
            body: self.body,
            _state: PhantomData,
        }
    }

    /// Appends a request header in any builder state.
    pub fn header(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.headers.push((key.into(), value.into()));
        self
    }

    /// Sets the optional request body in any builder state.
    pub fn body(mut self, body: impl Into<String>) -> Self {
        self.body = Some(body.into());
        self
    }
}

impl RequestBuilder<HasMethod, HasUrl> {
    /// Consumes the builder and produces an `HttpRequest`.
    /// Only available when both `method` and `url` have been set.
    pub fn build(self) -> HttpRequest {
        HttpRequest {
            method: self.method.expect("typestate guarantees method"),
            url: self.url.expect("typestate guarantees url"),
            headers: self.headers,
            body: self.body,
        }
    }
}
