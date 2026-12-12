//! MeteoSwiss weather cameras (~35 Roundshot panoramas, one image every 10 min).
//!
//! Station list: `ch.meteoschweiz.messnetz-webcams_en.json` on data.geo.admin.ch,
//! a GeoJSON `FeatureCollection` in LV95 (EPSG:2056). The image URL is only
//! present inside each feature's HTML `description`. Licence: open use with
//! attribution ("Source: MeteoSwiss").

use std::sync::LazyLock;

use anyhow::{Context, Result, bail};
use fogfree_core::geo::lv95_to_wgs84;
use regex::Regex;
use serde::Deserialize;

use crate::{CameraMeta, Capture, Snapshot, WebcamSource, roundshot};

pub const SOURCE_ID: &str = "meteoswiss";
const DEFAULT_BASE_URL: &str = "https://data.geo.admin.ch";
const STATIONS_PATH: &str =
    "/ch.meteoschweiz.messnetz-webcams/ch.meteoschweiz.messnetz-webcams_en.json";

static ROUNDSHOT_CAM: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"https://backend\.roundshot\.com/cams/([0-9a-f]{32})/").expect("valid regex")
});
static STATION_PAGE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"href="(https://www\.meteoswiss\.admin\.ch/[^"]+)""#).expect("valid regex")
});
static LEADING_NUMBER: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\s*(\d+(?:\.\d+)?)").expect("valid regex"));

#[derive(Debug, Deserialize)]
struct Collection {
    crs: Crs,
    features: Vec<Feature>,
}

#[derive(Debug, Deserialize)]
struct Crs {
    properties: CrsProperties,
}

#[derive(Debug, Deserialize)]
struct CrsProperties {
    name: String,
}

#[derive(Debug, Deserialize)]
struct Feature {
    id: String,
    geometry: Point,
    properties: Properties,
}

#[derive(Debug, Deserialize)]
struct Point {
    coordinates: [f64; 2],
}

#[derive(Debug, Deserialize)]
struct Properties {
    station_name: String,
    #[serde(default)]
    altitude: String,
    #[serde(default)]
    description: String,
}

/// The MeteoSwiss weather camera network.
#[derive(Debug, Clone)]
pub struct MeteoSwiss {
    http: reqwest::Client,
    base_url: String,
    image_size: String,
}

impl MeteoSwiss {
    /// `image_size` is a Roundshot variant: `thumbnail`, `medium` (450 px high),
    /// `default` or `full`.
    #[must_use]
    pub fn new(image_size: &str) -> Self {
        Self::with_base_url(DEFAULT_BASE_URL, image_size)
    }

    /// For tests: read the station list from another host.
    #[must_use]
    pub fn with_base_url(base_url: &str, image_size: &str) -> Self {
        Self {
            http: roundshot::client(),
            base_url: base_url.trim_end_matches('/').to_owned(),
            image_size: image_size.to_owned(),
        }
    }

    /// Parses the station list. Stations without a Roundshot image are skipped.
    ///
    /// # Errors
    /// Fails on invalid JSON or an unexpected coordinate system.
    pub fn parse_stations(&self, json: &str) -> Result<Vec<CameraMeta>> {
        let collection: Collection =
            serde_json::from_str(json).context("invalid station GeoJSON")?;
        if collection.crs.properties.name != "EPSG:2056" {
            bail!("unexpected CRS {}", collection.crs.properties.name);
        }
        Ok(collection
            .features
            .into_iter()
            .filter_map(|f| self.to_camera(f))
            .collect())
    }

    fn to_camera(&self, f: Feature) -> Option<CameraMeta> {
        let hash = ROUNDSHOT_CAM
            .captures(&f.properties.description)?
            .get(1)?
            .as_str()
            .to_owned();
        let [east, north] = f.geometry.coordinates;
        let pos = lv95_to_wgs84(east, north);
        Some(CameraMeta {
            source: SOURCE_ID,
            external_id: f.id,
            name: f.properties.station_name,
            lat: pos.lat,
            lon: pos.lon,
            altitude_m: LEADING_NUMBER
                .captures(&f.properties.altitude)
                .and_then(|c| c[1].parse().ok()),
            image_url: format!(
                "https://backend.roundshot.com/cams/{hash}/{}",
                self.image_size
            ),
            page_url: STATION_PAGE
                .captures(&f.properties.description)
                .map(|c| c[1].replace("&amp;", "&")),
            attribution: "Source: MeteoSwiss".to_owned(),
        })
    }
}

impl WebcamSource for MeteoSwiss {
    fn id(&self) -> &'static str {
        SOURCE_ID
    }

    async fn list_cameras(&self) -> Result<Vec<CameraMeta>> {
        let url = format!("{}{STATIONS_PATH}", self.base_url);
        let json = self
            .http
            .get(&url)
            .send()
            .await?
            .error_for_status()?
            .text()
            .await?;
        self.parse_stations(&json)
    }

    async fn latest_capture(&self, camera: &CameraMeta) -> Result<Capture> {
        roundshot::latest_capture(&self.http, &camera.image_url).await
    }

    async fn download(&self, capture: &Capture) -> Result<Snapshot> {
        roundshot::download(&self.http, capture).await
    }
}
