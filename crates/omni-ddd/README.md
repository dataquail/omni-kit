# `omni-ddd`

What a domain crate may name, and nothing that could pull a runtime into it: the specification
kit (`Specification`, `Criteria`, `Spec`, `Field`), the `branded_id!` macro, the event and failure
vocabulary (`DomainEvent`, `Failure`, `Defect`, `PersistenceUnavailable`, re-exported from the two
`-core` crates) and the `Clock` and `Crypto` ports. Time and randomness are passed into domain
operations, never read; these ports are how a use case gets them.

```rust
omni_ddd::branded_id!(UserId, OrganizationId);
```

Each id is a `Uuid` newtype with serde as a bare string, `FromStr`, `Display` and `ScalarValue`, so
it can appear in a specification.

## Features

- `mailer` — the async `Mailer` port (`MailMessage`, `MailDeliveryError`). A domain crate leaves it
  off, so no port of its own can send mail.
- `testing` — `FixedClock` (the test clock), `CryptoFake` (counting randomness) and, with
  `mailer`, `MailerFake` (records what it was asked to send).
