#![forbid(unsafe_code)]
//! What a Cloudflare Worker host adds to the patterns: Cloudflare Queue batching and its
//! domain-event queue and message, the `send_email` binding behind the mail port, and the
//! Hyperdrive connection hand-off. The bindings themselves compile on wasm32 only; the batching
//! and the mailer are tested natively. See `README.md`.

#[cfg(target_arch = "wasm32")]
mod cloudflare_bindings;
mod cloudflare_email_mailer;
mod cloudflare_queue_batches;
mod email_binding;
#[cfg(target_arch = "wasm32")]
mod hyperdrive_connect;

#[cfg(target_arch = "wasm32")]
pub use cloudflare_bindings::{CloudflareDomainEventQueue, CloudflareEmailBinding, WorkerMessage};
pub use cloudflare_email_mailer::CloudflareEmailMailer;
pub use cloudflare_queue_batches::{
    QUEUE_LIMITS, QueueBatches, QueueLimits, send_in_batches, to_queue_batches,
};
pub use email_binding::{EmailBinding, EmailBindingMessage, EmailBindingRefused};
#[cfg(target_arch = "wasm32")]
pub use hyperdrive_connect::{HyperdriveConnect, connect_database};

#[cfg(test)]
mod cloudflare_email_mailer_test;
#[cfg(test)]
mod cloudflare_queue_batches_test;
