# `omni-native`

What a native process adds to the patterns:

- `PostgresDomainEventQueueLive` — the `DomainEventQueue` as a table (`platform.event_queue` by
  default; `with_tables` takes omni-postgres's `OutboxTables`). One row per envelope and handler,
  so a resend is a no-op. `consume_postgres_queue` claims a batch of `QUEUE_BATCH_SIZE` with
  `FOR UPDATE SKIP LOCKED` under a `QUEUE_LEASE`, hands it to omni-postgres's
  `consume_domain_events`, deletes acked rows, backs off retried ones and dead-letters a message
  past `QUEUE_MAX_RETRIES` in place — the budget a Cloudflare Queue has.
- `every(period, shutdown, job)` — an in-process cron: each run delays the next instead of
  overlapping it, and the loop ends on the shutdown signal.

The `testing` feature runs the integration tests, which need `DATABASE_URL_TEST`.
