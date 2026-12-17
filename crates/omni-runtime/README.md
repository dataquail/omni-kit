# `omni-runtime`

Every process-level difference between the hosts a server runs on (ADR-0004), so the code above
is written once:

- `ExecutionContext` and `detached` — background work that outlives a response: a tokio task in a
  process, `waitUntil` in a Worker.
- `SystemClock` and `SystemCrypto` — omni-ddd's `Clock` and `Crypto` over the host's time and
  randomness.
- `HttpClient` — outbound HTTP, as `ReqwestHttpClient` natively and `FetchHttpClient` on wasm32;
  `outbound_http_client()` picks the host's. Redirects are not followed.

It names no database: a host's connection comes from omni-postgres (`Database::connect`, feature `sockets`) or
omni-workers (`connect_database`).
