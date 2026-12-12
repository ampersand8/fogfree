# ADR-0010: SvelteKit frontend with MapLibre GL and swisstopo base map

- **Status:** Proposed
- **Date:** 2026-12-12
- **Related:** REQ-0001 (AC-01, AC-03, AC-04, AC-05), ADR-0002, ADR-0003

## Decision

- **SvelteKit** with `adapter-static`, served by PocketBase from `pb_public`.
  TypeScript, Vitest for unit tests, Playwright for a few end-to-end tests.
- **Map:** MapLibre GL JS (via `svelte-maplibre-gl` or a thin wrapper), with the
  free swisstopo base map (vector or WMTS, attribution shown).
- **Data:** PocketBase JS SDK; realtime subscriptions refresh the "now" layer
  and camera markers when workers write new results.
- **UI:** fog overlay (ADR-0008) with a time slider now..+24 h (AC-04), camera
  markers with latest image, time and class (AC-03), and an "as of" / stale
  badge (AC-05). Mobile first.
- **Auth:** single PocketBase user (Simon); unauthenticated visitors see nothing.

## Consequences

- No server-side rendering; everything is static plus PocketBase.
- Map styling and swisstopo terms are checked in the first frontend plan step.
