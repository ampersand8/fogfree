# ADR-0008: Regional fog-top estimation and map layers

- **Status:** Accepted
- **Date:** 2026-12-12
- **Related:** REQ-0001 (AC-01, AC-07, AC-08, Q3, Q8, Q10)

## Context

The "now" map shades terrain by estimated fog-top height per region (Q3, Q10),
and webcam observations override the forecast near cameras (Q8).

## Decision

- **Terrain:** swisstopo's free DHM25 / swissALTI3D, resampled to ~100 m and
  stored as one GeoTIFF on the server (read with the `gdal` or `tiff` crate).
- **Regions:** GeoJSON polygons (start with ~6–10 hand-drawn regions, e.g.
  western/central/eastern Mittelland, larger Alpine valleys) in a PocketBase
  collection, editable without code changes.
- **Fog top per region** (AC-07/08): interval between the highest `in_fog`
  camera and the lowest `above_fog` camera (with recent, confident
  classifications). If the interval can't be bracketed, the region is `unknown`.
  Fog-sea heights from calibrated cameras (ADR-0009) narrow the interval.
- **Blending (Q8):** for the current hour, the webcam-based estimate wins inside
  a region with a valid fog top; elsewhere the forecast (ADR-0007) is used.
- **Layers:** the `render-layers` job writes one PNG overlay (fog-free / foggy /
  unknown) per hour for now..+24 h, with georeferenced bounds, as files in
  PocketBase. The frontend shows them as image layers on the map.

## Consequences

- Static PNG overlays are simple and cache well; no tile server needed (Q13).
  If resolution becomes a problem we can switch to pre-rendered tiles later.
- The region polygons are a modelling assumption that will need tuning.
