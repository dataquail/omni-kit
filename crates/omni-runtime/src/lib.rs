#![forbid(unsafe_code)]
//! Every difference between the hosts a server runs on: spawning, background work that outlives
//! a response, the clock and randomness, and outbound HTTP. A process runs on tokio; a Cloudflare
//! Worker has no runtime of its own. Code above this crate is written once for both. See
//! `README.md`.

mod detach;
mod execution_context;
#[cfg(target_arch = "wasm32")]
mod fetch_http_client;
mod http_client;
#[cfg(not(target_arch = "wasm32"))]
mod reqwest_http_client;
mod system_clock;
mod system_crypto;

use std::sync::Arc;

pub use detach::detached;
pub use execution_context::ExecutionContext;
#[cfg(target_arch = "wasm32")]
pub use fetch_http_client::FetchHttpClient;
pub use http_client::{HttpClient, HttpClientError};
#[cfg(not(target_arch = "wasm32"))]
pub use reqwest_http_client::ReqwestHttpClient;
pub use system_clock::SystemClock;
pub use system_crypto::SystemCrypto;

/// The host's own outbound HTTP: reqwest in a process, the global `fetch` in a Worker.
#[cfg(not(target_arch = "wasm32"))]
pub fn outbound_http_client() -> Result<Arc<dyn HttpClient>, HttpClientError> {
    Ok(Arc::new(ReqwestHttpClient::new()?))
}

#[cfg(target_arch = "wasm32")]
pub fn outbound_http_client() -> Result<Arc<dyn HttpClient>, HttpClientError> {
    Ok(Arc::new(FetchHttpClient::global()))
}

#[cfg(test)]
mod detach_test;
#[cfg(test)]
mod execution_context_test;
#[cfg(all(test, not(target_arch = "wasm32")))]
mod lib_test;
#[cfg(test)]
mod reqwest_http_client_test;
#[cfg(test)]
mod system_clock_test;
#[cfg(test)]
mod system_crypto_test;
