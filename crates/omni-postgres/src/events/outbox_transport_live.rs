use std::collections::HashSet;
use std::sync::Arc;

use crate::{Database, SqlParam, jsonb};
use async_trait::async_trait;
use omni_cqrs::{Defect, Envelope};
use omni_unit_of_work::DurableTransport;
use uuid::Uuid;

use crate::events::domain_event_queue::DomainEventQueue;
use crate::events::outbox_tables::{OutboxTables, TableName};

const COLUMNS_PER_ROW: usize = 5;

fn record_attempt_statement(outbox: &TableName, relayed: bool) -> String {
    let relayed_at = if relayed { "now()" } else { "NULL" };
    format!(
        "UPDATE {outbox} \
         SET attempts = attempts + 1, last_attempted_at = now(), relayed_at = {relayed_at} \
         WHERE event_id = $1 AND handler = $2"
    )
}

/// The transactional outbox (`platform.event_outbox` unless told otherwise): `enqueue` writes one
/// row per envelope in the publisher's transaction; `flush` relays them through the queue after
/// commit and records each attempt, stamping `relayed_at` on those the queue took.
pub struct OutboxTransportLive {
    database: Database,
    queue: Arc<dyn DomainEventQueue>,
    outbox: TableName,
    relayed: String,
    not_relayed: String,
}

impl OutboxTransportLive {
    pub fn new(database: Database, queue: Arc<dyn DomainEventQueue>) -> Self {
        Self::with_tables(database, queue, &OutboxTables::default())
    }

    pub fn with_tables(
        database: Database,
        queue: Arc<dyn DomainEventQueue>,
        tables: &OutboxTables,
    ) -> Self {
        Self {
            database,
            queue,
            outbox: tables.outbox.clone(),
            relayed: record_attempt_statement(&tables.outbox, true),
            not_relayed: record_attempt_statement(&tables.outbox, false),
        }
    }

    async fn record_attempt(&self, envelope: &Envelope, relayed: bool) -> Result<(), Defect> {
        let statement = if relayed {
            &self.relayed
        } else {
            &self.not_relayed
        };
        self.database
            .exec(statement, &[&envelope.event_id, &envelope.handler])
            .await
            .map(|_| ())
            .map_err(Defect::new)
    }
}

fn insert_statement(outbox: &TableName, rows: usize) -> String {
    let values: Vec<String> = (0..rows)
        .map(|row| {
            let first = row * COLUMNS_PER_ROW + 1;
            format!(
                "(${}, ${}, ${}, ${}, ${})",
                first,
                first + 1,
                first + 2,
                first + 3,
                first + 4
            )
        })
        .collect();
    format!(
        "INSERT INTO {outbox} (event_id, handler, tag, payload, occurred_at) VALUES {}",
        values.join(", ")
    )
}

#[async_trait]
impl DurableTransport for OutboxTransportLive {
    async fn enqueue(&self, envelopes: &[Envelope]) -> Result<(), Defect> {
        if envelopes.is_empty() {
            return Ok(());
        }
        let payloads = envelopes
            .iter()
            .map(|envelope| jsonb(&envelope.payload))
            .collect::<Result<Vec<_>, _>>()
            .map_err(Defect::new)?;
        let mut params: Vec<&dyn SqlParam> = Vec::with_capacity(envelopes.len() * COLUMNS_PER_ROW);
        for (envelope, payload) in envelopes.iter().zip(&payloads) {
            params.push(&envelope.event_id);
            params.push(&envelope.handler);
            params.push(&envelope.tag);
            params.push(payload);
            params.push(&envelope.occurred_at);
        }
        self.database
            .exec(&insert_statement(&self.outbox, envelopes.len()), &params)
            .await
            .map(|_| ())
            .map_err(Defect::new)
    }

    async fn flush(&self, envelopes: &[Envelope]) -> Result<(), Defect> {
        if envelopes.is_empty() {
            return Ok(());
        }
        let unsent: HashSet<(Uuid, String)> = self
            .queue
            .send(envelopes)
            .await
            .into_iter()
            .map(|envelope| (envelope.event_id, envelope.handler))
            .collect();
        for envelope in envelopes {
            let relayed = !unsent.contains(&(envelope.event_id, envelope.handler.clone()));
            self.record_attempt(envelope, relayed).await?;
        }
        Ok(())
    }
}
