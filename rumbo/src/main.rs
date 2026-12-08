use axum::{
    Router,
    body::Bytes,
    http::{StatusCode, header},
    response::{IntoResponse, Html},
    extract::{Query, State},
    routing::get,
};
use serde::Deserialize;

// application address
const ADDR: &str = "127.0.0.1:3000";

// URL's
const BLM_QUERY: &str = "https://gis.blm.gov/orarcgis/rest/services/Land_Status/BLM_OR_Management_Ownership_Dissolve/MapServer/0/query";
const BLM_MAP: &str = "https://gis.blm.gov/orarcgis/rest/services/Land_Status/BLM_OR_Management_Ownership_Dissolve/MapServer/export";
const ESRI_BASE: &str = "https://services.arcgisonline.com/arcgis/rest/services/World_Topo_Map/MapServer/export";
const BLM_OWNERSHIP: &str = "https://gis.blm.gov/orarcgis/rest/services/Land_Status/BLM_OR_Ownership/MapServer/0/query";


// Static map size constraints
const MAP_W: f64 = 800.0;
const MAP_H: f64 = 600.0;

//
// Structs
//

#[derive(Deserialize)]
struct BlmInfo {
    count: u32,
}

#[derive(Deserialize)]
struct Click {
    #[serde(rename = "click.x")]
    x: Option<f64>,
    #[serde(rename = "click.y")]
    y: Option<f64>,
}

