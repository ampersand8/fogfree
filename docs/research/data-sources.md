# Research: data sources

Status: first pass, 2026-12-12. Licences and terms still need to be confirmed
before any ADR relies on them (see REQ-0001 open questions).

## Current conditions: webcams

| Source | What it offers | Notes |
|--------|----------------|-------|
| [MeteoSwiss weather cameras](https://opendata.swiss/en/dataset/wetterkameras) | ~35 panoramic cameras along flight paths and passes, image every 10 min, metadata as JSON/XML | Official, stable, well located for fog (Mittelland views). Small number of cameras. Licence on the opendata.swiss page isn't stated; check MeteoSwiss open data terms. |
| [Windy Webcams API](https://api.windy.com/webcams/docs) (formerly webcams.travel) | Thousands of cams worldwide, filter by country/bbox, JSON metadata with location and image URLs | Free tier has limits (lower-resolution images, image URLs expire, attribution required). Check [terms](https://account.windy.com/agreements/webcams-terms-of-use) for automated analysis and caching. |
| [Roundshot](https://www.roundshot.com/en/webcams.html) livecams | High quality 360° panoramas, very common at Swiss ski resorts and towns | No public bulk API; would need permission per operator. See [service conditions](https://www.roundshot.com/public/upload/assets/2713/Livecam-service-conditions.pdf?fp=1). |
| Individual operators (tourism offices, cable cars) | Direct image URLs | Scraping is fragile and legally unclear; only with permission. |

Key point for fog: a webcam tells us about the **camera location and its view**,
and especially whether it is *above* or *below* the fog layer. Hochnebel
(low stratus) has a fairly flat top, so a few cams at different altitudes can
estimate the **fog top height**, which can then be applied to a terrain model
(DEM, e.g. swisstopo DHM25 / swissALTI3D) to map fog-free areas.

## Forecast: next 24 h

| Source | What it offers | Notes |
|--------|----------------|-------|
| [MeteoSwiss ICON-CH1-EPS](https://opendatadocs.meteoswiss.ch/e-forecast-data/e2-e3-numerical-weather-forecasting-model) | ~1 km grid, 33 h horizon, new run every 3 h, hourly output, 11 ensemble members, GRIB2 via [STAC API](https://data.geo.admin.ch/api/stac/v1/collections/ch.meteoschweiz.ogd-forecasting-icon-ch1) | Best resolution and the official source. GRIB2 on an icosahedral grid needs regridding (e.g. `eccodes`, usable from Rust via bindings or as a preprocessing step). Files only kept for 24 h. Need to check which low cloud / visibility / cloud base parameters are published. |
| MeteoSwiss ICON-CH2-EPS | ~2.1 km, 120 h horizon, every 6 h | Fallback / longer range. |
| [Open-Meteo MeteoSwiss API](https://open-meteo.com/en/docs/meteoswiss-api) | JSON point and grid queries on top of the ICON-CH models | Much easier to consume (plain HTTP/JSON). Has `visibility`, `cloud_cover_low` etc. depending on model. Free for non-commercial use; check [terms](https://open-meteo.com/en/terms). Good for a prototype. |
| [MeteoSwiss local forecasts](https://data.geo.admin.ch/api/stac/v0.9/collections/ch.meteoschweiz.ogd-local-forecasting) | Point forecasts for locations | Possibly useful for a simple first version. |

## Fog detection approaches (webcams)

1. **Heuristics on the image:** contrast, edge density, colour saturation and
   brightness in a region of interest compared with a clear-day reference image
   of the same camera. Cheap, explainable, needs per-camera calibration.
2. **Pretrained vision model, zero-shot:** ask a multimodal model (e.g. Claude
   or a CLIP-style model) "is this view foggy / above a sea of fog / clear?".
   Fast to try, costs money per image, needs evaluation against labels.
3. **Trained classifier:** fine-tune a small CNN on labelled images (fog / no
   fog / above fog / night / unusable). Best long-term accuracy, needs a labelled
   dataset; ONNX Runtime (`ort` crate) makes inference possible in Rust.

Night, snow, rain on the lens and camera outages all look like "low visibility";
the classifier needs an "unusable" class.

## Prior art

- Satellite fog / low stratus detection with Meteosat SEVIRI, e.g.
  [Jahani et al. 2025, AMT](https://amt.copernicus.org/articles/18/1927/2025/):
  XGBoost on IR channels, day and night, probability of detection ~0.7–0.8.
  Satellite data could complement webcams later (full coverage, but coarse).
- [MeteoSwiss on fog](https://www.meteoswiss.admin.ch/weather/weather-and-climate-from-a-to-z/fog.html).
