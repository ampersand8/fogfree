//! MeteoSwiss source against a recorded station list and a mocked Roundshot.

use fogfree_sources::meteoswiss::MeteoSwiss;
use fogfree_sources::{CameraMeta, WebcamSource, roundshot};
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

const FIXTURE: &str = include_str!("fixtures/meteoswiss_webcams_en.json");

#[test]
fn parses_recorded_station_list() {
    let cams = MeteoSwiss::new("medium").parse_stations(FIXTURE).unwrap();

    // The third (test) station has no image and is skipped.
    assert_eq!(cams.len(), 2);
    let chd = &cams[0];
    assert_eq!(chd.external_id, "CHD");
    assert_eq!(chd.name, "Château-d'Oex");
    assert_eq!(chd.altitude_m, Some(1031.5));
    assert_eq!(
        chd.image_url,
        "https://backend.roundshot.com/cams/b6924125a999595b9495f8dbf6b8f501/medium"
    );
    assert!(
        chd.page_url
            .as_deref()
            .unwrap()
            .ends_with("#param=messnetz-webcams&station=CHD")
    );
    // Château-d'Oex is at about 46.47 N, 7.14 E.
    assert!(
        (chd.lat - 46.47).abs() < 0.01 && (chd.lon - 7.14).abs() < 0.01,
        "{chd:?}"
    );
}

#[tokio::test]
async fn lists_cameras_over_http() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path(
            "/ch.meteoschweiz.messnetz-webcams/ch.meteoschweiz.messnetz-webcams_en.json",
        ))
        .respond_with(ResponseTemplate::new(200).set_body_string(FIXTURE))
        .mount(&server)
        .await;

    let cams = MeteoSwiss::with_base_url(&server.uri(), "medium")
        .list_cameras()
        .await
        .unwrap();

    assert_eq!(
        cams.iter()
            .map(|c| c.external_id.as_str())
            .collect::<Vec<_>>(),
        ["CHD", "DOL"]
    );
}

#[tokio::test]
async fn resolves_capture_then_downloads_image() {
    let server = MockServer::start().await;
    let stored = format!(
        "{}/cam1/2026-12-12/22-20-00/2026-12-12-22-20-00_medium.jpg",
        server.uri()
    );
    Mock::given(method("GET"))
        .and(path("/cams/abc/medium"))
        .respond_with(ResponseTemplate::new(302).insert_header("location", stored.as_str()))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path(
            "/cam1/2026-12-12/22-20-00/2026-12-12-22-20-00_medium.jpg",
        ))
        .respond_with(
            ResponseTemplate::new(200)
                .insert_header("content-type", "image/jpeg")
                .set_body_bytes(vec![0xff, 0xd8, 0xff]),
        )
        .expect(1)
        .mount(&server)
        .await;
    let source = MeteoSwiss::with_base_url(&server.uri(), "medium");
    let cam = CameraMeta {
        source: "meteoswiss",
        external_id: "T".into(),
        name: "T".into(),
        lat: 0.0,
        lon: 0.0,
        altitude_m: None,
        image_url: format!("{}/cams/abc/medium", server.uri()),
        page_url: None,
        attribution: String::new(),
    };

    let capture = source.latest_capture(&cam).await.unwrap();
    assert_eq!(
        capture.captured_at.to_rfc3339(),
        "2026-12-12T22:20:00+00:00"
    );
    let snap = source.download(&capture).await.unwrap();

    assert_eq!(snap.mime_type, "image/jpeg");
    assert_eq!(snap.bytes, [0xff, 0xd8, 0xff]);
}

#[tokio::test]
async fn non_redirect_is_an_error() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(404))
        .mount(&server)
        .await;

    let err = roundshot::latest_capture(
        &roundshot::client(),
        &format!("{}/cams/x/medium", server.uri()),
    )
    .await
    .unwrap_err();

    assert!(err.to_string().contains("expected a redirect"), "{err}");
}
