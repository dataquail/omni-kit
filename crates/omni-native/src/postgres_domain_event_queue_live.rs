use std::sync::{Mutex, PoisonError};
use std::time::Duration;

use async_trait::async_trait;
use omni_cqrs::{Defect, Envelope, EventBus, UnhandledFailures};
use omni_postgres::events::{OutboxTables, TableName};
use omni_postgres::{Database, FromRow, PgError, Row, SqlParam, jsonb};
use omni_unit_of_work::{DeliveryLedger, UnitOfWork};
use uuid::Uuid;

use omni_postgres::events::DomainEventQueue;
use omni_postgres::events::{QueueMessage, consume_domain_events, report_dead_letters};

/// The Worker's queue settings, so both hosts give a failing reaction the same chances.
pub const QUEUE_BATCH_SIZE: i64 = 10;
pub const QUEUE_MAX_RETRIES: u32 = 10;

/// How long a claimed message stays invisible to other consumers before it is offered again.
pub const QUEUE_LEASE: Duration = Duration::from_secs(300);

struct QueueStatements {
    send: String,
    claim: String,
    ack: String,
    retry: String,
    dead_letter: String,
}

impl QueueStatements {
    fn for_table(queue: &TableName) -> Self {
        Self {
            send: format!(
                "INSERT INTO {queue} (event_id, handler, body) \
                 VALUES ($1, $2, $3) ON CONFLICT (event_id, handler) DO NOTHING"
            ),
            claim: format!(
                "UPDATE {queue} AS queue \
                 SET attempts = queue.attempts + 1, visible_at = now() + make_interval(secs => $2) \
                 FROM (SELECT event_id, handler FROM {queue} \
                       WHERE dead_lettered_at IS NULL AND visible_at <= now() \
                       ORDER BY visible_at LIMIT $1 FOR UPDATE SKIP LOCKED) AS ready \
                 WHERE queue.event_id = ready.event_id AND queue.handler = ready.handler \
                 RETURNING queue.event_id, queue.handler, queue.body, queue.attempts"
            ),
            ack: format!("DELETE FROM {queue} WHERE event_id = $1 AND handler = $2"),
            retry: format!(
                "UPDATE {queue} \
                 SET visible_at = now() + make_interval(secs => $3) WHERE event_id = $1 AND handler = $2"
            ),
            dead_letter: format!(
                "UPDATE {queue} \
                 SET dead_lettered_at = now() WHERE event_id = $1 AND handler = $2"
            ),
        }
    }
}

/// The native host's queue over the queue table (`platform.event_queue` unless told otherwise):
/// `send` writes a row per envelope (a resent envelope is one row), and
/// [`consume_postgres_queue`] claims, delivers and settles them.
pub struct PostgresDomainEventQueueLive {
    database: Database,
    statements: QueueStatements,
}

impl PostgresDomainEventQueueLive {
    pub fn new(database: Database) -> Self {
        Self::with_tables(database, &OutboxTables::default())
    }

    pub fn with_tables(database: Database, tables: &OutboxTables) -> Self {
        Self {
            database,
            statements: QueueStatements::for_table(&tables.queue),
        }
    }
}

