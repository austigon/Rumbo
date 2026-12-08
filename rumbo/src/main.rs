mod bbox;
mod blm;
mod handlers;

use axum::{Router, routing::get};

use handlers::{base_handler, count_handler, lookup_handler, map_handler, map_page, root};

// application address
const ADDR: &str = "127.0.0.1:3000";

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
