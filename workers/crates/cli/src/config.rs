//! Configuration from environment variables (never from committed files).

use anyhow::{Context, Result};

/// Settings shared by all jobs.
#[derive(Debug, Clone)]
#[allow(clippy::struct_field_names)] // mirrors the FOGFREE_PB_* variable names
pub struct Config {
    /// `FOGFREE_PB_URL`, default `http://127.0.0.1:8090`.
    pub pb_url: String,
    /// `FOGFREE_PB_EMAIL`: superuser the workers log in as.
    pub pb_email: String,
    /// `FOGFREE_PB_PASSWORD`.
    pub pb_password: String,
}

impl Config {
    /// Reads the configuration from the process environment.
    ///
    /// # Errors
    /// Fails when a required variable is missing.
    pub fn from_env() -> Result<Self> {
        Self::from_lookup(|k| std::env::var(k).ok())
    }

    fn from_lookup(get: impl Fn(&str) -> Option<String>) -> Result<Self> {
        Ok(Self {
            pb_url: get("FOGFREE_PB_URL").unwrap_or_else(|| "http://127.0.0.1:8090".into()),
            pb_email: get("FOGFREE_PB_EMAIL").context("FOGFREE_PB_EMAIL is not set")?,
            pb_password: get("FOGFREE_PB_PASSWORD").context("FOGFREE_PB_PASSWORD is not set")?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_url_and_requires_credentials() {
        let cfg = Config::from_lookup(|k| match k {
            "FOGFREE_PB_EMAIL" => Some("w@example.invalid".into()),
            "FOGFREE_PB_PASSWORD" => Some("pw".into()),
            _ => None,
        })
        .unwrap();
        assert_eq!(cfg.pb_url, "http://127.0.0.1:8090");

        let err = Config::from_lookup(|_| None).unwrap_err();
        assert!(err.to_string().contains("FOGFREE_PB_EMAIL"));
    }
}
