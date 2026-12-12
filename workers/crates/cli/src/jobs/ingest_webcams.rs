//! `ingest-webcams`: keeps the camera registry in sync with each source and
//! stores every new image as an observation (PLAN-0001 step 4b, ADR-0005).
//!
//! Per camera the job first asks the source *when* the latest image was taken
//! and only downloads it if no observation exists for that time yet, so a run
//! every 10 minutes costs one redirect per unchanged camera.

use std::collections::HashMap;
use std::fmt::Write as _;

use anyhow::{Context as _, Result, bail};
use chrono::{DateTime, Utc};
use fogfree_pocketbase::{Client, FileUpload, ListQuery};
use fogfree_sources::{CameraMeta, WebcamSource};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

/// A `cameras` record, as far as this job cares.
#[derive(Debug, Deserialize)]
struct CameraRecord {
    id: String,
    external_id: String,
    #[serde(default)]
    altitude_source: String,
    #[serde(default)]
    enabled: bool,
}

/// Fields owned by the source, written on every run.
#[derive(Serialize)]
struct CameraFromSource<'a> {
    name: &'a str,
    lat: f64,
    lon: f64,
    image_url: &'a str,
    page_url: &'a str,
    attribution: &'a str,
}

/// Extra fields set only when a camera is first seen. Altitude is only
/// overwritten later if it still comes from the source (not DEM or manual).
#[derive(Serialize)]
struct NewCamera<'a> {
    source: &'a str,
    external_id: &'a str,
    #[serde(flatten)]
    meta: CameraFromSource<'a>,
    altitude_m: Option<f64>,
    altitude_source: &'a str,
    needs_manual_placement: bool,
    enabled: bool,
}

/// Altitude update for a known camera whose altitude still comes from the source.
#[derive(Serialize)]
struct KnownCamera<'a> {
    #[serde(flatten)]
    meta: CameraFromSource<'a>,
    #[serde(skip_serializing_if = "Option::is_none")]
    altitude_m: Option<f64>,
}

#[derive(Serialize)]
struct NewObservation<'a> {
    camera: &'a str,
    #[serde(with = "fogfree_pocketbase::time")]
    captured_at: DateTime<Utc>,
    image_sha256: &'a str,
}

#[derive(Deserialize)]
struct Id {
    #[allow(dead_code)] // only checked for presence
    id: String,
}

/// What one run did, for the `job_runs` message.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Summary {
    pub cameras: usize,
    pub new_images: usize,
    pub unchanged: usize,
    pub disabled: usize,
    pub failed: Vec<String>,
}

impl std::fmt::Display for Summary {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{} cameras: {} new images, {} unchanged, {} disabled, {} failed",
            self.cameras,
            self.new_images,
            self.unchanged,
            self.disabled,
            self.failed.len()
        )?;
        for failure in &self.failed {
            write!(f, "\n- {failure}")?;
        }
        Ok(())
    }
}

/// Syncs cameras of `source` and ingests their latest images.
///
/// A failing camera is recorded in the summary and doesn't stop the others;
/// the run only fails if the source can't be listed or every camera failed.
///
/// # Errors
/// Fails when the source or PocketBase can't be reached at all.
pub async fn ingest<S: WebcamSource>(pb: &Client, source: &S) -> Result<Summary> {
    let metas = source
        .list_cameras()
        .await
        .with_context(|| format!("listing cameras of {}", source.id()))?;
    let mut known = existing_cameras(pb, source.id()).await?;

    let mut summary = Summary {
        cameras: metas.len(),
        ..Summary::default()
    };
    for meta in &metas {
        let record = match upsert_camera(pb, meta, known.remove(&meta.external_id)).await {
            Ok(r) => r,
            Err(e) => {
                summary.failed.push(format!("{}: {e:#}", meta.external_id));
                continue;
            }
        };
        if !record.enabled {
            summary.disabled += 1;
            continue;
        }
        match ingest_latest(pb, source, meta, &record.id).await {
            Ok(true) => summary.new_images += 1,
            Ok(false) => summary.unchanged += 1,
            Err(e) => summary.failed.push(format!("{}: {e:#}", meta.external_id)),
        }
    }

    if !metas.is_empty() && summary.failed.len() == metas.len() {
        bail!("every camera failed: {summary}");
    }
    Ok(summary)
}

