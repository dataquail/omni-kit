#![forbid(unsafe_code)]
//! What a native host adds to the patterns: a Postgres-backed domain-event queue with the same
//! retry and dead-letter budget as a Cloudflare Queue, and an in-process scheduler for crons.
//! See `README.md`.

mod postgres_domain_event_queue_live;
mod scheduler;

pub use postgres_domain_event_queue_live::{
    PostgresDomainEventQueueLive, PostgresQueueMessage, QUEUE_BATCH_SIZE, QUEUE_LEASE,
    QUEUE_MAX_RETRIES, QueueConsumer, QueuePass, consume_postgres_queue,
};
pub use scheduler::every;

#[cfg(test)]
#[cfg(feature = "testing")]
mod postgres_domain_event_queue_live_integration_test;
#[cfg(test)]
mod scheduler_test;
