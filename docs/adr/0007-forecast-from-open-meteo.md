# ADR-0007: Forecast from Open-Meteo's MeteoSwiss API

- **Status:** Proposed
- **Date:** 2026-12-12
- **Related:** REQ-0001 (Q5, AC-04)

## Context

AC-04 needs hourly fog-free areas for the next 24 h. MeteoSwiss ICON-CH1 is the
best model (1 km, 33 h, every 3 h) but is published as GRIB2 on an icosahedral
grid, which is awkward in Rust. Simon chose Open-Meteo's MeteoSwiss API (Q5).

## Decision

- Use the [Open-Meteo MeteoSwiss API](https://open-meteo.com/en/docs/meteoswiss-api)
  with model `icon_ch1` (fallback `icon_ch2`), polled every 3 h after a new run.
- Query a **regular grid of points** over Switzerland (start at ~5 km, about
  1,700 points, in multi-coordinate requests) plus every camera location.
- Hourly variables: `cloud_cover_low`, `cloud_base`, `relative_humidity_2m`,
  `dew_point_2m`, `temperature_2m`, `wind_speed_10m`, `sunshine_duration`.
- A grid cell counts as *foggy* at hour *h* when low cloud is high and the
  terrain is below the estimated cloud top; the exact rule (thresholds, how to
  get a cloud-top height from the available fields) is tuned against webcam
  observations in a later plan step and recorded in a follow-up ADR.
- Personal, non-commercial use is within Open-Meteo's free terms; attribution
  is shown on the map. Re-check before any public launch.

## Consequences

- Plain JSON over HTTP; simple to implement and test.
- No visibility field and no cloud-top height in the API, so the forecast fog
  rule is a heuristic that needs calibration (see above).
- Webcam observations override the forecast near cameras for the current hour
  (Q8); see ADR-0008.
