//! A client over a served `Router` with no socket: each request is handed to the router with
//! `oneshot`, so a test exercises the production routing, extractors and error mapping in memory.

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{HeaderMap, Method, Request, StatusCode, header};
use serde::Serialize;
use serde::de::DeserializeOwned;
use tower::ServiceExt;

/// A whole response: status, headers and body.
#[derive(Debug, Clone)]
pub struct RawResponse {
    pub status: u16,
    pub headers: HeaderMap,
    pub body: String,
}

/// A response that was not a success: its status and raw body.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ErrorResponse {
    pub status: u16,
    pub body: String,
}

impl ErrorResponse {
    /// The body decoded as `E`, when the status is `status` and the body's `_tag` is `tag`.
    pub fn decode_tagged<E: DeserializeOwned>(&self, tag: &str, status: u16) -> Option<E> {
        let body: serde_json::Value = serde_json::from_str(&self.body).ok()?;
        let tagged = body.get("_tag").and_then(serde_json::Value::as_str) == Some(tag);
        (self.status == status && tagged)
            .then(|| serde_json::from_value(body).ok())
            .flatten()
    }
}

#[derive(Clone)]
pub struct InMemoryClient {
    router: Router,
}

impl InMemoryClient {
    pub fn new(router: Router) -> Self {
        Self { router }
    }

    /// A request to `path`, whose `:name` segments are filled by [`InMemoryRequest::path`].
    pub fn request(&self, method: Method, path: &str) -> InMemoryRequest {
        InMemoryRequest {
            router: self.router.clone(),
            label: format!("{method} {path}"),
            method,
            template: path.to_owned(),
            path: Vec::new(),
            query: Vec::new(),
            headers: Vec::new(),
            payload: None,
            raw_body: None,
        }
    }
}

pub struct InMemoryRequest {
    router: Router,
    label: String,
    method: Method,
    template: String,
    path: Vec<(String, String)>,
    query: Vec<(String, String)>,
    headers: Vec<(String, String)>,
    payload: Option<String>,
    raw_body: Option<String>,
}

fn percent_encode(value: &str) -> String {
    value
        .bytes()
        .map(|byte| match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                char::from(byte).to_string()
            }
            other => format!("%{other:02X}"),
        })
        .collect()
}

fn scalar(value: &serde_json::Value) -> String {
    match value {
        serde_json::Value::String(text) => text.clone(),
        other => other.to_string(),
    }
}

#[expect(
    clippy::panic,
    reason = "a request the test cannot build is a broken test, not a result"
)]
impl InMemoryRequest {
    /// The name a failure message gives this request (`METHOD path` until set).
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    /// A request header, such as the `Cookie` or `Authorization` a browser or CLI sends.
    pub fn header(mut self, name: &str, value: impl Into<String>) -> Self {
        self.headers.push((name.to_owned(), value.into()));
        self
    }

    pub fn path(mut self, key: &str, value: impl ToString) -> Self {
        self.path.push((key.to_owned(), value.to_string()));
        self
    }

    /// Form-encodes the fields of `params`; a null field is left out.
    pub fn query(mut self, params: &impl Serialize) -> Self {
        let Ok(serde_json::Value::Object(fields)) = serde_json::to_value(params) else {
            panic!("{}: the query must encode as an object", self.label);
        };
        self.query.extend(
            fields
                .iter()
                .filter(|(_, value)| !value.is_null())
                .map(|(key, value)| (key.clone(), scalar(value))),
        );
        self
    }

    /// A JSON body.
    pub fn payload(mut self, payload: &impl Serialize) -> Self {
        match serde_json::to_string(payload) {
            Ok(body) => self.payload = Some(body),
            Err(error) => panic!("{}: the payload does not encode: {error}", self.label),
        }
        self
    }

    /// A body sent as is, with no content type: what a webhook sender posts for a signature check.
    pub fn raw_body(mut self, body: impl Into<String>) -> Self {
        self.raw_body = Some(body.into());
        self
    }

    fn uri(&self) -> String {
        let path = self
            .template
            .split('/')
            .map(|segment| match segment.strip_prefix(':') {
                Some(key) => match self.path.iter().find(|(name, _)| name == key) {
                    Some((_, value)) => percent_encode(value),
                    None => panic!("{}: no value for path parameter :{key}", self.label),
                },
                None => segment.to_owned(),
            })
            .collect::<Vec<_>>()
            .join("/");
        if self.query.is_empty() {
            return path;
        }
        let query: Vec<String> = self
            .query
            .iter()
            .map(|(key, value)| format!("{}={}", percent_encode(key), percent_encode(value)))
            .collect();
        format!("{path}?{}", query.join("&"))
    }

    /// The raw response: status and body.
    pub async fn send_raw(self) -> (u16, String) {
        let response = self.send_response().await;
        (response.status, response.body)
    }

    /// The whole response, headers included.
    pub async fn send_response(self) -> RawResponse {
        let mut request = Request::builder()
            .method(self.method.clone())
            .uri(self.uri());
        for (name, value) in &self.headers {
            request = request.header(name, value);
        }
        let body = match self.payload {
            Some(json) => {
                request = request.header(header::CONTENT_TYPE, "application/json");
                Body::from(json)
            }
            None => self.raw_body.map_or_else(Body::empty, Body::from),
        };
        let request = match request.body(body) {
            Ok(request) => request,
            Err(error) => panic!("{}: {error}", self.label),
        };
        let response = match self.router.oneshot(request).await {
            Ok(response) => response,
            Err(infallible) => match infallible {},
        };
        let status = response.status();
        let headers = response.headers().clone();
        let bytes = match to_bytes(response.into_body(), usize::MAX).await {
            Ok(bytes) => bytes,
            Err(error) => panic!("{}: the body did not arrive: {error}", self.label),
        };
        RawResponse {
            status: status.as_u16(),
            headers,
            body: String::from_utf8_lossy(&bytes).into_owned(),
        }
    }

    /// The decoded success body, or the error response.
    pub async fn send<T: DeserializeOwned>(self) -> Result<T, ErrorResponse> {
        let label = self.label.clone();
        let (status, body) = self.send_raw().await;
        if status != StatusCode::OK.as_u16() {
            return Err(ErrorResponse { status, body });
        }
        match serde_json::from_str(&body) {
            Ok(decoded) => Ok(decoded),
            Err(error) => panic!("{label}: the success body {body:?} does not decode: {error}"),
        }
    }

    /// A void success (an empty 200), or the error response.
    pub async fn send_empty(self) -> Result<(), ErrorResponse> {
        let (status, body) = self.send_raw().await;
        if status == StatusCode::OK.as_u16() && body.is_empty() {
            Ok(())
        } else {
            Err(ErrorResponse { status, body })
        }
    }
}
