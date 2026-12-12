//! Runs against a real PocketBase with the fogfree schema when
//! `FOGFREE_TEST_PB_URL`, `FOGFREE_TEST_PB_EMAIL` and `FOGFREE_TEST_PB_PASSWORD`
//! are set (CI does this); otherwise the test is skipped.

use fogfree_pocketbase::{Client, FileUpload, ListQuery, Page};
use serde::Deserialize;
use serde_json::json;

#[derive(Debug, Deserialize)]
struct Record {
    id: String,
}

#[derive(Debug, Deserialize)]
struct Observation {
    id: String,
    image: String,
}

fn env() -> Option<(String, String, String)> {
    Some((
        std::env::var("FOGFREE_TEST_PB_URL").ok()?,
        std::env::var("FOGFREE_TEST_PB_EMAIL").ok()?,
        std::env::var("FOGFREE_TEST_PB_PASSWORD").ok()?,
    ))
}

#[tokio::test]
async fn create_list_update_and_upload_against_real_pocketbase() {
    let Some((url, email, password)) = env() else {
        eprintln!("skipping: FOGFREE_TEST_PB_* not set");
        return;
    };
    let client = Client::new(&url);
    client.auth_superuser(&email, &password).await.unwrap();

    let ext = format!("live-{}", std::process::id());
    let cam: Record = client
        .create(
            "cameras",
            &json!({ "source": "live-test", "external_id": ext, "lat": 46.9, "lon": 7.4 }),
        )
        .await
        .unwrap();

    let filter = format!("external_id = '{ext}'");
    let page: Page<Record> = client
        .list(
            "cameras",
            &ListQuery {
                filter: Some(&filter),
                ..ListQuery::default()
            },
        )
        .await
        .unwrap();
    assert_eq!(page.items.len(), 1);

    let _: Record = client
        .update("cameras", &cam.id, &json!({ "name": "Updated" }))
        .await
        .unwrap();

    // A 1x1 PNG.
    let png = vec![
        0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0, 0, 0, 0x0d, 0x49, 0x48, 0x44, 0x52, 0,
        0, 0, 1, 0, 0, 0, 1, 8, 6, 0, 0, 0, 0x1f, 0x15, 0xc4, 0x89, 0, 0, 0, 0x0d, 0x49, 0x44,
        0x41, 0x54, 0x78, 0x9c, 0x63, 0, 1, 0, 0, 5, 0, 1, 0x0d, 0x0a, 0x2d, 0xb4, 0, 0, 0, 0,
        0x49, 0x45, 0x4e, 0x44, 0xae, 0x42, 0x60, 0x82,
    ];
    let obs: Observation = client
        .create_with_file(
            "observations",
            &json!({ "camera": cam.id, "captured_at": "2026-12-12 12:00:00.000Z" }),
            FileUpload {
                field: "image".into(),
                file_name: "t.png".into(),
                mime_type: "image/png".into(),
                bytes: png,
            },
        )
        .await
        .unwrap();
    assert!(!obs.id.is_empty());
    assert!(
        std::path::Path::new(&obs.image)
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("png")),
        "stored file name: {}",
        obs.image
    );
}
