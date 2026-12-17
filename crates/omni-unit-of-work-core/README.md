# `omni-unit-of-work-core`

The runtime-free half of `omni-unit-of-work`: `PersistenceUnavailable` and nothing else, on `serde` and
`thiserror` alone, so a domain port can name it (through a kernel crate) without tokio or `omni-cqrs`.
`omni-unit-of-work` re-exports it as `omni_unit_of_work::PersistenceUnavailable`.
