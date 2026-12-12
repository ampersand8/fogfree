//! Roundshot livecams, used by MeteoSwiss and many Swiss operators.
//!
//! `https://backend.roundshot.com/cams/<hash>/<size>` answers with a redirect to
//! a timestamped file such as
//! `https://storage2.roundshot.com/<cam>/2026-12-12/22-20-00/2026-12-12-22-20-00_medium.jpg`.
//! The path tells us the capture time (UTC) without downloading the image.

use std::sync::LazyLock;

use anyhow::{Context, Result, bail};
use chrono::{DateTime, NaiveDateTime, Utc};
use regex::Regex;

use crate::{Capture, Snapshot};

static TIMESTAMP: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"/(\d{4}-\d{2}-\d{2})/(\d{2})-(\d{2})-(\d{2})/").expect("valid regex")
});

/// Builds an HTTP client that does *not* follow redirects, so we can read them.
///
/// # Panics
/// Only if the TLS backend can't be initialised.
#[must_use]
pub fn client() -> reqwest::Client {
    reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .user_agent(concat!("fogfree/", env!("CARGO_PKG_VERSION")))
        .build()
        .expect("HTTP client")
}

/// Parses the capture time from a Roundshot storage URL.
#[must_use]
pub fn capture_time(url: &str) -> Option<DateTime<Utc>> {
    let c = TIMESTAMP.captures(url)?;
    let s = format!("{} {}:{}:{}", &c[1], &c[2], &c[3], &c[4]);
    NaiveDateTime::parse_from_str(&s, "%Y-%m-%d %H:%M:%S")
        .ok()
        .map(|n| n.and_utc())
}

/// Resolves a "latest image" URL to the timestamped image it redirects to.
///
/// # Errors
/// Fails on network errors, unexpected statuses or redirects without a timestamp.
pub async fn latest_capture(http: &reqwest::Client, image_url: &str) -> Result<Capture> {
    let resp = http.get(image_url).send().await?;
    if !resp.status().is_redirection() {
        bail!(
            "expected a redirect from {image_url}, got {}",
            resp.status()
        );
    }
    let location = resp
        .headers()
        .get(reqwest::header::LOCATION)
        .and_then(|v| v.to_str().ok())
        .context("redirect without Location header")?
        .to_owned();
    let captured_at =
        capture_time(&location).with_context(|| format!("no capture time in {location}"))?;
    Ok(Capture {
        captured_at,
        url: location,
    })
}

/// Downloads the image of a capture.
///
/// # Errors
/// Fails on network errors, non-success statuses or non-image responses.
pub async fn download(http: &reqwest::Client, capture: &Capture) -> Result<Snapshot> {
    let resp = http.get(&capture.url).send().await?.error_for_status()?;
    let mime_type = resp
        .headers()
        .get(reqwest::header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("application/octet-stream")
        .to_owned();
    if !mime_type.starts_with("image/") {
        bail!("{} is not an image ({mime_type})", capture.url);
    }
    let bytes = resp.bytes().await?.to_vec();
    Ok(Snapshot {
        captured_at: capture.captured_at,
        bytes,
        mime_type,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    #[test]
    fn parses_capture_time_from_storage_url() {
        let url = "https://storage2.roundshot.com/5f5a6c7c923d71.05622931/2026-12-12/22-20-00/2026-12-12-22-20-00_medium.jpg";
        assert_eq!(
            capture_time(url),
            Some(Utc.with_ymd_and_hms(2026, 12, 12, 22, 20, 0).unwrap())
        );
        assert_eq!(capture_time("https://example.com/latest.jpg"), None);
    }
}
