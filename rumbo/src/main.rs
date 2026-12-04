use axum::{Router, routing::get};
use serde::Deserialize;

const ADDR: &str = "127.0.0.1:3000";
const BLM_QUERY: &str = "https://gis.blm.gov/orarcgis/rest/services/Land_Status/BLM_OR_Management_Ownership_Dissolve/MapServer/0/query";

#[derive(Deserialize)]
struct BlmInfo {
    count: u32,
}

#[tokio::main]
async fn main() {
    let app = Router::new().route("/", get(root));

    let listener = tokio::net::TcpListener::bind(ADDR).await.unwrap();
    println!("listening on {}", ADDR);

    let info = fetch_blm_count().await.unwrap();
    println!("BLM count: {}", info.count);

    axum::serve(listener, app).await.unwrap()
}

async fn root() -> &'static str {
    "response"
}

async fn fetch_blm_count() -> Result<BlmInfo, reqwest::Error> {
    let params = [
        ("where", "PROPERTY_STATUS='BLM'"),
        ("returnCountOnly", "true"),
        ("f", "json"),
    ];

    reqwest::Client::new()
        .get(BLM_QUERY)
        .query(&params)
        .send()
        .await?
        .json()
        .await
}
