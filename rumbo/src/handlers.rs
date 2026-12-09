//! The website itself: one Axum handler per route, plus the HTML for the map
//! page and the "who manages this spot?" panel.

use axum::{
    extract::{Query, State},
    http::{StatusCode, header},
    response::{Html, IntoResponse, Redirect},
};
use serde::Deserialize;

use crate::bbox::{Bbox, MAP_H, MAP_W};
use crate::blm::{LandInfo, fetch_base_map, fetch_blm_count, fetch_blm_map, fetch_ownership};

/// Where the user clicked on the map image, in pixels. The browser sends these
/// as `click.x`/`click.y` when an `<input type="image" name="click">` is clicked.
/// Both are `None` on a normal page load.
#[derive(Deserialize)]
pub struct Click {
    #[serde(rename = "click.x")]
    x: Option<f64>,
    #[serde(rename = "click.y")]
    y: Option<f64>,
}

/// Camping rules, shown only when the clicked spot is BLM land.
const RULES_HTML: &str = r#"
  <div class="rules">
    <h3>Dispersed camping on BLM land</h3>
    <ul>
      <li>Generally allowed unless posted "Closed to Camping."</li>
      <li>Stay up to 14 days in any 28-day period, then move at least 25 miles.</li>
      <li>At developed recreation sites, camp only in designated sites.</li>
      <li>Check current <a href="https://www.blm.gov/orwafire">fire restrictions</a> before you go.</li>
    </ul>
    <p class="caveat">BLM land isn't always reachable by public road. It can be surrounded by private land, so confirm legal access before you go.</p>
  </div>"#;

/// Shown in place of the panel when BLM couldn't be reached.
const LOOKUP_FAILED_HTML: &str = r#"<section class="lookup"><p>Lookup unavailable right now. The map still works; try again shortly.</p></section>"#;

/// Fills in the lookup panel for a spot with a land record.
fn found_html(lon: f64, lat: f64, agency: &str, place: &str, origin: &str, rules: &str) -> String {
    format!(
        r#"
<section class="lookup">
  <h2>{agency}</h2>
  <p class="coords">{lat:.5}, {lon:.5}</p>
  <dl>
    <dt>Place</dt><dd>{place}</dd>
    <dt>Land origin</dt><dd>{origin}</dd>
  </dl>
  {rules}
  <p class="note">Location is approximate. Zoom in before clicking for a more precise lookup.</p>
</section>"#
    )
}

/// The lookup panel for a spot with no land record (e.g. the ocean).
fn not_found_html(lon: f64, lat: f64) -> String {
    format!(
        r#"<section class="lookup"><p>No land record found at {lat:.5}, {lon:.5}.</p></section>"#
    )
}

/// Turns an upstream fetch error into a 502, since it's their server that failed, not ours.
fn bad_gateway(err: reqwest::Error) -> (StatusCode, String) {
    (StatusCode::BAD_GATEWAY, err.to_string())
}

/// `/`: nothing to see here yet, so send people to the map.
pub async fn root() -> Redirect {
    Redirect::to("/map")
}

/// `/count`: plain-text count of BLM polygons. A quick check that BLM is up.
pub async fn count_handler(
    State(client): State<reqwest::Client>,
) -> Result<String, (StatusCode, String)> {
    let info = fetch_blm_count(&client).await.map_err(bad_gateway)?;
    Ok(format!("BLM count: {}", info.count))
}

/// `/map.png`: the transparent BLM land overlay for a bounding box.
pub async fn map_handler(
    Query(params): Query<Bbox>,
    State(client): State<reqwest::Client>,
) -> Result<impl IntoResponse, (StatusCode, String)> {
    let png = fetch_blm_map(&client, &params).await.map_err(bad_gateway)?;
    Ok(([(header::CONTENT_TYPE, "image/png")], png))
}

/// `/base.png`: the topo base map for a bounding box.
pub async fn base_handler(
    Query(params): Query<Bbox>,
    State(client): State<reqwest::Client>,
) -> Result<impl IntoResponse, (StatusCode, String)> {
    let png = fetch_base_map(&client, &params)
        .await
        .map_err(bad_gateway)?;
    Ok(([(header::CONTENT_TYPE, "image/png")], png))
}

