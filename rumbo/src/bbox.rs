//! Map geometry: the lon/lat box the map is looking at, and the math for
//! moving it around. No network stuff in here, just arithmetic.

use serde::Deserialize;

/// Width of the rendered map image, in pixels.
pub const MAP_W: f64 = 800.0;
/// Height of the rendered map image, in pixels.
pub const MAP_H: f64 = 600.0;

/// A bounding box in plain lon/lat degrees (EPSG:4326).
///
/// Comes straight from the query string (`?xmin=&ymin=&xmax=&ymax=`). Any
/// missing fields fall back to [`Bbox::default`], which is all of Oregon.
#[derive(Deserialize)]
#[serde(default)]
pub struct Bbox {
    /// West edge (longitude).
    pub xmin: f64,
    /// South edge (latitude).
    pub ymin: f64,
    /// East edge (longitude).
    pub xmax: f64,
    /// North edge (latitude).
    pub ymax: f64,
}

impl Default for Bbox {
    /// Roughly the whole state of Oregon.
    fn default() -> Self {
        Self {
            xmin: -124.7,
            ymin: 41.9,
            xmax: -116.4,
            ymax: 46.3,
        }
    }
}

impl Bbox {
    fn width(&self) -> f64 {
        self.xmax - self.xmin
    }

    fn height(&self) -> f64 {
        self.ymax - self.ymin
    }

    /// The middle of the box as `(lon, lat)`.
    pub fn center(&self) -> (f64, f64) {
        (
            self.xmin + self.width() / 2.0,
            self.ymin + self.height() / 2.0,
        )
    }

    /// Slides the box by a fraction of its own size: `pan(0.5, 0.0)` moves
    /// it half a screen east, `pan(0.0, -0.5)` half a screen south.
    #[must_use]
    pub fn pan(&self, dx: f64, dy: f64) -> Bbox {
        let (w, h) = (self.width(), self.height());
        Self {
            xmin: self.xmin + dx * w,
            ymin: self.ymin + dy * h,
            xmax: self.xmax + dx * w,
            ymax: self.ymax + dy * h,
        }
    }

    /// Scales the box around its center. Under 1.0 zooms in, over 1.0 zooms out.
    #[must_use]
    pub fn zoom(&self, factor: f64) -> Bbox {
        let (cx, cy) = self.center();
        let half_w = factor * self.width() / 2.0;
        let half_h = factor * self.height() / 2.0;
        Self {
            xmin: cx - half_w,
            ymin: cy - half_h,
            xmax: cx + half_w,
            ymax: cy + half_h,
        }
    }

    /// Moves the box so the clicked pixel `(px, py)` on the map image becomes
    /// the new center. Size stays the same.
    ///
    /// Pixel y counts down from the top but latitude counts up, hence the flip.
    /// The mapping is linear, so it ignores Web Mercator stretching. That's
    /// close enough for recentering, but not survey-grade.
    #[must_use]
    pub fn recenter(&self, px: f64, py: f64) -> Bbox {
        let (w, h) = (self.width(), self.height());
        let lon = self.xmin + (px / MAP_W) * w;
        let lat = self.ymax - (py / MAP_H) * h;
        Self {
            xmin: lon - w / 2.0,
            ymin: lat - h / 2.0,
            xmax: lon + w / 2.0,
            ymax: lat + h / 2.0,
        }
    }

    /// The box as a query string for links and `<img>` srcs. The `&`s come
    /// out as `&amp;` so it can go straight into HTML attributes.
    pub fn to_query(&self) -> String {
        format!(
            "xmin={}&amp;ymin={}&amp;xmax={}&amp;ymax={}",
            self.xmin, self.ymin, self.xmax, self.ymax
        )
    }

    /// The box in ArcGIS's `bbox` parameter format: `xmin,ymin,xmax,ymax`.
    pub fn to_arcgis(&self) -> String {
        format!("{},{},{},{}", self.xmin, self.ymin, self.xmax, self.ymax)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    //  needed for testing float equality with slightly lower precision
    fn close_enough(a: f64, b: f64) -> bool {
        let diff = a - b;
        diff.abs() < 0.0000000001
    }
    #[test]
    fn test_helper() {
        assert!(!close_enough(1.0, 100.0));
        assert!(close_enough(1.0, 1.0));
    }

    #[test]
    fn test_zoom() {
        let orig_box = Bbox {
            xmin: 0.0,
            ymin: 0.0,
            xmax: 10.0,
            ymax: 10.0,
        };

        let test_box = orig_box.zoom(0.5);

        assert!(close_enough(test_box.xmin, 2.5));
        assert!(close_enough(test_box.ymin, 2.5));
        assert!(close_enough(test_box.xmax, 7.5));
        assert!(close_enough(test_box.ymax, 7.5));
    }

    #[test]
    fn test_pan() {
        let orig_box = Bbox {
            xmin: 0.0,
            ymin: 0.0,
            xmax: 10.0,
            ymax: 10.0,
        };

        let test_box = orig_box.pan(0.5, 0.0);

        assert!(close_enough(test_box.xmin, 5.0));
        assert!(close_enough(test_box.ymin, 0.0));
        assert!(close_enough(test_box.xmax, 15.0));
        assert!(close_enough(test_box.ymax, 10.0));
    }

    #[test]
    fn test_recenter_middle() {
        let orig_box = Bbox {
            xmin: 0.0,
            ymin: 0.0,
            xmax: 10.0,
            ymax: 10.0,
        };

        let test_box = orig_box.recenter(MAP_W / 2.0, MAP_H / 2.0);

        assert!(close_enough(test_box.xmin, 0.0));
        assert!(close_enough(test_box.ymin, 0.0));
        assert!(close_enough(test_box.xmax, 10.0));
        assert!(close_enough(test_box.ymax, 10.0));
    }

    #[test]
    fn test_recenter_topleft() {
        let orig_box = Bbox {
            xmin: 0.0,
            ymin: 0.0,
            xmax: 10.0,
            ymax: 10.0,
        };

        let test_box = orig_box.recenter(0.0, 0.0);

        assert!(close_enough(test_box.xmin, -5.0));
        assert!(close_enough(test_box.ymin, 5.0));
        assert!(close_enough(test_box.xmax, 5.0));
        assert!(close_enough(test_box.ymax, 15.0));
    }

    #[test]
    fn test_center() {
        let orig_box = Bbox {
            xmin: 0.0,
            ymin: 0.0,
            xmax: 10.0,
            ymax: 10.0,
        };

        assert!(close_enough(orig_box.center().0, 5.0));
        assert!(close_enough(orig_box.center().1, 5.0));
    }

    #[test]
    fn test_to_query() {
        let b = Bbox {
            xmin: -121.5,
            ymin: 43.5,
            xmax: -120.5,
            ymax: 44.2,
        };

        assert_eq!(
            b.to_query(),
            "xmin=-121.5&amp;ymin=43.5&amp;xmax=-120.5&amp;ymax=44.2"
        );
    }

    #[test]
    fn test_to_arcgis() {
        let b = Bbox {
            xmin: -121.5,
            ymin: 43.5,
            xmax: -120.5,
            ymax: 44.2,
        };

        assert_eq!(b.to_arcgis(), "-121.5,43.5,-120.5,44.2");
    }
}
