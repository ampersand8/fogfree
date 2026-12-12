# PLAN-0001: Fog-free map of Switzerland (MVP)

- **Status:** Approved (2026-12-12)
- **Implements:** [REQ-0001](../requirements/0001-fog-free-map-mvp.md)
- **Design:** ADR-0002 … ADR-0010

## Approach

Walking skeleton first: get one real camera image from a real source onto the
map, deployed on Simon's server, before adding intelligence. Then thicken in
milestones that each leave something usable. Every step is one PR
(< ~400 changed lines), has tests, and names the acceptance criteria it covers.
A step that touches no AC is groundwork for the ones listed under "Enables".
Steps 3 and 4 were split into a/b parts during implementation to keep PRs
under the size limit.

## Milestones

- **M1 Walking skeleton (steps 1–6):** MeteoSwiss cameras with their latest
  image on a map, running on the server.
- **M2 "Now" map (steps 7–11):** images classified, fog top estimated per region,
  terrain shaded.
- **M3 Forecast (steps 12–14):** +24 h time slider, webcams override forecast.
- **M4 More cameras and distant fog (steps 15–17):** Windy source, calibrated
  above-fog cameras project distant fog.

## Steps

| Step | Description | Covers | Test approach | Issue/PR |
|------|-------------|--------|---------------|----------|
| 1 | **Repo skeleton and CI.** Cargo workspace (`core`, `cli`), SvelteKit app (static adapter, TS, Vitest, ESLint/Prettier), `pocketbase/` with a pinned version and a dev script that runs it locally. CI jobs: `cargo fmt/clippy/test`, `pnpm lint/check/test`, Markdown lint. | Enables all | CI green on a trivial test per project | #4 |
| 2 | **PocketBase schema** as migrations: `cameras`, `observations` (image file, captured_at, class, confidence, sectors), `regions`, `fogtop_estimates`, `forecast_grids` (one JSON file per run and hour), `layers`, `job_runs`. Single-user auth rules. | Enables AC-01…09 | Migration applies on a fresh PocketBase in CI; rule tests via REST | #5 |
| 3a | **Rust PocketBase client.** Typed client (superuser auth, list, create, create with file, update), PocketBase datetime handling. | Enables AC-06 | Tests against a mocked PocketBase (`wiremock`) and a real one in CI | #6 |
| 3b | **Scheduler and job runner.** `fogfree run` with `tokio-cron-scheduler`, `fogfree job <name>`, job isolation and `job_runs` recording, config from env. | AC-06 (scheduling) | Runner tests against a mocked PocketBase; `fogfree job heartbeat` against a real one in CI | #6 |
| 4a | **MeteoSwiss webcam source.** `WebcamSource` trait (list cameras, resolve latest capture without downloading, download), MeteoSwiss station list (LV95 → WGS84), Roundshot redirect handling. | Enables AC-02/03/06 | Recorded station list fixture; Roundshot mocked with `wiremock` | #7 |
| 4b | **`ingest-webcams` job.** Upsert cameras, store new images as observations (skip captures already stored), add `image_url`/`page_url` to `cameras`. | AC-06 | Job tests against a mocked PocketBase and source; live run in CI against PocketBase | #7 |
| 5 | **Map with camera markers.** Login, MapLibre + swisstopo base map with attribution, markers from `cameras`, popup with latest image, time and class (empty for now), realtime updates. | AC-03, AC-05 (timestamps) | Vitest for data mapping; one Playwright test with seeded PocketBase | #8 |
| 6 | **Deploy to Simon's server.** systemd unit for `fogfree run`, PocketBase serving the static build, env/secret handling, backup of `pb_data`, `docs/deploy.md`. | Enables all | Manual smoke test checklist in the PR; Simon runs it | #9 |
| 7 | **Classifier (Claude Haiku 5.5, Batch API).** Downscale image, submit batch with structured output schema, collect results by `custom_id`, write class/confidence/sectors. Night detection by sun elevation to skip obvious `unusable`. | AC-02 | Unit tests with recorded API responses; schema validation tests | #10 |
| 8 | **Labelled eval set.** Small tool to label ~200 stored images (in the web app, admin-only), and a `fogfree eval` command reporting accuracy per class. | AC-02 (quality) | Eval runs locally on demand (spends money; not in CI) | #11 |
| 9 | **Terrain and camera altitudes.** Prepare DEM (~100 m GeoTIFF) with a documented script; `geo` crate with altitude lookup; fill missing camera altitudes, flag `needs_manual_placement`, review list in the web app. | Q11, enables AC-01/07 | Unit tests on a small DEM fixture | #12 |
| 10 | **Regions and fog-top estimation.** Region polygons seeded and editable, `estimate-fogtop` job computing the bracketing interval from recent confident observations, `unknown` when not bracketed. | AC-07, AC-08 | Table-driven unit tests for the bracketing logic | #13 |
| 11 | **"Now" layer.** `render-layers` produces a georeferenced PNG (fog-free / foggy / unknown) from DEM + regional fog top; frontend overlay, fog-top label per region, "as of" and stale badge. | AC-01, AC-05, AC-07 (display) | Golden-image test for a fixture region; Playwright check of the overlay and badge | #14 |
| 12 | **Forecast ingestion.** Open-Meteo `icon_ch1` client, ~5 km grid + camera points, stored per run in PocketBase, scheduled after each model run. | Enables AC-04 | Contract tests on recorded responses | #15 |
| 13 | **Forecast fog rule + hourly layers.** Propose the rule as a follow-up ADR (thresholds, cloud-top proxy), calibrated against stored webcam observations; render +1…+24 h layers; time slider in the UI. | AC-04 | Unit tests for the rule; backtest report against observations | #16 |
| 14 | **Blend webcams over forecast.** For the current hour, webcam-based regions override the forecast; document the rule in ADR-0008 if it changes. | AC-01, AC-04 (Q8) | Unit tests for blending | #17 |
| 15 | **Windy webcam source.** Second `WebcamSource`, CH filter, immediate image download (10-min URL expiry), duplicate linking, attribution. | Q2, AC-06 | Contract tests on recorded responses | #18 |
| 16 | **Camera pose calibration.** Pose fields (left/right azimuth, altitude) editable for selected cameras, with a DEM-rendered horizon preview to check the calibration. | AC-09 (prereq), Q12 | Unit tests for the horizon rendering math | #19 |
| 17 | **Distant fog projection.** Map `fog_sea_sectors` to azimuth wedges, line-of-sight over the DEM, mark cells foggy / fog-free / unknown, merge into the "now" layer and refine regional fog top. | AC-09 | Unit tests on synthetic DEM; golden-image test | #20 |

## Risks and checkpoints

- **After step 8:** if classifier accuracy is poor on `in_fog` vs `above_fog`,
  revisit ADR-0006 (prompt, model, or own model) before building on it.
- **After step 11:** review the regions with real data; adjust polygons.
- **Batch latency (ADR-0006):** measure in step 7; switch daylight runs to the
  regular Messages API if AC-06 isn't met.
