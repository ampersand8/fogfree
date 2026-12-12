//! Thin typed client for the PocketBase REST API (ADR-0003, ADR-0004).
//!
//! Only what the workers need: superuser auth, list, create (JSON or with one
//! file) and update. Records are plain `serde` structs chosen by the caller.

pub mod time;

use serde::{Deserialize, Serialize, de::DeserializeOwned};
use tokio::sync::RwLock;

/// Errors returned by [`Client`].
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("HTTP request to PocketBase failed: {0}")]
    Http(#[from] reqwest::Error),
    #[error("PocketBase returned {status}: {message}")]
    Api {
        status: u16,
        message: String,
        body: String,
    },
    #[error("could not encode request body: {0}")]
    Encode(#[from] serde_json::Error),
}

pub type Result<T> = std::result::Result<T, Error>;

/// One page of a list response.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Page<T> {
    pub page: u32,
    pub per_page: u32,
    pub total_items: i64,
    pub total_pages: i64,
    pub items: Vec<T>,
}

/// Query options for [`Client::list`]. `filter` and `sort` use PocketBase syntax.
#[derive(Debug, Default, Clone)]
pub struct ListQuery<'a> {
    pub page: Option<u32>,
    pub per_page: Option<u32>,
    pub filter: Option<&'a str>,
    pub sort: Option<&'a str>,
}

/// A file to upload with [`Client::create_with_file`].
#[derive(Debug, Clone)]
pub struct FileUpload {
    pub field: String,
    pub file_name: String,
    pub mime_type: String,
    pub bytes: Vec<u8>,
}

#[derive(Debug)]
pub struct Client {
    base_url: String,
    http: reqwest::Client,
    // `RwLock` because many jobs share one client and read the token, while
    // re-authentication writes it.
    token: RwLock<Option<String>>,
}

impl Client {
    /// Creates a client for a PocketBase at `base_url`, e.g. `http://127.0.0.1:8090`.
    #[must_use]
    pub fn new(base_url: &str) -> Self {
        Self {
            base_url: base_url.trim_end_matches('/').to_owned(),
            http: reqwest::Client::new(),
            token: RwLock::new(None),
        }
    }

    /// Authenticates as a superuser and keeps the token for later requests.
    ///
    /// # Errors
    /// Fails on network errors or wrong credentials.
    pub async fn auth_superuser(&self, email: &str, password: &str) -> Result<()> {
        #[derive(Deserialize)]
        struct AuthResponse {
            token: String,
        }
        let req = self
            .http
            .post(self.url("/api/collections/_superusers/auth-with-password"))
            .json(&serde_json::json!({ "identity": email, "password": password }));
        let auth: AuthResponse = Self::send(req).await?;
        *self.token.write().await = Some(auth.token);
        Ok(())
    }

    /// Lists records of `collection`.
    ///
    /// # Errors
    /// Fails on network errors, API errors or records that don't match `T`.
    pub async fn list<T: DeserializeOwned>(
        &self,
        collection: &str,
        query: &ListQuery<'_>,
    ) -> Result<Page<T>> {
        let mut params: Vec<(&str, String)> = Vec::new();
        if let Some(p) = query.page {
            params.push(("page", p.to_string()));
        }
        if let Some(p) = query.per_page {
            params.push(("perPage", p.to_string()));
        }
        if let Some(f) = query.filter {
            params.push(("filter", f.to_owned()));
        }
        if let Some(s) = query.sort {
            params.push(("sort", s.to_owned()));
        }
        let req = self
            .http
            .get(self.records_url(collection, None))
            .query(&params);
        Self::send(self.authorize(req).await).await
    }

    /// Creates a record from a JSON body.
    ///
    /// # Errors
    /// Fails on network errors, validation errors or rule violations.
    pub async fn create<B: Serialize + ?Sized, T: DeserializeOwned>(
        &self,
        collection: &str,
        body: &B,
    ) -> Result<T> {
        let req = self
            .http
            .post(self.records_url(collection, None))
            .json(body);
        Self::send(self.authorize(req).await).await
    }

    /// Creates a record with one file field. Non-file fields go in PocketBase's
    /// `@jsonPayload` multipart field.
    ///
    /// # Errors
    /// Fails on network errors, validation errors or rule violations.
    pub async fn create_with_file<B: Serialize + ?Sized, T: DeserializeOwned>(
        &self,
        collection: &str,
        body: &B,
        file: FileUpload,
    ) -> Result<T> {
        let part = reqwest::multipart::Part::bytes(file.bytes)
            .file_name(file.file_name)
            .mime_str(&file.mime_type)?;
        let form = reqwest::multipart::Form::new()
            .text("@jsonPayload", serde_json::to_string(body)?)
            .part(file.field, part);
        let req = self
            .http
            .post(self.records_url(collection, None))
            .multipart(form);
        Self::send(self.authorize(req).await).await
    }

    /// Updates fields of an existing record.
    ///
    /// # Errors
    /// Fails on network errors, validation errors or rule violations.
    pub async fn update<B: Serialize + ?Sized, T: DeserializeOwned>(
        &self,
        collection: &str,
        id: &str,
        body: &B,
    ) -> Result<T> {
        let req = self
            .http
            .patch(self.records_url(collection, Some(id)))
            .json(body);
        Self::send(self.authorize(req).await).await
    }

    fn url(&self, path: &str) -> String {
        format!("{}{path}", self.base_url)
    }

    fn records_url(&self, collection: &str, id: Option<&str>) -> String {
        match id {
            Some(id) => self.url(&format!("/api/collections/{collection}/records/{id}")),
            None => self.url(&format!("/api/collections/{collection}/records")),
        }
    }

    async fn authorize(&self, req: reqwest::RequestBuilder) -> reqwest::RequestBuilder {
        match self.token.read().await.as_deref() {
            Some(token) => req.header(reqwest::header::AUTHORIZATION, token),
            None => req,
        }
    }

    async fn send<T: DeserializeOwned>(req: reqwest::RequestBuilder) -> Result<T> {
        let resp = req.send().await?;
        let status = resp.status();
        if status.is_success() {
            return Ok(resp.json().await?);
        }
        let body = resp.text().await.unwrap_or_default();
        let message = serde_json::from_str::<serde_json::Value>(&body)
            .ok()
            .and_then(|v| v.get("message").and_then(|m| m.as_str()).map(str::to_owned))
            .unwrap_or_else(|| status.canonical_reason().unwrap_or("error").to_owned());
        Err(Error::Api {
            status: status.as_u16(),
            message,
            body,
        })
    }
}
