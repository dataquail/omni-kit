//! The durable slice of a composition root: one unit of work, one event bus, the outbox.

mod runtime;

pub use runtime::{CqrsRuntime, CqrsRuntimeOptions, EventQueue};

#[cfg(test)]
mod cqrs_runtime_test;
