use axum::{
    http::{StatusCode, header},
    response::{IntoResponse, Html},
    extract::{Query, State},
};
use serde::Deserialize;

use crate::bbox::Bbox;
use crate::blm::{fetch_blm_count, fetch_blm_map, fetch_base_map, fetch_ownership};

#[derive(Deserialize)]
pub struct Click {
    #[serde(rename = "click.x")]
    x: Option<f64>,
    #[serde(rename = "click.y")]
    y: Option<f64>,
}

#[derive(Deserialize)]
pub struct Point {
    lon: f64,
    lat: f64,
}

pub async fn root() -> &'static str {
    "response"
}

pub async fn count_handler(State(client): State<reqwest::Client>) -> Result<String, (StatusCode, String)> {
    let info = fetch_blm_count(&client).await.map_err(|err| ( StatusCode::BAD_GATEWAY, format!("{err}") ))?;
    Ok(format!("BLM count: {}", info.count))
}

pub async fn map_handler(Query(params): Query<Bbox>, State(client): State<reqwest::Client>) -> Result<impl IntoResponse, (StatusCode, String)> {
    let png = fetch_blm_map(&params, &client).await.map_err(|err| ( StatusCode::BAD_GATEWAY, format!("{err}") ))?;
    Ok(([(header::CONTENT_TYPE, "image/png")], png))
}

pub async fn base_handler(Query(params): Query<Bbox>, State(client): State<reqwest::Client>) -> Result<impl IntoResponse, (StatusCode, String)> {
    let png = fetch_base_map(&params, &client).await.map_err(|err| ( StatusCode::BAD_GATEWAY, format!("{err}") ))?;
    Ok(([(header::CONTENT_TYPE, "image/png")], png))
}

pub async fn lookup_handler(Query(Point { lon, lat }): Query<Point>, State(client): State<reqwest::Client>) -> Result<String, (StatusCode, String)> {
    let response = fetch_ownership(&client, lon, lat).await.map_err(|err| ( StatusCode::BAD_GATEWAY, format!("{err}") ))?;
    Ok(format!("{:?}", response))
}

pub async fn map_page(Query(bbox): Query<Bbox>, Query(click): Query<Click>) -> Html<String> {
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
