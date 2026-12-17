use crate::Database;
use async_trait::async_trait;
use omni_unit_of_work::{DeliveryLedger, PersistenceUnavailable};
use uuid::Uuid;

use crate::events::outbox_tables::OutboxTables;

/// Claims over the deliveries table (`platform.event_deliveries` unless told otherwise), in the
/// delivering unit of work's transaction.
#[derive(Clone)]
pub struct DeliveryLedgerLive {
    database: Database,
    claim: String,
}

impl DeliveryLedgerLive {
    pub fn new(database: Database) -> Self {
        Self::with_tables(database, &OutboxTables::default())
    }

    pub fn with_tables(database: Database, tables: &OutboxTables) -> Self {
        let claim = format!(
            "INSERT INTO {} (event_id, handler) \
             VALUES ($1, $2) ON CONFLICT DO NOTHING RETURNING event_id",
            tables.deliveries
        );
        Self { database, claim }
    }
}

#[async_trait]
impl DeliveryLedger for DeliveryLedgerLive {
    // The port has no defect channel; `deliver_once` turns any error here into the delivery's
    // defect, so a permanent failure is carried with its message and ends the same way.
    async fn claim(&self, event_id: Uuid, handler: &str) -> Result<bool, PersistenceUnavailable> {
        self.database
            .rows::<(Uuid,)>(&self.claim, &[&event_id, &handler])
            .await
            .map(|claimed| claimed.len() == 1)
            .map_err(|failure| PersistenceUnavailable::new(failure.to_string()))
    }
}
