# ADR-0004: Host differences live in omni-runtime and omni-workers

- Status: Accepted
- Date: 2026-12-17
- Origin: the library half of omni-template ADR-0045 (the runtime facade). The template's native
  binary and its deployment stay in the template.

## Context and Problem Statement

The same application runs as a Cloudflare Worker (wasm32, no tokio runtime, a connection handed
in by Hyperdrive) and as a native process (tokio, a socket pool, background tasks). The patterns
crates must work under both without each growing its own `cfg(target_arch)` branches, or a host
difference ends up in every crate.

## Decision

- **omni-runtime owns the process-level differences**: background work that outlives a response
  (`ExecutionContext`, `detached`), the system clock and randomness behind omni-ddd's `Clock` and
  `Crypto` ports, and outbound HTTP (`ReqwestHttpClient` natively, `FetchHttpClient` in a Worker,
  both behind `HttpClient`).
- **omni-workers owns what only a Worker has**: Cloudflare Queue batches, the `send_email`
  binding and its mailer, and — on wasm32 — the socket to Hyperdrive (`connect_database`) and the
  bindings themselves (`CloudflareDomainEventQueue`, `CloudflareEmailBinding`, `WorkerMessage`).
- **omni-native owns what only a process has**: the Postgres-backed domain-event queue
  (`platform.event_queue` by default, claimed `FOR UPDATE SKIP LOCKED` under a lease) and the
  interval scheduler (`every`).
- **The pattern crates take a seam instead of a cfg.** omni-unit-of-work keeps no host knowledge:
  a host that can detach work hands `run_after_commit_with` a runner, and without one the
  reactions run inline. omni-postgres's pool opens clients through a `Connect`; its `sockets`
  feature opens them over tokio with rustls, and without it the host hands one in.
- `cfg(target_arch)` appears in omni-runtime and omni-workers only. A consumer's own rule can then
  refuse it everywhere but its Worker entrypoint, as omni-template's `target-cfg-only-in-runtime`
  does.

## Consequences

- A new host is a new crate beside omni-native and omni-workers over the same seams; no pattern
  crate changes.
- CI clippies the crates that target wasm32 for `wasm32-unknown-unknown` without `--all-features`,
  since `sockets` pulls in tokio's networking, which does not build there.
