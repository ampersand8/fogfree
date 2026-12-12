# ADR-0009: Map distant fog from above-fog cameras

- **Status:** Accepted
- **Date:** 2026-12-12
- **Related:** REQ-0001 (US-5, AC-09, Q12)

## Context

A camera above the fog often sees a sea of fog extending far away. To use that,
we need its pose (Q12: hand-calibrated) and to know which part of the view shows
fog.

## Decision

- **Pose:** for selected panorama cameras, Simon records heading of the image's
  left and right edges (azimuths) and the camera altitude in PocketBase, by
  matching visible peaks against a DEM-based panorama (e.g. PeakFinder or a
  small helper page later). Start with ~10 high, wide-view cameras.
- **Detection:** the classifier (ADR-0006) returns `fog_sea_sectors`: one
  boolean per vertical image strip. Each strip maps to an azimuth wedge from the
  camera.
- **Projection:** for each wedge with fog visible, DEM cells in that wedge, up
  to a maximum distance (e.g. 60 km) and below the region's fog-top estimate,
  are marked *foggy*; cells above it are *fog-free*. A line-of-sight check
  against the DEM excludes cells hidden behind ridges (marked *unknown*).

## Consequences

- No pixel-accurate segmentation needed, which a general model does poorly;
  azimuth strips are coarse but robust and explainable.
- Accuracy depends on pose quality; mistakes show up as wedge-shaped artefacts,
  which makes them easy to spot and fix by hand.
- Automatic skyline-based calibration can replace the hand step later.
