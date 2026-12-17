# `omni-workers`

What a Cloudflare Worker host adds to the patterns (ADR-0004):

- `send_in_batches` / `to_queue_batches` — split envelopes into Cloudflare Queue `sendBatch`
  calls within `QUEUE_LIMITS` (message count and bytes).
- `EmailBinding` and `CloudflareEmailMailer` — omni-ddd's `Mailer` over the `send_email` binding.
- On wasm32 only: `CloudflareDomainEventQueue` (omni-postgres's `DomainEventQueue` over a Queue
  producer), `CloudflareEmailBinding`, `WorkerMessage` (a received message, acked or retried by
  the consumer) and `connect_database` — a `Database` over one socket to Hyperdrive.

The batching and the mailer compile and are tested natively; the bindings need the Worker.
