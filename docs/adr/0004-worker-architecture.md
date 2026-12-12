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

**Option 2.** A single `fogfree` binary with subcommands (`ingest-webcams`,
`classify`, `estimate-fogtop`, `ingest-forecast`, `render-layers`, ...), each
idempotent and driven by state in PocketBase, scheduled by systemd timers on the
server. Jobs can be run by hand for debugging.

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
deploy/                  systemd units and timers
```

Baseline crates: `tokio`, `reqwest` (rustls), `serde`, `clap`, `tracing`,
`anyhow`/`thiserror`. HTTP mocking in tests with `wiremock`.

## Consequences

- No long-running Rust daemon to monitor; systemd shows each job's last run.
- Jobs must be idempotent and pick up work from PocketBase state (e.g.
  "observations without classification"), which also makes retries safe.
- CI builds and tests the workspace (`cargo fmt --check`, `clippy -D warnings`,
  `cargo test`).
