# `omni-postgres`

Postgres for the omni-kit patterns. The only crate that names the driver (`tokio-postgres`) and
the pool (`deadpool`); everything above speaks `Database`.

- **Client.** `Database` is a pool over clients a `Connect` opens. The `sockets` feature supplies
  `SocketConnect` (tokio + rustls) and `Database::connect(&config)`; a host without sockets hands in a
  `Connect` of its own (omni-workers' Hyperdrive socket). `Config::new(url)` carries the URL and pool settings; `requires_tls`
  says whether it needs TLS. Behind a transaction-mode pooler, `behind_transaction_pooler(true)` makes every statement unnamed.
- **Statements.** Explicit SQL with typed parameters (`SqlParam`, `jsonb`, `uuid_array`,
  `text_array`), decoded explicitly: `rows::<T>`, `maybe_row`, `row`, `exec`. `FromRow` (or
  `impl_from_row!`) decodes a row; a row that does not decode is a defect.
- **Errors.** `DatabaseFailure` is `Error` (a unique or FK violation, with the constraint),
  `Unavailable` (transient) or `Defect`. `translate_database_errors` and
  `translate_persistence_unavailable` turn it into the `Failure<E>` a port returns.
- **Transactions.** `TransactionDriverLive` is omni-unit-of-work's `TransactionDriver`: the open
  transaction is task-local, and any `Database` call inside it joins it. A nested scope is a
  savepoint.
- **Specifications.** `criteria_to_where(criteria, &ColumnMap)` compiles an omni-ddd
  specification to a `WHERE` fragment and its parameters.
- **Durable after-commit delivery** (`events`). `OutboxTransportLive` writes envelopes to the
  outbox in the publisher's transaction and relays them after commit through a
  `DomainEventQueue`; `consume_domain_events` delivers each once behind `DeliveryLedgerLive`;
  `sweep_outbox` re-relays rows a failed relay left. `InProcessDomainEventQueueLive` is the queue
  for tests and single-process hosts. Table names are `OutboxTables`, defaulting to the
  `platform` schema; `OutboxTables::create_tables_sql()` is their DDL.
- **`CqrsRuntime`** composes the event bus, the unit of work and the outbox relay once for a
  composition root.
- **Migrator.** `run_migrations(&db, &MigrationSet)` applies forward-only SQL migrations in
  order and records them in the set's history table (default `omni_migrations`);
  `reset_and_migrate` drops the set's schemas first.

## Features

- `sockets` — tokio TCP with rustls; native hosts only.
- `testing` — the per-test database (`test_database(&MIGRATIONS)`): each nextest run migrates one
  template database, and each test process claims a slot cloned from it under an advisory lock.
  `DATABASE_URL_TEST` names the database the others are created from; it must name a database
  with `test` in its name and a role with `CREATEDB`.
