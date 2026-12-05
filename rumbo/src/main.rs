use axum::{
    Router,
    body::Bytes,
    http::{StatusCode, header},
    response::IntoResponse,
    routing::get,
};
use serde::Deserialize;

const ADDR: &str = "127.0.0.1:3000";
const BLM_QUERY: &str = "https://gis.blm.gov/orarcgis/rest/services/Land_Status/BLM_OR_Management_Ownership_Dissolve/MapServer/0/query";
const BLM_MAP: &str = "https://gis.blm.gov/orarcgis/rest/services/Land_Status/BLM_OR_Management_Ownership_Dissolve/MapServer/export";
const ESRI_BASE: &str = "https://services.arcgisonline.com/arcgis/rest/services/World_Topo_Map/MapServer/export";

#[derive(Deserialize)]
struct BlmInfo {
    count: u32,
}

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/", get(root))
        .route("/count", get(count_handler))
        .route("/map.png", get(map_handler))
        .route("/base.png", get(base_handler));
    
    let listener = tokio::net::TcpListener::bind(ADDR).await.unwrap();
    println!("listening on {}", ADDR);
    
    axum::serve(listener, app).await.unwrap()
    
}   

async fn root() -> &'static str {
    "response"
}

async fn fetch_blm_count() -> Result<BlmInfo, reqwest::Error> {
    let params = [
        ("where", "PROPERTY_STATUS='BLM'"),
        ("returnCountOnly", "true"),
        ("f", "json")
    ];

    reqwest::Client::new()
        .get(BLM_QUERY)
        .query(&params)
        .send().await?
        .json().await
}

async fn count_handler() -> Result<String, (StatusCode, String)> {
    let info = fetch_blm_count().await.map_err(|err| ( StatusCode::BAD_GATEWAY, format!("{err}") ))?;
    Ok(format!("BLM count: {}", info.count))
}

async fn fetch_blm_map() -> Result<Bytes, reqwest::Error> {
    let params = [
        ("bbox", "-121.5,43.5,-120.5,44.2"),
        ("bboxSR", "4326"),
        ("imageSR", "3857"),
        ("size", "800,600"),
        ("format", "png"),
        ("transparent", "true"),
        ("layers", "show:0"),
        ("layerDefs", r#"{"0":"PROPERTY_STATUS='BLM'"}"#),
        ("f", "image"),
    ];
    
    reqwest::Client::new()
        .get(BLM_MAP)
        .query(&params)
        .send().await?
        .bytes().await
}

async fn map_handler() -> Result<impl IntoResponse, (StatusCode, String)> {
    let png = fetch_blm_map().await.map_err(|err| ( StatusCode::BAD_GATEWAY, format!("{err}") ))?;
    Ok(([(header::CONTENT_TYPE, "image/png")], png))
}

async fn fetch_base_map() -> Result<Bytes, reqwest::Error> {
    let params = [
        ("bbox", "-121.5,43.5,-120.5,44.2"),
        ("bboxSR", "4326"),
        ("imageSR", "3857"),
        ("size", "800,600"),
        ("format", "png"),
        ("f", "image"),
    ];
    
    reqwest::Client::new()
        .get(ESRI_BASE)
        .query(&params)
        .send().await?
        .bytes().await
}

async fn base_handler() -> Result<impl IntoResponse, (StatusCode, String)> {
    let png = fetch_base_map().await.map_err(|err| ( StatusCode::BAD_GATEWAY, format!("{err}") ))?;
    Ok(([(header::CONTENT_TYPE, "image/png")], png))
}

