//! PocketBase stores datetimes as `2026-12-12 20:00:00.000Z` and empty dates
//! as `""`. Use with `#[serde(with = "fogfree_pocketbase::time")]` or
//! `#[serde(with = "fogfree_pocketbase::time::option")]`.

use chrono::{DateTime, NaiveDateTime, Utc};
use serde::{Deserialize, Deserializer, Serializer};

const FORMAT: &str = "%Y-%m-%d %H:%M:%S%.3fZ";

/// Formats a timestamp the way PocketBase stores it.
#[must_use]
pub fn format(dt: &DateTime<Utc>) -> String {
    dt.format(FORMAT).to_string()
}

/// Parses a PocketBase timestamp (also accepts RFC 3339).
///
/// # Errors
/// Returns a `chrono` parse error for anything else.
pub fn parse(s: &str) -> Result<DateTime<Utc>, chrono::ParseError> {
    NaiveDateTime::parse_from_str(s, FORMAT)
        .map(|n| n.and_utc())
        .or_else(|_| DateTime::parse_from_rfc3339(s).map(|d| d.with_timezone(&Utc)))
}

#[allow(clippy::missing_errors_doc)]
pub fn serialize<S: Serializer>(dt: &DateTime<Utc>, s: S) -> Result<S::Ok, S::Error> {
    s.serialize_str(&format(dt))
}

#[allow(clippy::missing_errors_doc)]
pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<DateTime<Utc>, D::Error> {
    let s = String::deserialize(d)?;
    parse(&s).map_err(serde::de::Error::custom)
}

/// Optional datetimes: `None` <-> `""`.
pub mod option {
    use super::{DateTime, Deserialize, Deserializer, Serializer, Utc};

    #[allow(clippy::missing_errors_doc, clippy::ref_option)]
    pub fn serialize<S: Serializer>(dt: &Option<DateTime<Utc>>, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&dt.as_ref().map(super::format).unwrap_or_default())
    }

    #[allow(clippy::missing_errors_doc)]
    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Option<DateTime<Utc>>, D::Error> {
        let s = String::deserialize(d)?;
        if s.is_empty() {
            return Ok(None);
        }
        super::parse(&s).map(Some).map_err(serde::de::Error::custom)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    #[test]
    fn round_trips_pocketbase_format() {
        let dt = Utc.with_ymd_and_hms(2026, 12, 12, 20, 0, 5).unwrap();
        assert_eq!(format(&dt), "2026-12-12 20:00:05.000Z");
        assert_eq!(parse("2026-12-12 20:00:05.000Z").unwrap(), dt);
        assert_eq!(parse("2026-12-12T20:00:05Z").unwrap(), dt);
    }
}
