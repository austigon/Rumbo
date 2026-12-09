use serde::Deserialize;

// Static map size constraints
pub const MAP_W: f64 = 800.0;
pub const MAP_H: f64 = 600.0;

#[derive(Deserialize)]
#[serde(default)]
pub struct Bbox {
    pub xmin: f64,
    pub ymin: f64,
    pub xmax: f64,
    pub ymax: f64,
}
impl Default for Bbox {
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
    pub fn pan(&self, dx: f64, dy: f64) -> Bbox {
        let center_x = self.xmin + ((self.xmax - self.xmin) / 2.0);
        let center_y = self.ymin + ((self.ymax - self.ymin) / 2.0);
        let width = 2.0 * (self.xmax - center_x);
        let height = 2.0 * (self.ymax - center_y);
        Self {
            xmin: self.xmin + (dx * width),
            ymin: self.ymin + (dy * height),
            xmax: self.xmax + (dx * width),
            ymax: self.ymax + (dy * height),
        }
    }

    pub fn zoom(&self, factor: f64) -> Bbox {
        let center_x = self.xmin + ((self.xmax - self.xmin) / 2.0);
        let center_y = self.ymin + ((self.ymax - self.ymin) / 2.0);
        let new_half_width = factor * (self.xmax - center_x);
        let new_half_height = factor * (self.ymax - center_y);

        Self {
            xmin: center_x - new_half_width,
            ymin: center_y - new_half_height,
            xmax: center_x + new_half_width,
            ymax: center_y + new_half_height,
        }
    }

    pub fn recenter(&self, px: f64, py: f64) -> Bbox {
        let center_x = self.xmin + ((self.xmax - self.xmin) / 2.0);
        let center_y = self.ymin + ((self.ymax - self.ymin) / 2.0);
        let width = 2.0 * (self.xmax - center_x);
        let height = 2.0 * (self.ymax - center_y);

        let clicked_longitude = self.xmin + ((px / MAP_W) * width);
        let clicked_latitude = self.ymax - ((py / MAP_H) * height);

        Self {
            xmin: clicked_longitude - width / 2.0,
            ymin: clicked_latitude - height / 2.0,
            xmax: clicked_longitude + width / 2.0,
            ymax: clicked_latitude + height / 2.0,
        }
    }
    pub fn center(&self) -> (f64, f64) {
        let center_x = self.xmin + ((self.xmax - self.xmin) / 2.0);
        let center_y = self.ymin + ((self.ymax - self.ymin) / 2.0);

        (center_x, center_y)
    }

    pub fn to_query(&self) -> String {
        format!(
            "xmin={}&amp;ymin={}&amp;xmax={}&amp;ymax={}",
            self.xmin, self.ymin, self.xmax, self.ymax
        )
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
}
