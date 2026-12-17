use std::collections::HashSet;
use std::sync::Mutex;

use async_trait::async_trait;
use omni_cqrs::{Defect, Envelope};
use uuid::Uuid;

use super::locked;
use crate::durable::{DeliveryLedger, DurableTransport};
use crate::errors::PersistenceUnavailable;
use crate::unit_of_work::in_unit_of_work;

/// When a transport call ran, relative to the transaction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    InTransaction,
    AfterCommit,
}

fn phase() -> Phase {
    if in_unit_of_work() {
        Phase::InTransaction
    } else {
        Phase::AfterCommit
    }
}

/// A transport that keeps what it is handed and when; it delivers nothing. A test that wants
/// delivery hands a flushed envelope to `deliver_once` itself.
#[derive(Default)]
pub struct RecordingTransport {
    enqueued: Mutex<Vec<(Phase, Envelope)>>,
    flushed: Mutex<Vec<(Phase, Envelope)>>,
    failing_flush: Option<String>,
}

impl RecordingTransport {
    pub fn new() -> Self {
        Self::default()
    }

    /// A transport whose flush always fails with this message.
    pub fn failing_flush(message: impl Into<String>) -> Self {
        Self {
            failing_flush: Some(message.into()),
            ..Self::default()
        }
    }

    pub fn enqueued(&self) -> Vec<(Phase, Envelope)> {
        locked(&self.enqueued).clone()
    }

    pub fn flushed(&self) -> Vec<(Phase, Envelope)> {
        locked(&self.flushed).clone()
    }
}

#[async_trait]
impl DurableTransport for RecordingTransport {
    async fn enqueue(&self, envelopes: &[Envelope]) -> Result<(), Defect> {
        let when = phase();
        locked(&self.enqueued).extend(envelopes.iter().cloned().map(|envelope| (when, envelope)));
        Ok(())
    }

    async fn flush(&self, envelopes: &[Envelope]) -> Result<(), Defect> {
        if let Some(message) = &self.failing_flush {
            return Err(Defect::msg(message.clone()));
        }
        let when = phase();
        locked(&self.flushed).extend(envelopes.iter().cloned().map(|envelope| (when, envelope)));
        Ok(())
    }
}

/// A ledger held in memory. Its claims survive a rolled-back unit of work, which a real one's
/// must not — so it proves a redelivery is skipped, and nothing about a retry after a failure.
#[derive(Default)]
pub struct InMemoryDeliveryLedger {
    claimed: Mutex<HashSet<(Uuid, String)>>,
}

impl InMemoryDeliveryLedger {
    pub fn new() -> Self {
        Self::default()
    }
}

#[async_trait]
impl DeliveryLedger for InMemoryDeliveryLedger {
    async fn claim(&self, event_id: Uuid, handler: &str) -> Result<bool, PersistenceUnavailable> {
        Ok(locked(&self.claimed).insert((event_id, handler.to_owned())))
    }
}
