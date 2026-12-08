# Rumbo — Oregon Dispersed Camping Map (Rust)

Course project for CS 523 Rust Programming, due at the end of the fall 2026 term. A simple, phone-friendly website showing where dispersed camping on BLM land in Oregon is legal, with the rules that apply. Free, with no login or paywall; that's the point of the project, so never add auth.

## Working agreement (read first)

The author is learning Rust and wants to **write all the code themselves**.

- **Do not create or edit source files** unless explicitly asked. Read files to review them instead.
- **Exception: HTML and CSS.** The author wants to focus on Rust, so supply finished HTML/CSS (templates, page markup, styles) when a step needs it. Show it for them to paste; don't write it into their files unless asked.
- When reviewing, point out each problem and explain *why* it's wrong. Give hints, not finished code.
- Walk through new work **one substep at a time**: explain the concept (using a metaphor), then give a short task. Wait for the author's code before moving on.
- Explain any command, flag, attribute, trait, or compiler error you mention.
- Be concise and direct. A slight medieval/renaissance flavor in wording is welcome. Don't end every reply with an offer of more help.
- If unsure about a crate API, check docs.rs for the installed version rather than guessing; APIs change between versions.
- Answers to the name "clanker".

## Instructor constraints

- **No frontend framework.** Server-side rendering only.
- **Objective 1:** an Axum backend that fetches and displays text data from the BLM API.
- **Objective 2:** render static maps with the BLM land layer.

## Repo layout and tooling

- The repo root holds docs only: `README.md` (public overview), `LICENSE`, `project_notes.md` (data-source links), and `proposal.pdf` (the only design doc; read it with `pdftotext -layout proposal.pdf -`). `Proposal.odt` is its editable source. Both are binary, so don't edit them.
- The code is a single binary crate in `rumbo/`. Run cargo from there (`cd rumbo && cargo run`). There is no workspace `Cargo.toml` at the root.
- `.gitignore` excludes `target/` and Vim swap files. Never commit build output.
- Edition 2024 needs Rust 1.85 or newer. The toolchain is Fedora's `cargo` from dnf (1.100), not rustup, so `rustup` commands may not work.
- Git: `main` tracks `origin` at `git@github.com:austigon/Rumbo.git` (SSH). No tests and no CI yet.
- License: the README claims dual MIT OR Apache-2.0 and links to `LICENSE-MIT` and `LICENSE-APACHE`, but only an MIT `LICENSE` exists. Unresolved.

## Stack

| Crate | Version | Features | Notes |
|---|---|---|---|
| axum | 0.8.x | — | Path params are `/{id}` (not `/:id`). Serve with `tokio::net::TcpListener` + `axum::serve` (not `axum::Server::bind`). |
| tokio | 1.x | `full` | |
| reqwest | 0.13.x | `json`, `query` | **In 0.13, `.query()` and `.form()` are off by default** and need their features. |
| serde | 1.x | `derive` | |

## Current state (as of Dec 5, 2026)

`rumbo/src/main.rs` has:
- consts `ADDR`, `BLM_QUERY` (Dissolve layer `/query`), `BLM_MAP` (Dissolve MapServer `/export`), `ESRI_BASE` (World_Topo `/export`)
- routes: `/` (placeholder text), `/count` (BLM polygon count), `/map.png` (BLM overlay PNG), `/base.png` (Esri base PNG), `/map` (HTML page stacking the two, with attribution)
- one `reqwest::Client` made in `main`, shared via `.with_state(client)`; fetching handlers take `State(client): State<reqwest::Client>` and pass `&client` to fetch fns (which take `client: &reqwest::Client`); handlers return `Result<_, (StatusCode, String)>` and turn upstream failures into 502 via `map_err` + `?`
- consts `MAP_W`/`MAP_H` (800.0/600.0); `struct Click` (`Option<f64>` x/y renamed from `click.x`/`click.y`)
- `impl Bbox`: `pan`, `zoom`, `to_query`, `recenter`. `map_page` takes `Query(bbox)` and `Query(click)`, shadows `bbox` with the recentered box when both click coords are present, destructures it for the form's hidden inputs, builds seven neighbor query strings for the nav links, and returns `Html<String>` from `format!` over an inline raw-string template (CSS braces doubled)
- `/map.png` and `/base.png` take `?xmin=&ymin=&xmax=&ymax=` (`Query<Bbox>`, four `f64`s); fetch fns take `&Bbox` and `format!` the ArcGIS bbox string. Size `800,600` is still hardcoded in both. `/map` takes the same four params and passes them into both `<img>` srcs. Missing params fall back to `Bbox::default()` (all of Oregon) via `#[serde(default)]`.

