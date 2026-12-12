use super::*;
use chrono::TimeZone;
use fogfree_sources::{Capture, Snapshot};
use serde_json::{Value, json};
use wiremock::matchers::{body_partial_json, body_string_contains, method, path, query_param};
use wiremock::{Mock, MockServer, Request, ResponseTemplate};

/// An in-memory source: camera `ext_id` has its latest image at `minute`,
/// or fails if `minute` is `None`.
struct FakeSource {
    cameras: Vec<(&'static str, Option<u32>, Option<f64>)>,
}

fn at(minute: u32) -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 12, 12, 8, minute, 0).unwrap()
}

impl WebcamSource for FakeSource {
    fn id(&self) -> &'static str {
        "fake"
    }

    async fn list_cameras(&self) -> Result<Vec<CameraMeta>> {
        Ok(self
            .cameras
            .iter()
            .map(|(id, _, altitude_m)| CameraMeta {
                source: "fake",
                external_id: (*id).to_owned(),
                name: format!("Cam {id}"),
                lat: 46.9,
                lon: 7.4,
                altitude_m: *altitude_m,
                image_url: format!("https://cams.invalid/{id}"),
                page_url: None,
                attribution: "Fake".to_owned(),
            })
            .collect())
    }

    async fn latest_capture(&self, camera: &CameraMeta) -> Result<Capture> {
        let (_, minute, _) = self
            .cameras
            .iter()
            .find(|(id, ..)| *id == camera.external_id)
            .unwrap();
        let minute = minute.context("camera offline")?;
        Ok(Capture {
            captured_at: at(minute),
            url: format!("{}/{minute}.jpg", camera.image_url),
        })
    }

    async fn download(&self, capture: &Capture) -> Result<Snapshot> {
        Ok(Snapshot {
            captured_at: capture.captured_at,
            bytes: b"jpeg".to_vec(),
            mime_type: "image/jpeg".to_owned(),
        })
    }
}

fn page(items: &Value) -> ResponseTemplate {
    let n = items.as_array().map_or(0, Vec::len);
    ResponseTemplate::new(200).set_body_json(json!({
        "page": 1, "perPage": 500, "totalItems": n, "totalPages": 1, "items": items
    }))
}

/// PocketBase that knows camera B (enabled, manual altitude, image at :10
/// already stored) and camera C (disabled).
async fn pocketbase() -> MockServer {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/collections/cameras/records"))
        .and(query_param("filter", "source = \"fake\""))
        .respond_with(page(&json!([
            { "id": "rb", "external_id": "B", "altitude_source": "manual", "enabled": true },
            { "id": "rc", "external_id": "C", "altitude_source": "source", "enabled": false }
        ])))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api/collections/observations/records"))
        .and(query_param(
            "filter",
            "camera = \"rb\" && captured_at = \"2026-12-12 08:10:00.000Z\"",
        ))
        .respond_with(page(&json!([{ "id": "o1" }])))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api/collections/observations/records"))
        .respond_with(page(&json!([])))
        .mount(&server)
        .await;
    Mock::given(method("PATCH"))
        .and(path("/api/collections/cameras/records/rb"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "id": "rb" })))
        .mount(&server)
        .await;
    Mock::given(method("PATCH"))
        .and(path("/api/collections/cameras/records/rc"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "id": "rc" })))
        .mount(&server)
        .await;
    server
}

fn requests_to<'a>(reqs: &'a [Request], verb: &str, p: &str) -> Vec<&'a Request> {
    reqs.iter()
        .filter(|r| r.method.as_str() == verb && r.url.path() == p)
        .collect()
}

// covers: REQ-0001/AC-06 (new images are ingested, unchanged ones skipped)
#[tokio::test]
async fn creates_cameras_and_stores_only_new_images() {
    let server = pocketbase().await;
    Mock::given(method("POST"))
        .and(path("/api/collections/cameras/records"))
        .and(body_partial_json(json!({
            "source": "fake", "external_id": "A", "altitude_m": 1031.5,
            "altitude_source": "source", "needs_manual_placement": false, "enabled": true,
            "image_url": "https://cams.invalid/A"
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(
            json!({ "id": "ra", "external_id": "A", "altitude_source": "source", "enabled": true }),
        ))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/api/collections/observations/records"))
        .and(body_string_contains("\"camera\":\"ra\""))
        .and(body_string_contains("2026-12-12 08:20:00.000Z"))
        .and(body_string_contains("A_20261212T082000Z.jpg"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "id": "o2" })))
        .expect(1)
        .mount(&server)
        .await;

    let source = FakeSource {
        cameras: vec![
            ("A", Some(20), Some(1031.5)), // new camera, new image
            ("B", Some(10), Some(500.0)),  // known, image already stored
            ("C", Some(20), None),         // disabled
        ],
    };
    let summary = ingest(&Client::new(&server.uri()), &source).await.unwrap();

    assert_eq!(
        summary,
        Summary {
            cameras: 3,
            new_images: 1,
            unchanged: 1,
            disabled: 1,
            failed: vec![],
        }
    );
    // A hand-set altitude is never overwritten by the source.
    let reqs = server.received_requests().await.unwrap();
    let patch_b = requests_to(&reqs, "PATCH", "/api/collections/cameras/records/rb");
    let body: Value = serde_json::from_slice(&patch_b[0].body).unwrap();
    assert!(body.get("altitude_m").is_none(), "{body}");
    assert_eq!(body["image_url"], "https://cams.invalid/B");
}

// covers: REQ-0001/AC-06 (one broken camera doesn't stop the run)
#[tokio::test]
async fn failing_camera_is_reported_and_others_continue() {
    let server = pocketbase().await;
    let source = FakeSource {
        cameras: vec![("B", None, None), ("C", Some(20), None)],
    };
    let summary = ingest(&Client::new(&server.uri()), &source).await.unwrap();

    assert_eq!(summary.disabled, 1);
    assert_eq!(summary.failed, vec!["B: camera offline".to_owned()]);
    assert!(
        summary
            .to_string()
            .contains("1 failed\n- B: camera offline")
    );
}

#[tokio::test]
async fn run_fails_when_every_camera_fails() {
    let server = pocketbase().await;
    let source = FakeSource {
        cameras: vec![("B", None, None)],
    };
    let err = ingest(&Client::new(&server.uri()), &source)
        .await
        .unwrap_err();
    assert!(err.to_string().contains("every camera failed"), "{err}");
}

#[test]
fn quotes_filter_values_and_hashes_images() {
    assert_eq!(quote(r#"a"b\c"#), r#""a\"b\\c""#);
    assert_eq!(
        sha256_hex(b"abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
}
