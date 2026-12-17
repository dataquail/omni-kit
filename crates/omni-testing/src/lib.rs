#![forbid(unsafe_code)]
//! The omni-kit test kit, one dependency for a test composition root: an in-memory HTTP client
//! over an axum `Router`, the per-test database, and each pattern crate's fakes. See `README.md`.

pub mod http;

/// The per-test database: a slot of a template migrated once per nextest run.
pub mod database {
    pub use omni_postgres::testing::{
        OUTBOX_MIGRATIONS, OUTBOX_TABLES_SQL, TEST_DATABASE_URL_VARIABLE, migrate_test_database,
        test_database, test_database_config, test_pooled_database, truncate,
    };
}

/// A fixed clock, counting randomness and a recording mailer.
pub mod fakes {
    pub use omni_ddd::testing::{CryptoFake, FixedClock, MailerFake};
}

/// The buses' test doubles and the serializability check.
pub mod cqrs {
    pub use omni_cqrs::testing::*;
}

/// The unit of work over an in-memory driver, and the durable path's recording doubles.
pub mod unit_of_work {
    pub use omni_unit_of_work::testing::*;
}

#[cfg(test)]
mod http_test;
