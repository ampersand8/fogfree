# ADR-0004: Rust worker architecture and repository layout

- **Status:** Proposed
- **Date:** 2026-12-12
- **Related:** REQ-0001, ADR-0002, ADR-0003 (Q13: workers only)

## Context

Rust runs only as background workers that write to PocketBase (Q13). The work
is a pipeline with different cadences: webcam ingestion (every ~15 min in
daylight), classification (batched), fog-top estimation, forecast ingestion
(every 3 h, matching ICON-CH1 runs) and map-layer rendering.

## Options considered

1. **One binary, in-process scheduler** (tokio + a cron-style scheduler). One
   process to deploy next to PocketBase; jobs share config, HTTP clients and
   logging. A crash stops all jobs (mitigated by systemd restart).
2. **One binary with subcommands, scheduled by systemd timers.** Each run is a
   short-lived process; the OS does scheduling, retries and logging. Pipeline
   state lives entirely in PocketBase.
3. **Separate binaries / services per job.** Most isolation, most ops overhead.

## Decision

**Option 1** (chosen by Simon). A single long-running `fogfree` binary
(`fogfree run`) schedules its jobs in-process with `tokio-cron-scheduler`:
`ingest-webcams`, `classify`, `estimate-fogtop`, `ingest-forecast`,
`render-layers`, ... Each job is idempotent and driven by state in PocketBase.
The same jobs are also exposed as subcommands (`fogfree job <name>`) so they can
be run once by hand for debugging. The process runs as one systemd service with
`Restart=on-failure`.

Repository layout (monorepo):

```text
workers/                 Cargo workspace
  crates/core/           domain types (Camera, Observation, Region, FogTop, ...)
  crates/pocketbase/     thin typed client for the PocketBase REST API
  crates/sources/        WebcamSource trait + implementations (ADR-0005)
  crates/classifier/     Claude Batch API client (ADR-0006)
  crates/forecast/       Open-Meteo client (ADR-0007)
  crates/geo/            DEM access, regions, raster rendering (ADR-0008/0009)
  crates/cli/            the `fogfree` binary
web/                     SvelteKit app (ADR-0010)
pocketbase/              pb_migrations, hooks, deployment notes
deploy/                  systemd service unit
```

Baseline crates: `tokio`, `tokio-cron-scheduler`, `reqwest` (rustls), `serde`, `clap`, `tracing`,
`anyhow`/`thiserror`. HTTP mocking in tests with `wiremock`.

## Consequences

- One process to deploy and monitor; schedules live in code/config, not in
  systemd. Each job logs start, end and duration via `tracing`, and records its
  last successful run in PocketBase so staleness is visible (AC-05).
- A panic in one job must not take down the others: each job runs in its own
  task and errors are logged, not propagated.
- Jobs must be idempotent and pick up work from PocketBase state (e.g.
  "observations without classification"), which also makes retries safe.
- CI builds and tests the workspace (`cargo fmt --check`, `clippy -D warnings`,
  `cargo test`).
