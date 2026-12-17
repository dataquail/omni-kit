use std::fmt;

use crate::identifier::identifier;

/// A schema-qualified table, rendered quoted: `"platform"."event_outbox"`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TableName {
    schema: String,
    table: String,
}

impl TableName {
    pub fn new(schema: impl Into<String>, table: impl Into<String>) -> Self {
        Self {
            schema: schema.into(),
            table: table.into(),
        }
    }

    pub fn schema(&self) -> &str {
        &self.schema
    }

    pub fn table(&self) -> &str {
        &self.table
    }
}

impl fmt::Display for TableName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}.{}",
            identifier(&self.schema),
            identifier(&self.table)
        )
    }
}

/// Where durable delivery keeps its rows: the outbox written in the publisher's transaction, the
/// ledger of deliveries, and the Postgres-backed queue. Defaults to `platform.event_*`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OutboxTables {
    pub outbox: TableName,
    pub deliveries: TableName,
    pub queue: TableName,
}

impl Default for OutboxTables {
    fn default() -> Self {
        Self::in_schema("platform")
    }
}

impl OutboxTables {
    /// `event_outbox`, `event_deliveries` and `event_queue` in `schema`.
    pub fn in_schema(schema: &str) -> Self {
        Self {
            outbox: TableName::new(schema, "event_outbox"),
            deliveries: TableName::new(schema, "event_deliveries"),
            queue: TableName::new(schema, "event_queue"),
        }
    }

    /// The DDL that creates the three tables (their schemas must exist), for a migration.
    pub fn create_tables_sql(&self) -> String {
        let Self {
            outbox,
            deliveries,
            queue,
        } = self;
        let outbox_index = identifier(&format!("{}_unrelayed_idx", outbox.table()));
        let queue_index = identifier(&format!("{}_ready_idx", queue.table()));
        format!(
            r#"CREATE TABLE {outbox} (
  "event_id" uuid NOT NULL,
  "handler" text NOT NULL,
  "tag" text NOT NULL,
  "payload" jsonb NOT NULL,
  "occurred_at" timestamp with time zone NOT NULL,
  "relayed_at" timestamp with time zone,
  "attempts" integer NOT NULL DEFAULT 0,
  "last_attempted_at" timestamp with time zone,
  PRIMARY KEY ("event_id", "handler")
);

CREATE INDEX {outbox_index} ON {outbox}("occurred_at")
WHERE "relayed_at" IS NULL;

CREATE TABLE {deliveries} (
  "event_id" uuid NOT NULL,
  "handler" text NOT NULL,
  "delivered_at" timestamp with time zone NOT NULL DEFAULT now(),
  PRIMARY KEY ("event_id", "handler")
);

CREATE TABLE {queue} (
  "event_id" uuid NOT NULL,
  "handler" text NOT NULL,
  "body" jsonb NOT NULL,
  "attempts" integer NOT NULL DEFAULT 0,
  "visible_at" timestamp with time zone NOT NULL DEFAULT now(),
  "enqueued_at" timestamp with time zone NOT NULL DEFAULT now(),
  "dead_lettered_at" timestamp with time zone,
  PRIMARY KEY ("event_id", "handler")
);

CREATE INDEX {queue_index} ON {queue}("visible_at")
WHERE "dead_lettered_at" IS NULL;
"#
        )
    }
}
