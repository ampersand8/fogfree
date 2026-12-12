# ADR-0002: Rust backend and SvelteKit frontend

- **Status:** Accepted
- **Date:** 2026-12-12
- **Related:** REQ-0001 (Q7), ADR-0003 (hosting: PocketBase narrows the Rust
  backend mainly to ingestion/processing workers)

## Context

fogfree needs (a) scheduled workers that fetch webcam images and forecast data,
classify images and estimate fog-top heights, (b) an API that serves map layers
and camera details, and (c) an interactive, mobile-first map UI. The owner is a
senior C#/.NET engineer; ASP.NET Core + a TypeScript SPA was the initial
proposal.

## Options considered

1. **ASP.NET Core backend + Blazor or TypeScript SPA.** Matches the owner's
   existing expertise; mature ecosystem for hosting and background jobs.
2. **Rust backend + SvelteKit frontend.** Owner preference. Rust gives small,
   fast, low-memory services (cheap hosting) and good raster/geo crates;
   SvelteKit gives a light, fast map UI with MapLibre GL.
3. **Python backend.** Best GRIB/ML ecosystem, but weaker fit for the owner.

## Decision

We use **option 2**, chosen by the owner:

- **Backend:** Rust. Web/API framework, async runtime and crates (e.g. axum +
  tokio, image processing, GRIB/raster handling) are decided in follow-up ADRs.
- **Frontend:** SvelteKit with TypeScript; map library decided in a follow-up ADR
  (MapLibre GL is the likely candidate).
- Python may be used only for offline tasks where Rust tooling is clearly
  inadequate (e.g. model training), and each such use needs its own ADR.

## Consequences

- Learning curve: the owner is new to Rust, so PRs explain non-obvious Rust
  idioms and the AI favours straightforward, idiomatic code over cleverness.
- GRIB2 decoding and ICON's icosahedral grid are less convenient in Rust than in
  Python; the forecast-source ADR must address this (e.g. eccodes bindings, a
  preprocessing step, or Open-Meteo's JSON API).
- CI will need Rust (fmt, clippy, test) and Node (lint, check, test) jobs once
  code exists.
