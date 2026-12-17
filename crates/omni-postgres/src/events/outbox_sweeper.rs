use std::time::Duration;

use crate::Database;
use crate::EventOutboxRow;
use omni_cqrs::{Defect, Envelope};
use omni_unit_of_work::DurableTransport;
use tracing::Instrument;

use crate::events::outbox_tables::{OutboxTables, TableName};

/// Past this many attempts a row is left for an operator rather than retried forever.
pub const OUTBOX_MAX_ATTEMPTS: i32 = 10;
pub const OUTBOX_BATCH_SIZE: i64 = 100;

fn claim_stale_statement(outbox: &TableName) -> String {
    format!(
        "UPDATE {outbox} \
         SET last_attempted_at = now() \
         WHERE (event_id, handler) IN ( \
           SELECT event_id, handler FROM {outbox} \
           WHERE relayed_at IS NULL \
             AND attempts < $1 \
             AND occurred_at <= now() - $2::interval \
             AND (last_attempted_at IS NULL OR last_attempted_at <= now() - $2::interval) \
           ORDER BY occurred_at \
           LIMIT $3 \
           FOR UPDATE SKIP LOCKED \
         ) \
         RETURNING *"
    )
}

pub fn to_envelope(row: EventOutboxRow) -> Envelope {
    Envelope {
        event_id: row.event_id,
        tag: row.tag,
        handler: row.handler,
        occurred_at: row.occurred_at,
        payload: row.payload,
    }
}

/// Claims up to a batch of unrelayed rows older than `stale_after` and re-flushes them; answers
/// how many it claimed. Stamping `last_attempted_at` is the claim that keeps a concurrent sweep
/// off the batch.
pub async fn sweep_outbox(
    database: &Database,
    tables: &OutboxTables,
    transport: &dyn DurableTransport,
    stale_after: Duration,
) -> Result<usize, Defect> {
    async {
        let stale = format!("{} milliseconds", stale_after.as_millis());
        let claimed: Vec<EventOutboxRow> = database
            .rows(
                &claim_stale_statement(&tables.outbox),
                &[&OUTBOX_MAX_ATTEMPTS, &stale, &OUTBOX_BATCH_SIZE],
            )
            .await
            .map_err(Defect::new)?;
        let count = claimed.len();
        let envelopes: Vec<Envelope> = claimed.into_iter().map(to_envelope).collect();
        transport.flush(&envelopes).await?;
        Ok(count)
    }
    .instrument(tracing::info_span!("outbox.sweep"))
    .await
}
