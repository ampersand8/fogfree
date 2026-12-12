//! Domain types shared by the fogfree workers.

pub mod geo;

use serde::{Deserialize, Serialize};

/// Classification of a single webcam image (REQ-0001/AC-02).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FogClass {
    /// The view is clear; no fog at or around the camera.
    Clear,
    /// The camera is inside the fog layer.
    InFog,
    /// The camera is above the fog and sees a fog surface below it.
    AboveFog,
    /// The image can't be judged (night, precipitation, lens problems, outage).
    Unusable,
}

impl FogClass {
    /// Whether this class tells us anything about the fog-top height.
    #[must_use]
    pub fn is_usable(self) -> bool {
        !matches!(self, FogClass::Unusable)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // covers: REQ-0001/AC-02 (class names used in PocketBase and the classifier schema)
    #[test]
    fn serializes_as_snake_case() {
        assert_eq!(
            serde_json::to_string(&FogClass::AboveFog).unwrap(),
            "\"above_fog\""
        );
        assert_eq!(
            serde_json::from_str::<FogClass>("\"in_fog\"").unwrap(),
            FogClass::InFog
        );
    }

    #[test]
    fn unusable_is_not_usable() {
        assert!(!FogClass::Unusable.is_usable());
        assert!(FogClass::Clear.is_usable());
    }
}