#[async_trait]
impl DomainEventQueue for PostgresDomainEventQueueLive {
    async fn send(&self, envelopes: &[Envelope]) -> Vec<Envelope> {
        let mut unsent = Vec::new();
        for envelope in envelopes {
            let sent = match jsonb(envelope) {
                Ok(body) => self
                    .database
                    .exec(
                        &self.statements.send,
                        &[&envelope.event_id, &envelope.handler, &body],
                    )
                    .await
                    .is_ok(),
                Err(_) => false,
            };
            if !sent {
                unsent.push(envelope.clone());
            }
        }
        unsent
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Decision {
    Ack,
    Retry(u64),
}

/// A claimed row; the consumer's `ack` / `retry` are recorded and applied once the batch is done.
pub struct PostgresQueueMessage {
    id: String,
    event_id: Uuid,
    handler: String,
    body: serde_json::Value,
    attempts: u32,
    decision: Mutex<Option<Decision>>,
}

impl FromRow for PostgresQueueMessage {
    fn from_row(row: &Row) -> Result<Self, PgError> {
        let event_id: Uuid = row.try_get(0)?;
        let handler: String = row.try_get(1)?;
        let attempts: i32 = row.try_get(3)?;
        Ok(Self {
            id: format!("{event_id}/{handler}"),
            event_id,
            handler,
            body: row.try_get(2)?,
            attempts: u32::try_from(attempts).unwrap_or_default(),
            decision: Mutex::new(None),
        })
    }
}

impl PostgresQueueMessage {
    fn decide(&self, decision: Decision) {
        *self.decision.lock().unwrap_or_else(PoisonError::into_inner) = Some(decision);
    }

    fn decision(&self) -> Option<Decision> {
        *self.decision.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl QueueMessage for PostgresQueueMessage {
    fn id(&self) -> &str {
        &self.id
    }

    fn body(&self) -> &serde_json::Value {
        &self.body
    }

    fn attempts(&self) -> u32 {
        self.attempts
    }

    fn ack(&self) {
        self.decide(Decision::Ack);
    }

    fn retry(&self, delay_seconds: u64) {
        self.decide(Decision::Retry(delay_seconds));
    }
}

/// What one pass over the queue did.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct QueuePass {
    pub claimed: usize,
    pub acked: usize,
    pub retried: usize,
    pub dead_lettered: usize,
}

/// What a consumer pass reaches: the runtime's delivery pieces and the queue's database.
pub struct QueueConsumer<'a> {
    pub database: &'a Database,
    pub tables: &'a OutboxTables,
    pub bus: &'a EventBus,
    pub unit_of_work: &'a UnitOfWork,
    pub ledger: &'a dyn DeliveryLedger,
    pub failures: &'a dyn UnhandledFailures,
}

/// Claims up to a batch of ready messages, delivers them as the Worker's consumer does, and
/// settles each: acked rows are deleted, retried ones wait out their delay, and a message that
/// has used up its retries is dead-lettered and reported. A message left undecided reappears
/// when its lease runs out.
pub async fn consume_postgres_queue(consumer: QueueConsumer<'_>) -> Result<QueuePass, Defect> {
    let statements = QueueStatements::for_table(&consumer.tables.queue);
    let lease = QUEUE_LEASE.as_secs_f64();
    let messages: Vec<PostgresQueueMessage> = consumer
        .database
        .rows(&statements.claim, &[&QUEUE_BATCH_SIZE, &lease])
        .await
        .map_err(Defect::new)?;
    consume_domain_events(
        consumer.bus,
        consumer.unit_of_work,
        consumer.ledger,
        &messages,
    )
    .await;

    let mut pass = QueuePass {
        claimed: messages.len(),
        ..QueuePass::default()
    };
    let mut dead = Vec::new();
    for message in messages {
        let key: [&dyn SqlParam; 2] = [&message.event_id, &message.handler];
        match message.decision() {
            Some(Decision::Ack) => {
                exec(consumer.database, &statements.ack, &key).await?;
                pass.acked += 1;
            }
            Some(Decision::Retry(_)) if message.attempts > QUEUE_MAX_RETRIES => {
                exec(consumer.database, &statements.dead_letter, &key).await?;
                pass.dead_lettered += 1;
                dead.push(message);
            }
            Some(Decision::Retry(delay)) => {
                let delay = Duration::from_secs(delay).as_secs_f64();
                exec(
                    consumer.database,
                    &statements.retry,
                    &[&message.event_id, &message.handler, &delay],
                )
                .await?;
                pass.retried += 1;
            }
            None => {}
        }
    }
    report_dead_letters(consumer.failures, &dead);
    Ok(pass)
}

async fn exec(database: &Database, sql: &str, params: &[&dyn SqlParam]) -> Result<(), Defect> {
    database
        .exec(sql, params)
        .await
        .map(|_| ())
        .map_err(Defect::new)
}