Working map at `/map` with pan/zoom/reset links (Dec 4) and click-to-recenter (Dec 5). Default view: all of Oregon.

## Plan

Done:
1. ~~Query the BLM REST API in a browser~~
2. ~~Hello-world Axum server~~
3. ~~Fetch with reqwest and deserialize with serde~~
4. ~~Serve the fetched count from a `/count` route~~

5a. ~~`count_handler` returns `Result<String, (StatusCode, String)>`; failures become 502 via `map_err` + `?`~~

**Priority (Dec 4):** get a working basic map ASAP. Defer the custom error type (5b) and other polish. Fast path to the map:
- ~~A. `/map.png`: proxy the BLM export PNG (reqwest `.bytes()`, return with a `Content-Type: image/png` header).~~ Done Dec 4: `fetch_blm_map()` + `map_handler` returning `Result<impl IntoResponse, (StatusCode, String)>`, hardcoded Bend bbox.
- ~~B1. `/base.png`: proxy the Esri World_Topo export (`ESRI_BASE` const, `fetch_base_map`, `base_handler`).~~ Done Dec 4. Bbox/size are duplicated in both fetch fns until C.
- ~~B2. `/map`: server-rendered HTML page stacking the base map image under `/map.png` with CSS, plus the attribution.~~ Done Dec 4.
- ~~C1. `/map.png` and `/base.png` take `?bbox=` via `Query<BoundingBox>` (`bbox: String`); fetch fns take `bbox: &str`.~~ Done Dec 4. Missing bbox → Axum's 400. `/map` page's `<img>` tags send no bbox yet, so they're broken until C2.
- ~~C2a~~ (done Dec 4). **Decided Dec 4: four query params** (`?xmin=&ymin=&xmax=&ymax=`), not one `bbox=` string. `#[derive(Deserialize)] struct Bbox` with four `f64` fields (`xmin`, `ymin`, `xmax`, `ymax`, each declared separately) replaces `BoundingBox`; `Query<Bbox>` rejects non-numbers with 400, so no `parse_bbox` and no HTML injection. Fetch fns take `&Bbox` and `format!` the ArcGIS `bbox` string.
- ~~C2b. `/map` takes `Query<Bbox>`, returns `Html<String>` built with `format!` (CSS braces doubled as `{{ }}`), `<img>` srcs carry the bbox.~~ Done Dec 4: destructured `Query(Bbox { xmin, .. })`, `Html(format!(r#"..."#))`.
- ~~C3a. Default view: `impl Default for Bbox` (all of Oregon) + `#[serde(default)]`, so `/map` works with no params.~~ Done Dec 4.
- ~~C3b-1. `impl Bbox` methods: `pan(&self, dx, dy) -> Bbox` (fractions of width/height), `zoom(&self, factor) -> Bbox` (scale around center), `to_query(&self) -> String` (the `xmin=..&amp;..` string for links and `<img>` srcs).~~ Done Dec 4.
- ~~C3b-2. Pan/zoom links in the page.~~ Done Dec 4: `map_page` takes `Query(bbox)`, builds `here`/`north`/`south`/`east`/`west`/`zoom_in`/`zoom_out` with `pan`/`zoom`/`to_query`; nav links + Reset. Level-1 navigation complete.
- **Click-to-recenter (chosen Dec 4)**, via a GET form on `/map`: hidden `xmin..ymax` inputs + `<input type="image" name="click">` (browser submits `click.x`/`click.y` in pixels); overlay gets `pointer-events: none` so clicks reach the input.
  - ~~D1~~ (done Dec 5). `MAP_W`/`MAP_H` consts (800/600 as `f64`); `#[derive(Deserialize)] struct Click` with `Option<f64>` fields renamed via `#[serde(rename = "click.x")]`; `Bbox::recenter(&self, px, py) -> Bbox` (linear pixel to lon/lat, y flipped, same size).
  - ~~D2~~ (done Dec 5). `map_page` takes a second extractor `Query<Click>`; if both coords present, recenter. Template with the form.
  - Known limits: linear mapping ignores Mercator y and ArcGIS's aspect-ratio widening (fine for recentering, not for exact lat/long); CSS-scaled image on phones reports scaled pixels. Don't use `#[serde(flatten)]` to merge `Bbox` + `Click`: with query strings, flatten breaks `f64` parsing.
