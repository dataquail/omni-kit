# Changelog

Every crate in this repository shares one version. Distribution is by git tag (ADR-0005).

## v0.1.0 — 2026-12-17

First release, extracted from omni-template's `crates/libs/*`, `runtime`, and the generic parts of
its `database`, `kernel` and `platform-infra` crates (ADR-0005 records each deviation).

- `omni-cqrs`, `omni-cqrs-core`: the typed bus. OpenTelemetry span attributes are behind the
  `opentelemetry` feature.
- `omni-unit-of-work`, `omni-unit-of-work-core`: the unit of work. Durable after-commit delivery is
  behind the `durable` feature.
- `omni-authz`: the policy DSL.
- `omni-ddd`: the specification kit, `branded_id!`, the event vocabulary and the clock, crypto and
  mailer ports, with fakes behind `testing`.
- `omni-postgres`: the client, decoding, error translation, transaction driver, outbox,
  delivery ledger, sweeper, consumer, `CqrsRuntime` and migrator. Outbox table names
  (`OutboxTables`) and the migration history table (`MigrationSet`) are configurable.
- `omni-runtime`, `omni-native`, `omni-workers`: the host seams and the two hosts' additions.
- `omni-testing`: the in-memory HTTP client and re-exports of every crate's test doubles.
