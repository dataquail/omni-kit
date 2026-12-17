#![forbid(unsafe_code)]
//! Postgres for the omni-kit patterns: a pooled client over a host-supplied connection source,
//! explicit row decoding and typed parameters, the error vocabulary and its translation, the
//! transaction driver behind the unit of work, spec-to-SQL, a migrator, and durable
//! after-commit delivery (`events`). See `README.md`.

mod client;
mod config;
mod connection;
pub mod cqrs_runtime;
mod criteria_to_sql;
mod decode;
mod error;
pub mod events;
mod identifier;
pub mod migrator;
mod outbox_row;
mod params;
mod scope;
#[cfg(feature = "sockets")]
mod sockets;
#[cfg(feature = "testing")]
pub mod testing;
mod transaction_driver_live;
mod translate;

pub use client::Database;
pub use config::{Config, PoolSettings, StatementMode, requires_tls};
pub use connection::{Connect, ConnectError, ConnectFuture};
pub use criteria_to_sql::{
    ColumnMap, SqlValue, UnmappedCriteriaField, WhereFragment, criteria_to_where,
};
pub use decode::FromRow;
pub use error::{
    DatabaseDefect, DatabaseError, DatabaseErrorKind, DatabaseFailure, DatabaseUnavailable,
    map_pool_error, map_sql_error,
};
pub use identifier::identifier;
pub use outbox_row::EventOutboxRow;
pub use params::{
    Jsonb, SqlParam, StaticPgType, TextArray, UuidArray, jsonb, text_array, uuid_array,
};
pub use scope::{ConnectionScope, Savepoint, Transaction};
#[cfg(feature = "sockets")]
pub use sockets::SocketConnect;
pub use transaction_driver_live::{PgScope, TransactionDriverLive};
pub use translate::{translate_database_errors, translate_persistence_unavailable};

pub use tokio_postgres::types::{FromSql, ToSql, Type};
pub use tokio_postgres::{Error as PgError, Row};

#[cfg(test)]
mod client_integration_test;
#[cfg(test)]
mod config_test;
#[cfg(test)]
mod criteria_to_sql_test;
#[cfg(test)]
mod error_test;
#[cfg(test)]
mod fixtures;
#[cfg(test)]
mod migrator_integration_test;
#[cfg(test)]
mod params_test;
#[cfg(test)]
mod pooler_integration_test;
#[cfg(test)]
mod scope_integration_test;
#[cfg(all(test, feature = "sockets"))]
mod sockets_integration_test;
#[cfg(all(test, feature = "sockets"))]
mod sockets_test;
#[cfg(test)]
mod test_fixtures;
#[cfg(test)]
mod transaction_driver_live_integration_test;
#[cfg(test)]
mod translate_test;
