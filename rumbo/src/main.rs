use axum::{Router, routing::get};
use serde::Deserialize;
use axum::http::StatusCode;

const ADDR: &str = "127.0.0.1:3000";
const BLM_QUERY: &str = "https://gis.blm.gov/orarcgis/rest/services/Land_Status/BLM_OR_Management_Ownership_Dissolve/MapServer/0/query";

#[derive(Deserialize)]
struct BlmInfo {
    count: u32,
}

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/", get(root))
        .route("/count", get(count_handler));
    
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
