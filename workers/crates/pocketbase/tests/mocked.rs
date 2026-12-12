//! Client behaviour against a mocked PocketBase.

use fogfree_pocketbase::{Client, Error, ListQuery, Page};
use serde::Deserialize;
use serde_json::json;
use wiremock::matchers::{body_json, header, method, path, query_param};
use wiremock::{Mock, MockServer, ResponseTemplate};

#[derive(Debug, Deserialize, PartialEq)]
struct Cam {
    id: String,
    name: String,
}

async fn authed_client(server: &MockServer) -> Client {
    Mock::given(method("POST"))
        .and(path("/api/collections/_superusers/auth-with-password"))
        .and(body_json(
            json!({ "identity": "w@example.invalid", "password": "pw" }),
        ))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(json!({ "token": "tok123", "record": {} })),
        )
        .mount(server)
        .await;
    let client = Client::new(&server.uri());
    client
        .auth_superuser("w@example.invalid", "pw")
        .await
        .unwrap();
    client
}

#[tokio::test]
async fn list_sends_token_and_query_and_parses_page() {
    let server = MockServer::start().await;
    let client = authed_client(&server).await;
    Mock::given(method("GET"))
        .and(path("/api/collections/cameras/records"))
        .and(header("authorization", "tok123"))
        .and(query_param("filter", "enabled = true"))
        .and(query_param("perPage", "50"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "page": 1, "perPage": 50, "totalItems": 1, "totalPages": 1,
            "items": [{ "id": "c1", "name": "Rigi" }]
        })))
        .mount(&server)
        .await;

    let query = ListQuery {
        per_page: Some(50),
        filter: Some("enabled = true"),
        ..ListQuery::default()
    };
    let page: Page<Cam> = client.list("cameras", &query).await.unwrap();

    assert_eq!(page.total_items, 1);
    assert_eq!(
        page.items,
        vec![Cam {
            id: "c1".into(),
            name: "Rigi".into()
        }]
    );
}

#[tokio::test]
async fn api_errors_carry_status_and_message() {
    let server = MockServer::start().await;
    let client = authed_client(&server).await;
    Mock::given(method("POST"))
        .and(path("/api/collections/cameras/records"))
        .respond_with(ResponseTemplate::new(400).set_body_json(json!({
            "status": 400, "message": "Failed to create record.", "data": {}
        })))
        .mount(&server)
        .await;

    let err = client
        .create::<_, Cam>("cameras", &json!({}))
        .await
        .unwrap_err();

    match err {
        Error::Api {
            status, message, ..
        } => {
            assert_eq!(status, 400);
            assert_eq!(message, "Failed to create record.");
        }
        other => panic!("expected Api error, got {other:?}"),
    }
}

#[tokio::test]
async fn wrong_credentials_fail_auth() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/api/collections/_superusers/auth-with-password"))
        .respond_with(
            ResponseTemplate::new(400)
                .set_body_json(json!({ "message": "Failed to authenticate." })),
        )
        .mount(&server)
        .await;

    let result = Client::new(&server.uri()).auth_superuser("x", "y").await;

    assert!(matches!(result, Err(Error::Api { status: 400, .. })));
}
