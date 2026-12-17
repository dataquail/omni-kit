//! In-memory stand-ins for a host's datastore, behind the `testing` feature.

use std::ops::Deref;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use async_trait::async_trait;
use omni_cqrs::EventBus;

use crate::errors::DriverError;
use crate::transaction_driver::TransactionDriver;
use crate::unit_of_work::UnitOfWork;

fn locked<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// What the in-memory driver was asked to do, in order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DriverCall {
    Begin,
    Commit,
    Rollback,
    Savepoint(usize),
    ReleaseSavepoint(usize),
    RollbackToSavepoint(usize),
}

/// A driver that opens no real scope and records every call. Its handle is a scope number.
#[derive(Default)]
pub struct InMemoryDriver {
    calls: Mutex<Vec<DriverCall>>,
    next_scope: AtomicU64,
}

impl InMemoryDriver {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn calls(&self) -> Vec<DriverCall> {
        locked(&self.calls).clone()
    }

    fn note(&self, call: DriverCall) -> Result<(), DriverError> {
        locked(&self.calls).push(call);
        Ok(())
    }
}

#[async_trait]
impl TransactionDriver for Arc<InMemoryDriver> {
    type Handle = u64;

    async fn begin(&self) -> Result<u64, DriverError> {
        self.note(DriverCall::Begin)?;
        Ok(self.next_scope.fetch_add(1, Ordering::SeqCst) + 1)
    }

    async fn commit(&self, _: u64) -> Result<(), DriverError> {
        self.note(DriverCall::Commit)
    }

    async fn rollback(&self, _: u64) -> Result<(), DriverError> {
        self.note(DriverCall::Rollback)
    }

    async fn savepoint(&self, _: &u64, depth: usize) -> Result<(), DriverError> {
        self.note(DriverCall::Savepoint(depth))
    }

    async fn release_savepoint(&self, _: &u64, depth: usize) -> Result<(), DriverError> {
        self.note(DriverCall::ReleaseSavepoint(depth))
    }

    async fn rollback_to_savepoint(&self, _: &u64, depth: usize) -> Result<(), DriverError> {
        self.note(DriverCall::RollbackToSavepoint(depth))
    }
}

/// A driver whose every scope fails the way a host adapter would report it.
pub struct FailingDriver(pub DriverError);

#[async_trait]
impl TransactionDriver for FailingDriver {
    type Handle = ();

    async fn begin(&self) -> Result<(), DriverError> {
        Err(self.0.clone())
    }

    async fn commit(&self, (): ()) -> Result<(), DriverError> {
        Err(self.0.clone())
    }

    async fn rollback(&self, (): ()) -> Result<(), DriverError> {
        Err(self.0.clone())
    }

    async fn savepoint(&self, (): &(), _: usize) -> Result<(), DriverError> {
        Err(self.0.clone())
    }

    async fn release_savepoint(&self, (): &(), _: usize) -> Result<(), DriverError> {
        Err(self.0.clone())
    }

    async fn rollback_to_savepoint(&self, (): &(), _: usize) -> Result<(), DriverError> {
        Err(self.0.clone())
    }
}

/// The real boundary over the in-memory driver: real re-entrancy, real after-commit ordering,
/// real discard-on-rollback, no datastore. Derefs to the [`UnitOfWork`] a use case is given.
pub struct PassThroughUnitOfWork {
    unit_of_work: UnitOfWork,
    driver: Arc<InMemoryDriver>,
}

impl Default for PassThroughUnitOfWork {
    fn default() -> Self {
        let driver = Arc::new(InMemoryDriver::new());
        Self {
            unit_of_work: UnitOfWork::new(Arc::clone(&driver)),
            driver,
        }
    }
}

impl PassThroughUnitOfWork {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn unit_of_work(&self) -> UnitOfWork {
        self.unit_of_work.clone()
    }

    /// An event bus whose after-commit subscriptions wait for this boundary's commit.
    pub fn event_bus(&self) -> EventBus {
        self.unit_of_work.event_bus_builder().build()
    }

    pub fn driver(&self) -> &InMemoryDriver {
        &self.driver
    }
}

impl Deref for PassThroughUnitOfWork {
    type Target = UnitOfWork;

    fn deref(&self) -> &UnitOfWork {
        &self.unit_of_work
    }
}

#[cfg(feature = "durable")]
mod durable;
#[cfg(feature = "durable")]
pub use durable::{InMemoryDeliveryLedger, Phase, RecordingTransport};