async fn existing_cameras(pb: &Client, source: &str) -> Result<HashMap<String, CameraRecord>> {
    let filter = format!("source = {}", quote(source));
    let mut out = HashMap::new();
    for page in 1.. {
        let res = pb
            .list::<CameraRecord>(
                "cameras",
                &ListQuery {
                    page: Some(page),
                    per_page: Some(500),
                    filter: Some(&filter),
                    sort: None,
                },
            )
            .await
            .context("listing known cameras")?;
        out.extend(res.items.into_iter().map(|c| (c.external_id.clone(), c)));
        if i64::from(page) >= res.total_pages {
            break;
        }
    }
    Ok(out)
}

async fn upsert_camera(
    pb: &Client,
    meta: &CameraMeta,
    existing: Option<CameraRecord>,
) -> Result<CameraRecord> {
    let fields = CameraFromSource {
        name: &meta.name,
        lat: meta.lat,
        lon: meta.lon,
        image_url: &meta.image_url,
        page_url: meta.page_url.as_deref().unwrap_or_default(),
        attribution: &meta.attribution,
    };
    if let Some(record) = existing {
        // Never overwrite an altitude from the DEM or set by hand.
        let body = KnownCamera {
            meta: fields,
            altitude_m: meta
                .altitude_m
                .filter(|_| record.altitude_source == "source"),
        };
        pb.update::<_, Id>("cameras", &record.id, &body).await?;
        Ok(record)
    } else {
        let body = NewCamera {
            source: meta.source,
            external_id: &meta.external_id,
            meta: fields,
            altitude_m: meta.altitude_m,
            // Without an altitude the camera waits for DEM lookup or manual placement (Q10).
            altitude_source: if meta.altitude_m.is_some() {
                "source"
            } else {
                ""
            },
            needs_manual_placement: meta.altitude_m.is_none(),
            enabled: true,
        };
        let created: CameraRecord = pb.create("cameras", &body).await?;
        tracing::info!(camera = %meta.external_id, "new camera");
        Ok(created)
    }
}

/// Returns `true` if a new image was stored.
async fn ingest_latest<S: WebcamSource>(
    pb: &Client,
    source: &S,
    meta: &CameraMeta,
    camera_id: &str,
) -> Result<bool> {
    let capture = source.latest_capture(meta).await?;
    let filter = format!(
        "camera = {} && captured_at = {}",
        quote(camera_id),
        quote(&fogfree_pocketbase::time::format(&capture.captured_at))
    );
    let existing = pb
        .list::<Id>(
            "observations",
            &ListQuery {
                per_page: Some(1),
                filter: Some(&filter),
                ..ListQuery::default()
            },
        )
        .await?;
    if existing.total_items > 0 {
        return Ok(false);
    }

    let snapshot = source.download(&capture).await?;
    let sha = sha256_hex(&snapshot.bytes);
    let ext = match snapshot.mime_type.as_str() {
        "image/png" => "png",
        "image/webp" => "webp",
        _ => "jpg",
    };
    let body = NewObservation {
        camera: camera_id,
        captured_at: snapshot.captured_at,
        image_sha256: &sha,
    };
    let file = FileUpload {
        field: "image".into(),
        file_name: format!(
            "{}_{}.{ext}",
            meta.external_id,
            snapshot.captured_at.format("%Y%m%dT%H%M%SZ")
        ),
        mime_type: snapshot.mime_type,
        bytes: snapshot.bytes,
    };
    pb.create_with_file::<_, Id>("observations", &body, file)
        .await?;
    Ok(true)
}

/// Quotes a string for a PocketBase filter expression.
fn quote(s: &str) -> String {
    format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\""))
}

fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .fold(String::with_capacity(64), |mut s, b| {
            let _ = write!(s, "{b:02x}");
            s
        })
}

#[cfg(test)]
mod tests;
