# `omni-testing`

One dev-dependency for a test composition root:

- `http` — `InMemoryClient` serves an axum `Router` in memory (`Router::oneshot`):
  `client.request(Method::POST, "/todos/:id").path("id", id).payload(&body).send::<T>()`, with
  headers, query strings, raw bodies and the full response when a test needs them.
  `ErrorResponse::decode_tagged::<E>(tag, status)` reads a `{"_tag": …}` error body.
- `database` — omni-postgres's per-test database.
- `fakes` — `FixedClock`, `CryptoFake`, `MailerFake`.
- `cqrs`, `unit_of_work` — the buses' recording doubles, `check_serializable`, and the unit of
  work over an in-memory driver.
