#![forbid(unsafe_code)]
//! What a domain crate may name: the specification kit, branded ids, the event and failure
//! vocabulary, and the clock and randomness ports. See `README.md`.

mod ids;
mod ports;
mod specification;

#[cfg(any(test, feature = "testing"))]
pub mod testing;

pub use omni_cqrs_core::Event;
pub use omni_cqrs_core::Event as DomainEvent;
pub use omni_cqrs_core::{Defect, DefectMessage, Failure};
pub use omni_unit_of_work_core::PersistenceUnavailable;
pub use ports::clock::Clock;
pub use ports::crypto::Crypto;
#[cfg(feature = "mailer")]
pub use ports::mailer::{MailDeliveryError, MailMessage, Mailer};
pub use specification::{Criteria, Field, Nullable, Scalar, ScalarValue, Spec, Specification};

#[doc(hidden)]
pub mod __private {
    pub use serde;
    pub use uuid;
}

#[cfg(test)]
mod ids_test;
#[cfg(test)]
#[cfg(feature = "mailer")]
mod ready_executor;
#[cfg(test)]
mod specification_test;