#[derive(Deserialize)]
#[serde(default)]
struct Bbox {
    xmin: f64,
    ymin: f64,
    xmax: f64,
    ymax: f64,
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
    fn pan(&self, dx: f64, dy: f64) -> Bbox {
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

    fn zoom(&self, factor: f64) -> Bbox {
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

    fn recenter(&self, px: f64, py: f64) -> Bbox {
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

    fn to_query(&self) -> String {
        format!("xmin={}&amp;ymin={}&amp;xmax={}&amp;ymax={}",
            self.xmin,
            self.ymin,
            self.xmax,
            self.ymax
        )
    }
}

#[derive(Deserialize, Debug)]
struct QueryResponse {
    features: Vec<Feature>,
}


#[derive(Deserialize, Debug)]
struct Feature {
    attributes: Ownership,
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
struct Ownership {
    property_status: Option<String>,
    federal_status: Option<String>,
    juris_name: Option<String>,
}

#[derive(Deserialize)]
struct Point {
    lon: f64,
    lat: f64,
}

//
// Main
//

#[tokio::main]
async fn main() {
    let client = reqwest::Client::new();

    let app = Router::new()
        .route("/", get(root))
        .route("/count", get(count_handler))
        .route("/map.png", get(map_handler))
        .route("/base.png", get(base_handler))
        .route("/map", get(map_page))
        .route("/lookup", get(lookup_handler))
        .with_state(client);
    
    let listener = tokio::net::TcpListener::bind(ADDR).await.unwrap();
    println!("listening on {}", ADDR);
    
    axum::serve(listener, app).await.unwrap()
}   

//
// Functions
//

async fn root() -> &'static str {
    "response"
}

async fn fetch_blm_count(client: &reqwest::Client) -> Result<BlmInfo, reqwest::Error> {
    let params = [
        ("where", "PROPERTY_STATUS='BLM'"),
        ("returnCountOnly", "true"),
        ("f", "json")
    ];

    client.get(BLM_QUERY)
        .query(&params)
        .send().await?
        .json().await
}

async fn count_handler(State(client): State<reqwest::Client>) -> Result<String, (StatusCode, String)> {
    let info = fetch_blm_count(&client).await.map_err(|err| ( StatusCode::BAD_GATEWAY, format!("{err}") ))?;
    Ok(format!("BLM count: {}", info.count))
}

async fn fetch_blm_map(bbox: &Bbox, client: &reqwest::Client) -> Result<Bytes, reqwest::Error> {
    let bounds = format!("{},{},{},{}", bbox.xmin, bbox.ymin, bbox.xmax, bbox.ymax);
    let params = [
        ("bbox", bounds.as_str()),
        ("bboxSR", "4326"),
        ("imageSR", "3857"),
        ("size", "800,600"),
        ("format", "png"),
        ("transparent", "true"),
        ("layers", "show:0"),
        ("layerDefs", r#"{"0":"PROPERTY_STATUS='BLM'"}"#),
        ("f", "image"),
    ];
    
    client.get(BLM_MAP)
        .query(&params)
        .send().await?
        .bytes().await
}

async fn map_handler(Query(params): Query<Bbox>, State(client): State<reqwest::Client>) -> Result<impl IntoResponse, (StatusCode, String)> {
    let png = fetch_blm_map(&params, &client).await.map_err(|err| ( StatusCode::BAD_GATEWAY, format!("{err}") ))?;
    Ok(([(header::CONTENT_TYPE, "image/png")], png))
}

async fn fetch_base_map(bbox: &Bbox, client: &reqwest::Client) -> Result<Bytes, reqwest::Error> {
    let bounds = format!("{},{},{},{}", bbox.xmin, bbox.ymin, bbox.xmax, bbox.ymax);
    let params = [
        ("bbox", bounds.as_str()),
        ("bboxSR", "4326"),
        ("imageSR", "3857"),
        ("size", "800,600"),
        ("format", "png"),
        ("f", "image"),
    ];
    
    client.get(ESRI_BASE)
        .query(&params)
        .send().await?
        .bytes().await
}

async fn base_handler(Query(params): Query<Bbox>, State(client): State<reqwest::Client>) -> Result<impl IntoResponse, (StatusCode, String)> {
    let png = fetch_base_map(&params, &client).await.map_err(|err| ( StatusCode::BAD_GATEWAY, format!("{err}") ))?;
    Ok(([(header::CONTENT_TYPE, "image/png")], png))
}

async fn fetch_ownership(client: &reqwest::Client, lon: f64, lat: f64) -> Result<QueryResponse, reqwest::Error> {
    let coords = format!("{},{}", lon, lat);
    let params = [
        ("geometry", coords.as_str()),
        ("geometryType", "esriGeometryPoint"),
        ("inSR", "4326"),
        ("spatialRel", "esriSpatialRelIntersects"),
        ("outFields", "PROPERTY_STATUS,FEDERAL_STATUS,JURIS_NAME"),
        ("returnGeometry", "false"),
        ("f", "json"),
    ];

    client.get(BLM_OWNERSHIP)
        .query(&params)
        .send().await?
        .json().await
}

async fn lookup_handler(Query(Point { lon, lat }): Query<Point>, State(client): State<reqwest::Client>) -> Result<String, (StatusCode, String)> {
    let response = fetch_ownership(&client, lon, lat).await.map_err(|err| ( StatusCode::BAD_GATEWAY, format!("{err}") ))?;
    Ok(format!("{:?}", response))
}

fn agency_name(code: &str) -> &str {
    match code {
        "BLM" => "Bureau of Land Management",
        "USFS" => "U.S. Forest Service",
        "NPS" => "National Park Service",
        "FWS" => "U.S. Fish and Wildlife Service",
        "BR" => "Bureau of Reclamation",
        "BIA" => "Bureau of Indian Affairs",
        "COE" => "Corps of Engineers",
        "DOD" => "Department of Defense",
        "WATER" => "Water",
        "ST" => "State of Oregon",
        "PV" => "Private",
        _ => code,
    }
}

fn land_origin(code: &str) -> &str {
    match code {
        "PD" => "Original public domain",
        "OC" => "Revested Oregon & California Railroad lands",
        "CB" => "Revested Coos Bay Wagon Road lands",
        "AQ" => "Other land acquisitions",
        "LWCF" => "Acquired with the Land and Water Conservation Fund",
        "LU" => "Land Utilization Projects",
        "HST" => "Historic state lands",
        "IAF" | "IAT" => "Indian fee / trust lands",
        "UND" => "Undetermined ownership",
        _ => code,
    }
}

async fn map_page(Query(bbox): Query<Bbox>, Query(click): Query<Click>) -> Html<String> {
    let bbox = if let (Some(x), Some(y)) = (click.x, click.y) {
        bbox.recenter(x, y)
    }
    else {
        bbox
    };

    let here = bbox.to_query();
    let north = bbox.pan(0.0, 0.5).to_query();
    let south = bbox.pan(0.0, -0.5).to_query();
    let east = bbox.pan(0.5, 0.0).to_query();
    let west = bbox.pan(-0.5, 0.0).to_query();
    let zoom_in = bbox.zoom(0.5).to_query();
    let zoom_out = bbox.zoom(2.0).to_query();
    
    let Bbox { xmin, ymin, xmax, ymax } = bbox;

    Html(format!(r#"
    <!DOCTYPE html>
    <html lang="en">
    <head>
      <meta charset="utf-8">
      <meta name="viewport" content="width=device-width, initial-scale=1">
      <title>Rumbo</title>
      <style>
        body {{ font-family: system-ui, sans-serif; margin: 1rem; }}
        .map {{ position: relative; display: inline-block; max-width: 100%; }}
        .map img, .map input[type=image] {{ display: block; max-width: 100%; height: auto; }}
        .map .overlay {{ position: absolute; top: 0; left: 0; width: 100%; opacity: 0.6; pointer-events: none; }}
        .controls {{ display: flex; flex-wrap: wrap; gap: 0.5rem; margin: 0.5rem 0; }}
        .controls a {{ padding: 0.5rem 0.9rem; border: 1px solid #999; border-radius: 0.4rem;
                       text-decoration: none; color: #222; background: #f4f4f4; }}
        .credit {{ font-size: 0.8rem; color: #555; }}
      </style>
    </head>
    <body>
      <h1>Rumbo</h1>
      <nav class="controls">
        <a href="/map?{west}">&larr; West</a>
        <a href="/map?{north}">&uarr; North</a>
        <a href="/map?{south}">&darr; South</a>
        <a href="/map?{east}">East &rarr;</a>
        <a href="/map?{zoom_in}">+ Zoom in</a>
        <a href="/map?{zoom_out}">&minus; Zoom out</a>
        <a href="/map">Reset</a>
      </nav>
        <form class="map" method="get" action="/map">
            <input type="hidden" name="xmin" value="{xmin}">
            <input type="hidden" name="ymin" value="{ymin}">
            <input type="hidden" name="xmax" value="{xmax}">
            <input type="hidden" name="ymax" value="{ymax}">
            <input type="image" name="click" src="/base.png?{here}" width="800" height="600" alt="Topographic base map; click to recenter">
            <img class="overlay" src="/map.png?{here}" alt="BLM-managed land">
        </form>
      <p class="credit">Base map: Esri and its data providers. Land status: Bureau of Land Management.</p>
    </body>
    </html>
    "#))
}