- ~~Step 6 shared `reqwest::Client`~~ (done Dec 5; see step 6 below).
- **Objective 1 = point lookup (chosen Dec 5)**, pulling step 9 forward: click the map, show who manages the spot.
  - E1. `/lookup?lat=&lon=` (plain text): serde structs mirroring ArcGIS JSON (`QueryResponse { features: Vec<Feature> }`, `Feature { attributes: Ownership }`, `Ownership` with `#[serde(rename_all = "SCREAMING_SNAKE_CASE")]`, `Option<String>` for nullable fields); `fetch_ownership(client, lat, lon)`; `geometry` is `lon,lat` (x first). `#[derive(Debug)]` + `{:?}` to dump the result.
  - E2. Friendly names with `match` on the code strings; unknown codes fall through.
  - E3. Show the lookup under the map on click (HTML), with the camping rules when BLM, the looked-up lat/lon, a "zoom in for accuracy" note, and the access caveat.
- Later: phone-click scaling fix. Optional polish: `{:.5}` precision in `to_query` and the fetch fns' `bounds` to drop float noise.

Remaining steps (some now come after the map):
5. **Error handling in handlers.** 5b (deferred): Replace `.unwrap()` with a `Result` return type that Axum turns into an error response (e.g. `Result<String, (StatusCode, String)>`, or a custom error type that implements `IntoResponse`). Use `?`.
6. ~~**Shared state.**~~ Done Dec 5. Create one `reqwest::Client` at startup and share it via `Router::with_state` and the `State` extractor. (This is the `S` in `Router<S>`.)
7. **Fetch real features.** Query attributes (`outFields`, `returnGeometry=false`, `resultRecordCount`). Write serde structs that mirror ArcGIS's JSON (`features: Vec<Feature>`, each with an `attributes` struct).
8. **HTML templating.** Render results as HTML on the server. Choose between `askama` (template files, checked at compile time) and `maud` (HTML written in Rust macros). This completes Objective 1.
9. **Point lookup** ("who manages this spot?"). Use the `Query` extractor for `lat`/`lon`, then run a spatial query against the full Ownership layer (see below). Show the agency and the rules that apply.
10. **Static map (Objective 2).** Likely route: the MapServer `/export` endpoint to get a PNG of BLM land for a bounding box, layered over a base map (OpenStreetMap; follow its tile usage policy). An alternative is fetching GeoJSON and rendering on the server. Research first.
11. Phone-friendly layout, then deployment.

Stretch goals (from the proposal): pinpoint and show lat/long; road layers; save/export points of interest (e.g. to Google Maps); switch between cartographic and satellite base maps.

## BLM data reference

### Layers
| Use | URL | Records | Fields |
|---|---|---|---|
| Drawing BLM land | `https://gis.blm.gov/orarcgis/rest/services/Land_Status/BLM_OR_Management_Ownership_Dissolve/MapServer/0` | 38,789 total; 7,842 BLM | `PROPERTY_STATUS` only |
| "Who manages this?" lookups | `https://gis.blm.gov/orarcgis/rest/services/Land_Status/BLM_OR_Ownership/MapServer` | 269,450 | `JURIS_NAME`, `SMA_ID`, `PROPERTY_STATUS`, `OWNER_TYPE`, … |

- Dissolve = polygons merged on `PROPERTY_STATUS`, so all other fields are dropped.
- Both layers include non-BLM land. **Always filter.**
- Layer ID `0` confirmed for both Dissolve and Ownership (Dec 5). Ownership `maxRecordCount` is 2000.
- Ownership fields worth showing: `PROPERTY_STATUS` (manager code), `FEDERAL_STATUS` (how it became federal: `OC` = O&C railroad lands, `CB` = Coos Bay Wagon Road, `PD` = original public domain, `LWCF`, `AQ`, `LU`, `HST`, `IAF`, `IAT`, `UND`), `JURIS_NAME` (place name, **often null**). Full names for both codes are in `.../BLM_OR_Ownership/MapServer/0?f=json` under each field's `domain.codedValues`.
- `PV` (private) shows up in data but is **not** in the `PROPERTY_STATUS` domain list, so handle unknown codes.

