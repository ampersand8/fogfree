# REQ-0001: Fog-free map of Switzerland (MVP)

- **Status:** Approved (2026-12-12)
- **Owner:** Simon
- **Related:** [research/data-sources.md](../research/data-sources.md), ADR-0001

## Problem

In autumn and winter the Swiss Mittelland is often under a layer of fog / low
stratus (Hochnebel) while higher places are sunny. Finding out *where* it is
sunny right now and *where it will be* in the next hours means checking many
webcams and forecasts by hand.

## User stories

- **US-1:** As someone looking for sun, I want to see on a map which areas of
  Switzerland are fog-free right now, so I can decide where to go.
- **US-2:** As someone planning a trip, I want to see which areas are expected
  to be fog-free over the next 24 hours, so I can plan for later today or
  tomorrow.
- **US-3:** As a user, I want to see the webcam images behind the "now" view, so
  I can check the result myself.
- **US-5:** As a user, I want cameras that sit above the fog to tell me where
  they *see* fog in the distance, so the map is accurate far beyond the camera
  locations themselves.
- **US-4:** As a user, I want to know how fresh and how certain the information
  is, so I don't trust stale or guessed data.

## Acceptance criteria (draft)

| Id | Criterion |
|----|-----------|
| AC-01 | Given the app is open, when the map loads, then Switzerland is shown with terrain shaded as *fog-free*, *foggy* or *unknown* for the current time, derived from the estimated fog-top height (AC-07) and a terrain model. |
| AC-02 | Given current webcam data, when a webcam image is processed, then the camera is classified as *clear*, *in fog*, *above fog* or *unusable* (night, outage, precipitation). |
| AC-03 | Given a camera marker on the map, when I select it, then I see the latest image, its timestamp and its classification. |
| AC-04 | Given the forecast data, when I move a time slider from now to +24 h in hourly steps, then the map shows the expected fog-free areas for that hour. |
| AC-05 | Given any displayed state, then the map shows the data time ("as of HH:MM") and marks data older than a threshold (e.g. 30 min for webcams) as stale. |
| AC-06 | Given webcam ingestion runs on a schedule, then the "now" layer is refreshed at least every 15 minutes during daylight. |
| AC-07 | Given classified webcams at different altitudes in a region, when at least one is *in fog* and one is *above fog*, then the system estimates the fog-top height for that region as a range between the highest foggy and the lowest above-fog camera, and shows it on the map (e.g. "fog top ≈ 800–950 m"). |
| AC-09 | Given a camera classified *above fog* with a known pose (position, altitude, heading, field of view), when its image is processed, then the areas of the image showing a fog surface are detected and projected onto the terrain model, and the covered terrain is marked *foggy* on the map (and the visible fog surface height can refine the regional fog-top estimate). |
| AC-08 | Given a region with too few usable cameras to bracket the fog top, then that region is shown as *unknown* rather than guessed. |

## Non-functional requirements

- **Hosting:** self-hosted on the owner's server with PocketBase (ADR-0003);
  no paid cloud services required for the MVP.
- **Audience:** personal use by the owner at first (Q1). No public launch in the
  MVP, so it can sit behind simple auth or an unlisted URL.
- **Licensing:** only use webcam and forecast data whose terms allow automated
  processing for personal use; show attribution. Re-check terms before any
  public launch.
- **Performance:** map is interactive within 2 s on a phone over 4G.
- **Privacy:** no user accounts in the MVP; webcam images are not stored longer
  than needed (to confirm, see Q6).
- **Mobile first:** usable on a phone in landscape and portrait.

## Out of scope (MVP)

- Notifications / alerts ("tell me when Rigi is above the fog").
- Forecasts beyond 24 h.
- Countries other than Switzerland.
- User accounts and favourites.

## Open questions

| # | Question | Blocking? | Answer |
|---|----------|-----------|--------|
| Q1 | **Who is it for?** Just you, or public? This drives licensing, hosting and how polished it needs to be. | yes | Just for Simon at first. |
| Q2 | **Webcam sources:** start with the ~35 MeteoSwiss cameras (official, few), Windy Webcams API (many, free tier limits), or both? | yes | All webcams we can find. Design must support multiple pluggable sources (MeteoSwiss, Windy, others whose terms allow it). |
| Q3 | **"Now" map semantics:** show only camera points with their status, or estimate a fog-top height from cams at different altitudes and colour the terrain (DEM) above it as fog-free? The second is much more useful but is a modelling task. | yes | Estimate fog-top height and shade terrain (AC-01, AC-07, AC-08). |
| Q10 | Fog-top estimation granularity: one height for the whole Mittelland, or per region (e.g. western/central/eastern Mittelland, Alpine valleys)? Suggest per region, starting with a handful of hand-drawn regions. | no | Per region (Simon). |
| Q12 | **Camera pose for AC-09:** projecting what a camera sees onto the map needs its heading, tilt and field of view. Sources rarely provide these. Options: hand-calibrate a first set of high cameras by matching visible peaks to the DEM, or auto-calibrate later via skyline matching. Suggest hand-calibrating ~10 well-placed panorama cams first. | no | hand-calibrating |
| Q11 | Each webcam needs a known camera altitude and, ideally, the altitude of what it looks at. Where sources lack it, may we derive altitude from coordinates + DEM and curate the rest by hand? | no | Yes, get altitude by coordinates and where missing request manual placement |
| Q4 | **Fog detection approach:** heuristics, a multimodal LLM (zero-shot), or a trained classifier? Suggest starting zero-shot to get labels quickly, then training a small model. | no | Use small model like Haiku with Batch API, latency is fine. |
| Q5 | **Forecast source:** MeteoSwiss ICON-CH1 GRIB2 directly (official, 1 km, harder to process) or Open-Meteo's MeteoSwiss API (JSON, easy, free for non-commercial)? | no | Open-Meteo's MeteoSwiss API |
| Q6 | Should we keep webcam images and classifications as a history (useful for training and evaluating a model, costs storage)? | no | Yes, keep it |
| Q7 | **Tech stack:** proposal is ASP.NET Core backend + background workers, Blazor or a TypeScript SPA with MapLibre/Leaflet for the map, hosted on Azure (Container Apps or App Service). Python only where needed (GRIB processing, ML training). OK? | no | Rust backend, SvelteKit frontend (Simon). See ADR-0002. |
| Q8 | How should "now" and "forecast" be reconciled for the current hour, e.g. webcam observations override the forecast near cameras? | no | webcam observations override the forecast near cameras |
| Q9 | Budget and hosting preferences (Azure, a VPS, static site + serverless)? | no | Own server with PocketBase (Simon). See ADR-0003. |
| Q13 | With PocketBase as the API, do we still need custom Rust HTTP endpoints (e.g. for map tiles or raster layers), or do Rust workers only write to PocketBase? Suggest workers only, until a concrete need appears. | no | workers only |
