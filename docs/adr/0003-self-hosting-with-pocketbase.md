# ADR-0003: Self-host on the owner's server with PocketBase

- **Status:** Accepted
- **Date:** 2026-12-12
- **Related:** REQ-0001 (Q9), ADR-0002

## Context

The site is for personal use at first (REQ-0001 Q1). The owner wants to run it
on their own server rather than a cloud provider, and chose
[PocketBase](https://pocketbase.io/), a single-binary backend (Go + SQLite) that
provides a REST/realtime API, auth, file storage and an admin UI, and can serve
static files.

## Options considered

1. **Cloud hosting (Azure / managed containers).** Scales, costs money monthly,
   more moving parts than a personal tool needs.
2. **Self-hosted, custom Rust API + a database.** Full control, but we would
   build auth, admin and storage ourselves.
3. **Self-hosted PocketBase as the data and serving layer, Rust for processing.**
   Owner's choice.

## Decision

We use **option 3**:

- **PocketBase** stores cameras, images (as files), classifications, regions,
  fog-top estimates and forecast layers; provides auth (single user) and the
  admin UI; and serves the SvelteKit app as a static build (`adapter-static`,
  served from `pb_public`).
- **Rust workers** (ADR-0002) run on the same server on a schedule: fetch
  webcams and forecasts, classify images, estimate fog tops, project distant
  fog, and write results to PocketBase through its REST API.
- **SvelteKit frontend** reads from PocketBase with its JS SDK, including
  realtime subscriptions for fresh data.

## Consequences

- Hosting cost is just the owner's server; no cloud bill.
- ADR-0002's "Rust API" role shrinks: Rust is primarily for ingestion and
  processing. Whether any custom Rust HTTP endpoint is still needed (e.g. for
  heavy raster/tile serving) is open (REQ-0001 Q13) and decided in a later ADR.
- PocketBase is pre-1.0; pin its version and read release notes before
  upgrading. Back up `pb_data` (SQLite + files) regularly.
- Deployment and CI produce: a static frontend build, Rust worker binaries, and
  PocketBase migrations (`pb_migrations`) checked into the repo.
- Availability depends on the home server; acceptable for personal use.
