# ADR-0005: omni-kit is extracted from omni-template and distributed by git tag

- Status: Accepted
- Date: 2026-12-17
- Template side: omni-template ADR-0048.

## Context and Problem Statement

omni-template (an owned starter a software factory extends) carried its patterns — the typed
bus, the unit of work, the authorization DSL, the Postgres outbox and the host seams — as
`crates/libs/*` beside the application. Every project made from the template would fork them.
They belong in one versioned place every project depends on.

## Decision

- **One repository, many crates**, each versioned with the workspace: `omni-cqrs-core`,
  `omni-cqrs`, `omni-unit-of-work-core`, `omni-unit-of-work`, `omni-authz`, `omni-ddd`,
  `omni-postgres`, `omni-runtime`, `omni-native`, `omni-workers`, `omni-testing`.
- **Distribution is by git tag**, not crates.io: a consumer writes
  `omni-cqrs = { git = "https://github.com/dataquail/omni-kit", tag = "v0.1.0" }`. Every crate
  is `publish = false`. A release is a tag plus a GitHub release; CHANGELOG.md says what changed.
- **cargo-semver-checks** runs in CI against the previous tag from v0.1.0 onward. Since nothing is
  published, it names each library package with `-p` and the baseline with `--baseline-rev`.
- **Third-party requirements are carets** (`serde = "1.0.228"`), not exact pins: a library pinned
  exactly forces its pins on every consumer and breaks when a version is yanked. Cargo.lock pins
  what CI builds.
- **Optional weight is behind features**: OpenTelemetry span attributes (`omni-cqrs/opentelemetry`),
  durable after-commit delivery (`omni-unit-of-work/durable`), the mail port (`omni-ddd/mailer`),
  TCP sockets (`omni-postgres/sockets`), and test doubles (`testing` everywhere).
- **Ports stay `#[async_trait]`.** The brief asked for native `async fn` in traits where no `dyn`
  is needed; every port here (`TransactionDriver`, `DomainEventQueue`, `DeliveryLedger`,
  `DurableTransport`, `Mailer`, `HttpClient`, the authz resolvers) is held as `Arc<dyn …>` by the
  composition roots, so none qualifies.

### What moved where, and the deviations from the plan

The plan listed each crate's contents; these are the places the extraction differs, and why.

- **omni-ddd** holds the specification kit, the branded-id macro (`branded_id!`), the event
  vocabulary (re-exported from omni-cqrs-core and omni-unit-of-work-core), the `Clock`, `Crypto`
  and `Mailer` ports, and their fakes (`FixedClock` is the TestClock, `CryptoFake`, `MailerFake`).
  The template's id *types* stay in the template; the macro that makes them moved.
- **omni-runtime names no database.** Connection acquisition moved to where the driver lives:
  `Database::connect` (omni-postgres, `sockets`) natively, `connect_database` (omni-workers) over
  Hyperdrive. `ExecutionContext` stays in omni-runtime: both hosts have one.
- **omni-postgres also holds `CqrsRuntime`** (the composition of the event bus, unit of work and
  outbox relay), with the after-commit runner as an option defaulting to omni-runtime's
  `detached`, and the `DomainEventQueue` port, the in-process queue and the consumer: they are the
  outbox's other half and are host-neutral.
- **Table names are configurable** through `OutboxTables` (outbox, deliveries, queue; default the
  `platform` schema), and the migration history table through `MigrationSet`. The template's own
  migrations stay in the template; omni-postgres runs any `MigrationSet`.
- **The per-test database lives in omni-postgres's `testing` feature**, not omni-testing: omni-postgres's
  own integration tests need it, and a dev-dependency on omni-testing would be a cycle.
  omni-testing re-exports it.
- **omni-testing's HTTP harness is generic** (`request(Method, path)`); the template keeps the
  layer that reads its contracts' endpoint table on top of it.
- **The serializability check stays in omni-cqrs `testing`** (`check_serializable`), next to the
  `Sample` trait it reads; omni-testing re-exports it.

## Consequences

- A fix to a pattern is one release here and a tag bump in each consumer.
- The template's architecture rules can no longer see inside these crates; they hold the
  boundary at the crate graph (allowlists naming the omni-kit crates) and at `deny.toml`'s
  wrappers, and this repository's CI holds the crates themselves.
