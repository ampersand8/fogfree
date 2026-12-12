//! Webcam sources (ADR-0005).
//!
//! A source lists its cameras and, per camera, tells us when the latest image
//! was captured *before* we download it, so unchanged images are never fetched
//! twice.

pub mod meteoswiss;
pub mod roundshot;

use std::future::Future;

use chrono::{DateTime, Utc};

/// A camera as described by its source.
#[derive(Debug, Clone, PartialEq)]
pub struct CameraMeta {
    /// Source id, e.g. `meteoswiss`.
    pub source: &'static str,
    /// The camera's id within the source, e.g. `CHD`.
    pub external_id: String,
    pub name: String,
    pub lat: f64,
    pub lon: f64,
    /// Altitude of the camera in metres, if the source provides it.
    pub altitude_m: Option<f64>,
    /// URL that always serves (or redirects to) the latest image.
    pub image_url: String,
    /// Human-readable page about the camera.
    pub page_url: Option<String>,
    /// Attribution text to show with the image.
    pub attribution: String,
}

/// Where and when the latest image of a camera was captured.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Capture {
    pub captured_at: DateTime<Utc>,
    pub url: String,
}

/// A downloaded image.
#[derive(Debug, Clone)]
pub struct Snapshot {
    pub captured_at: DateTime<Utc>,
    pub bytes: Vec<u8>,
    pub mime_type: String,
}

/// A provider of webcams. (`impl Future + Send` is the trait-friendly spelling
/// of `async fn` that also promises the future can move between threads.)
pub trait WebcamSource {
    /// Stable id stored in `cameras.source`.
    fn id(&self) -> &'static str;

    /// All cameras the source currently offers.
    fn list_cameras(&self) -> impl Future<Output = anyhow::Result<Vec<CameraMeta>>> + Send;

    /// Finds the latest image without downloading it.
    fn latest_capture(
        &self,
        camera: &CameraMeta,
    ) -> impl Future<Output = anyhow::Result<Capture>> + Send;

    /// Downloads a capture found by [`WebcamSource::latest_capture`].
    fn download(&self, capture: &Capture) -> impl Future<Output = anyhow::Result<Snapshot>> + Send;
}
