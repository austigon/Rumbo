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
        let center_x = self.xmin + ( (self.xmax - self.xmin) / 2.0 );
        let center_y = self.ymin + ( (self.ymax - self.ymin) / 2.0 );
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
        let center_x = self.xmin + ( (self.xmax - self.xmin) / 2.0 );
        let center_y = self.ymin + ( (self.ymax - self.ymin) / 2.0 );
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
        let center_x = self.xmin + ( (self.xmax - self.xmin) / 2.0 );
        let center_y = self.ymin + ( (self.ymax - self.ymin) / 2.0 );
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

    pub fn to_query(&self) -> String {
        format!("xmin={}&amp;ymin={}&amp;xmax={}&amp;ymax={}",
            self.xmin,
            self.ymin,
            self.xmax,
            self.ymax
        )
    }
}