### `PROPERTY_STATUS` is a coded-value domain
- The server stores codes; the Hub shows friendly names. **BLM = `'BLM'`** (the only BLM code).
- Other codes seen: `ST`, `STW`, `STL`, `DOD`, `UND`, `GSA`, `COE`, `WATER`, `PV`, `PVI`, `PVU`, `FAA`, … The code-to-name list is in the layer metadata (`.../MapServer/0?f=json`, under `codedValues`).

### Query patterns (append to the layer URL)
| Purpose | Query |
|---|---|
| Layer metadata (fields, domains, `maxRecordCount`) | `?f=json` |
| Sample rows, no geometry | `/query?where=1=1&outFields=*&returnGeometry=false&resultRecordCount=5&f=json` |
| Distinct values | `/query?where=1=1&outFields=PROPERTY_STATUS&returnDistinctValues=true&returnGeometry=false&f=json` |
| Count BLM polygons (working) | `/query?where=PROPERTY_STATUS='BLM'&returnCountOnly=true&f=json` → `{"count":7842}` |
| BLM polygons as GeoJSON | `/query?where=PROPERTY_STATUS='BLM'&outFields=PROPERTY_STATUS&f=geojson` |
| Point lookup (TESTED Dec 5 on Ownership layer 0; returns one feature) | `/query?geometry=<lon>,<lat>&geometryType=esriGeometryPoint&inSR=4326&spatialRel=esriSpatialRelIntersects&outFields=*&returnGeometry=false&f=json` |
| Map image (TESTED Dec 4, returns PNG) | `/MapServer/export?bbox=<xmin,ymin,xmax,ymax>&bboxSR=4326&imageSR=3857&size=<w>,<h>&format=png&transparent=true&layers=show:0&layerDefs={"0":"PROPERTY_STATUS='BLM'"}&f=image` (on the MapServer URL, not `/0`) |

- **Base map (TESTED):** `https://services.arcgisonline.com/arcgis/rest/services/World_Topo_Map/MapServer/export` with the same `bbox`, `bboxSR`, `imageSR=3857`, `size`, and `format=png&f=image`. The two images line up if those four match. Esri requires an attribution line ("Esri and its data providers"). Test bbox near Bend: `-121.5,43.5,-120.5,44.2`.

- Results are capped at `maxRecordCount`; page through with `resultOffset` + `resultRecordCount`.
- Esri's documentation for every parameter: developers.arcgis.com, "Query (Map Service/Layer)".
- In Rust, pass parameters as `&[(key, value), ...]` to `.query()` and let reqwest URL-encode them. Never concatenate URLs by hand.

### Gotchas
- `Shape__Area` is in square degrees, so small parcels show `0`. Don't use it.
- Western Oregon O&C checkerboard: BLM land is often surrounded by private land. Being BLM-managed doesn't mean you can reach it, so show an access caveat.

## Camping rules to display (BLM, Oregon/Washington)

- Most BLM land is open to dispersed camping unless posted "Closed to Camping" or under special restrictions.
- Stay at most 14 days at one site in any 28-day period, then move at least 25 air miles (2005 OR/WA supplementary rules, 70 FR 48584).
- Developed recreation sites: designated sites only.
- Area exceptions: Steens Mountain (designated routes and sites), Castle Rocks (no camping), Bastendorff Beach (shorter limit), Lower Deschutes, Wallowa/Grande Ronde corridors. Wilderness Study Areas allow camping.
- Fire restrictions change through the season. **Link to https://www.blm.gov/orwafire; don't hardcode them.**
- Sources: https://www.blm.gov/camping ; https://www.govinfo.gov/content/pkg/FR-2005-08-18/pdf/05-16162.pdf

Other land managers (USFS, ODF, DSL, etc.) are out of scope for now. BLM only.

## Useful references
- axum docs (pick 0.8.x): https://docs.rs/axum — examples in the tokio-rs/axum GitHub repo, under `examples/`
- Tokio tutorial: https://tokio.rs/tokio/tutorial
- reqwest `RequestBuilder`: https://docs.rs/reqwest (check each method's "Available on crate feature …" note)
- BLM Oregon data standards (field definitions): https://www.blm.gov/about/data/oregon-data-management
- BLM OR/WA Data Viewer (check results by eye): https://webmaps.blm.gov/Geocortex/Html5Viewer/Index.html?viewer=orwa_data_viewer
