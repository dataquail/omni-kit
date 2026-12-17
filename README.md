# omni-kit

The patterns of [omni-template](https://github.com/dataquail/omni-template) as versioned Rust
crates: a typed command/query bus, a unit of work with durable after-commit events, a per-route
authorization DSL, Postgres persistence with a transactional outbox, and the seams that let one
application run as a native process and as a Cloudflare Worker.

| Crate                    | What it is                                                                                            |
| ------------------------ | ----------------------------------------------------------------------------------------------------- |
| `omni-cqrs-core`         | the domain-safe half of the bus: `Event`, `Failure`, `Defect` (serde + thiserror only)                |
| `omni-cqrs`              | the typed bus: `Message`, `command_group!` / `query_group!`, `subset!`, middleware, the event bus      |
| `omni-unit-of-work-core` | `PersistenceUnavailable`, the failure a repository port returns                                       |
| `omni-unit-of-work`      | the unit of work: ambient transaction, savepoints, buffered events, durable delivery (`durable`)      |
| `omni-authz`             | the policy DSL: checks, resource resolvers, the registry                                              |
| `omni-ddd`               | what a domain names: specifications, `branded_id!`, the event vocabulary, `Clock` / `Crypto` / `Mailer` |
| `omni-postgres`          | the client, decoding, errors, transaction driver, outbox / delivery ledger / sweeper, migrator         |
| `omni-runtime`           | host differences: background work, clock, randomness, outbound HTTP                                   |
| `omni-native`            | a native host's Postgres-backed event queue and in-process scheduler                                  |
| `omni-workers`           | a Cloudflare Worker host's Queue batching, email binding and Hyperdrive connection                    |
| `omni-testing`           | an in-memory HTTP client, the per-test database, every crate's fakes                                  |

Each crate's README is its reference; `docs/adr/` records why it is shaped as it is.

## Using it

omni-kit is not on crates.io. Depend on a release tag:

```toml
[workspace.dependencies]
omni-cqrs = { git = "https://github.com/dataquail/omni-kit", tag = "v0.1.0", features = ["opentelemetry"] }
omni-unit-of-work = { git = "https://github.com/dataquail/omni-kit", tag = "v0.1.0", features = ["durable"] }
omni-postgres = { git = "https://github.com/dataquail/omni-kit", tag = "v0.1.0" }
```

Every crate of one tag shares a version, so take them all from the same tag. `CHANGELOG.md` lists
what each release changed; CI runs cargo-semver-checks against the previous tag.

## Developing

The toolchain is pinned in `rust-toolchain.toml` (1.100.1, with clippy, rustfmt and the wasm32
target). No `unsafe`, and no `unwrap` / `expect` / `panic!` / indexing outside tests.

```bash
cargo fmt --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
DATABASE_URL_TEST=postgres://postgres@localhost:5432/omni_kit_test cargo nextest run --workspace --all-features
cargo deny check
```

`DATABASE_URL_TEST` must name a database with `test` in its name, reachable by a role with
`CREATEDB`: the integration tests clone databases from it and never write to it.

## Licence

MIT.
