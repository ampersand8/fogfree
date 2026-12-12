//! Coordinate helpers.

/// A WGS84 position in degrees.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LatLon {
    pub lat: f64,
    pub lon: f64,
}

/// Converts Swiss LV95 (EPSG:2056) easting/northing in metres to WGS84.
///
/// Uses swisstopo's approximate formulas, accurate to about 1 m, which is far
/// better than webcam coordinates need.
#[must_use]
pub fn lv95_to_wgs84(east: f64, north: f64) -> LatLon {
    // Auxiliary values in units of 1000 km, relative to the Bern origin.
    let y = (east - 2_600_000.0) / 1_000_000.0;
    let x = (north - 1_200_000.0) / 1_000_000.0;
    let lon =
        2.677_909_4 + 4.728_982 * y + 0.791_484 * y * x + 0.130_6 * y * x * x - 0.043_6 * y.powi(3);
    let lat = 16.902_389_2 + 3.238_272 * x
        - 0.270_978 * y * y
        - 0.002_528 * x * x
        - 0.044_7 * y * y * x
        - 0.014_0 * x.powi(3);
    // The formulas yield units of 10000"; convert to degrees.
    LatLon {
        lat: lat * 100.0 / 36.0,
        lon: lon * 100.0 / 36.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-4 // ~10 m
    }

    #[test]
    fn bern_origin() {
        let p = lv95_to_wgs84(2_600_000.0, 1_200_000.0);
        assert!(close(p.lat, 46.951_081) && close(p.lon, 7.438_637), "{p:?}");
    }

    #[test]
    fn swisstopo_reference_point() {
        // swisstopo example: E 2 700 000 / N 1 100 000 -> 46.044130 N, 8.730497 E.
        let p = lv95_to_wgs84(2_700_000.0, 1_100_000.0);
        assert!(close(p.lat, 46.044_130) && close(p.lon, 8.730_497), "{p:?}");
    }
}
