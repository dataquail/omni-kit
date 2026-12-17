use time::OffsetDateTime;
use uuid::Uuid;

/// One row of the outbox table, decoded by column name.
#[derive(Clone, Debug, PartialEq)]
pub struct EventOutboxRow {
    pub event_id: Uuid,
    pub handler: String,
    pub tag: String,
    pub payload: serde_json::Value,
    pub occurred_at: OffsetDateTime,
    pub relayed_at: Option<OffsetDateTime>,
    pub attempts: i32,
    pub last_attempted_at: Option<OffsetDateTime>,
}

crate::impl_from_row!(EventOutboxRow {
    event_id,
    handler,
    tag,
    payload,
    occurred_at,
    relayed_at,
    attempts,
    last_attempted_at,
});