/// Picks the right panel for a lookup result: details (plus camping rules if
/// it's BLM), or "nothing here".
fn land_panel(lon: f64, lat: f64, info: Option<&LandInfo>) -> String {
    match info {
        Some(info) => {
            let place = info.place.as_deref().unwrap_or("Unnamed");
            let origin = info.origin.as_deref().unwrap_or("Unknown");
            let rules = if info.is_blm { RULES_HTML } else { "" };

            found_html(lon, lat, &info.agency, place, origin, rules)
        }
        None => not_found_html(lon, lat),
    }
}

/// `/map`: the main page. Shows the base map with BLM land on top, plus
/// pan/zoom links.
///
/// Clicking the map recenters on that spot and looks up who manages it. If
/// the lookup fails, the map still renders and the panel says so.
pub async fn map_page(
    Query(bbox): Query<Bbox>,
    Query(click): Query<Click>,
    State(client): State<reqwest::Client>,
) -> Html<String> {
    let (bbox, panel) = if let (Some(x), Some(y)) = (click.x, click.y) {
        let new_box = bbox.recenter(x, y);
        let (lon, lat) = new_box.center();
        let result = fetch_ownership(&client, lon, lat).await;
        let panel = match result {
            Ok(response) => land_panel(lon, lat, response.land_info().as_ref()),
            Err(err) => {
                eprintln!("lookup failed: {err}");
                LOOKUP_FAILED_HTML.to_string()
            }
        };
        (new_box, panel)
    } else {
        (bbox, String::new())
    };

    let here = bbox.to_query();
    let north = bbox.pan(0.0, 0.5).to_query();
    let south = bbox.pan(0.0, -0.5).to_query();
    let east = bbox.pan(0.5, 0.0).to_query();
    let west = bbox.pan(-0.5, 0.0).to_query();
    let zoom_in = bbox.zoom(0.5).to_query();
    let zoom_out = bbox.zoom(2.0).to_query();

    let Bbox {
        xmin,
        ymin,
        xmax,
        ymax,
    } = bbox;

    Html(format!(
        r#"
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
        .lookup {{ margin-top: 1rem; padding: 0.75rem 1rem; border: 1px solid #ccc; border-radius: 0.4rem; max-width: 800px; }}
        .lookup h2 {{ margin: 0 0 0.25rem; font-size: 1.2rem; }}
        .lookup .coords {{ font-family: ui-monospace, monospace; color: #555; margin: 0 0 0.5rem; }}
        .lookup dl {{ display: grid; grid-template-columns: max-content 1fr; gap: 0.25rem 1rem; margin: 0.5rem 0; }}
        .lookup dt {{ font-weight: 600; }}
        .lookup dd {{ margin: 0; }}
        .rules {{ background: #eef6ee; border-left: 4px solid #3a7d44; padding: 0.5rem 0.75rem; margin: 0.75rem 0; }}
        .rules h3 {{ margin: 0 0 0.25rem; font-size: 1rem; }}
        .caveat, .note {{ font-size: 0.85rem; color: #555; }}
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
            <input type="image" name="click" src="/base.png?{here}" width="{MAP_W}" height="{MAP_H}" alt="Topographic base map; click to recenter">
            <img class="overlay" src="/map.png?{here}" alt="BLM-managed land">
        </form>
      {panel}
      <p class="credit">Base map: Esri and its data providers. Land status: Bureau of Land Management.</p>
    </body>
    </html>
    "#
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn info(is_blm: bool) -> LandInfo {
        LandInfo {
            agency: "Some Agency".to_string(),
            origin: None,
            place: None,
            is_blm,
        }
    }

    #[test]
    fn test_land_panel_blm_shows_rules() {
        let panel = land_panel(-117.5, 43.0, Some(&info(true)));
        assert!(panel.contains("Dispersed camping"));
        assert!(panel.contains("Unnamed"));
        assert!(panel.contains("43.00000, -117.50000"));
    }

    #[test]
    fn test_land_panel_non_blm_hides_rules() {
        let panel = land_panel(-121.0, 43.8, Some(&info(false)));
        assert!(!panel.contains("Dispersed camping"));
    }

    #[test]
    fn test_land_panel_none() {
        let panel = land_panel(-125.5, 44.0, None);
        assert!(panel.contains("No land record"));
    }
}
