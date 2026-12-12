# ADR-0005: Pluggable webcam sources

- **Status:** Accepted
- **Date:** 2026-12-12
- **Related:** REQ-0001 (Q2, Q11), ADR-0004

## Context

Simon wants all webcams we can find (Q2). Sources differ in API shape, image
URL lifetime and terms. Camera altitude is often missing (Q11).

## Options considered

1. **Hard-code one source, add others later.** Fastest start, rework later.
2. **A `WebcamSource` trait from day one,** with one implementation per source.

## Decision

**Option 2.** A trait roughly like:

```rust
trait WebcamSource {
    fn id(&self) -> &'static str;
    async fn list_cameras(&self) -> Result<Vec<CameraMeta>>;     // daily sync
    async fn fetch_latest(&self, cam: &CameraRef) -> Result<Snapshot>; // image + timestamp
}
```

- **First sources:** MeteoSwiss weather cameras (official, ~35 cams) and the
  Windy Webcams API v3 (filter country CH). Free-tier Windy image URLs expire
  after 10 min, so we always download the image immediately and store it in
  PocketBase. Further sources (e.g. Roundshot operators) only with permission.
- **Camera registry** in PocketBase (`cameras` collection): source, external id,
  lat/lon, altitude, altitude source (`source | dem | manual`), pose (ADR-0009),
  enabled flag. Duplicate cameras across sources are linked by hand.
- **Altitude (Q11):** if the source has none, take it from the DEM at the
  coordinates; cameras flagged as uncertain (e.g. coordinates in steep terrain
  or DEM vs source disagreement > 100 m) get `needs_manual_placement`, shown in
  a review list for Simon.

## Consequences

- Each source gets its own contract tests against recorded responses.
- Terms are checked per source before enabling it; the source module documents
  its licence and attribution text, shown on the map (REQ-0001 NFR).
