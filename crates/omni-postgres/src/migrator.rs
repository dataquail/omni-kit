use crate::client::Database;
use crate::error::{DatabaseErrorKind, DatabaseFailure};
use crate::identifier::identifier;

/// The history table a migration set records itself in unless it names its own.
pub const DEFAULT_HISTORY_TABLE: &str = "omni_migrations";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Migration {
    pub id: i32,
    pub name: &'static str,
    pub sql: &'static str,
}

/// An application's migrations, the schemas they create (dropped by a reset) and the table that
/// records which have run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MigrationSet {
    pub migrations: &'static [Migration],
    pub schemas: &'static [&'static str],
    pub history_table: &'static str,
}

impl MigrationSet {
    pub const fn new(migrations: &'static [Migration], schemas: &'static [&'static str]) -> Self {
        Self {
            migrations,
            schemas,
            history_table: DEFAULT_HISTORY_TABLE,
        }
    }

    pub const fn with_history_table(self, history_table: &'static str) -> Self {
        Self {
            history_table,
            ..self
        }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum MigrationError {
    #[error(transparent)]
    Database(#[from] DatabaseFailure),
    #[error("migration \"{id:04}_{name}\" failed: {source}")]
    Failed {
        id: i32,
        name: &'static str,
        #[source]
        source: DatabaseFailure,
    },
}

/// Applies every migration above the recorded high-water mark, all in one transaction, and
/// answers what it applied. A concurrent run that loses the race applies nothing.
pub async fn run_migrations(
    database: &Database,
    set: &MigrationSet,
) -> Result<Vec<(i32, &'static str)>, MigrationError> {
    let history = identifier(set.history_table);

    database
        .batch_execute(&format!(
            "CREATE TABLE IF NOT EXISTS {history} (
  migration_id integer primary key,
  created_at timestamp with time zone not null default now(),
  name text not null
)"
        ))
        .await?;

    database
        .with_transaction(apply_pending(database, set.migrations, &history))
        .await?
}

async fn apply_pending(
    database: &Database,
    migrations: &'static [Migration],
    history: &str,
) -> Result<Vec<(i32, &'static str)>, MigrationError> {
    database
        .batch_execute(&format!("LOCK TABLE {history} IN ACCESS EXCLUSIVE MODE"))
        .await?;

    let (latest,): (i32,) = database
        .row(
            &format!("SELECT coalesce(max(migration_id), 0) FROM {history}"),
            &[],
        )
        .await?;

    let required: Vec<&Migration> = migrations.iter().filter(|m| m.id > latest).collect();

    for migration in &required {
        let recorded = database
            .exec(
                &format!("INSERT INTO {history} (migration_id, name) VALUES ($1, $2)"),
                &[&migration.id, &migration.name],
            )
            .await;

        match recorded {
            Err(DatabaseFailure::Error(error))
                if error.kind == DatabaseErrorKind::UniqueViolation =>
            {
                return Ok(Vec::new());
            }
            other => {
                other?;
            }
        }
    }

    for migration in &required {
        database
            .batch_execute(migration.sql)
            .await
            .map_err(|source| MigrationError::Failed {
                id: migration.id,
                name: migration.name,
                source,
            })?;
    }

    Ok(required.iter().map(|m| (m.id, m.name)).collect())
}

/// Test replay: drops every schema of the set and the history, then applies everything.
pub async fn reset_and_migrate(
    database: &Database,
    set: &MigrationSet,
) -> Result<Vec<(i32, &'static str)>, MigrationError> {
    for schema in set.schemas {
        database
            .batch_execute(&format!(
                "DROP SCHEMA IF EXISTS {} CASCADE",
                identifier(schema)
            ))
            .await?;
    }

    database
        .batch_execute(&format!(
            "DROP TABLE IF EXISTS {}",
            identifier(set.history_table)
        ))
        .await?;

    run_migrations(database, set).await
}
