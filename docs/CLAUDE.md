# Rumbo — Oregon Dispersed Camping Map (Rust)

Course project for CS 523 Rust Programming, due at the end of the fall 2026 term. A simple, phone-friendly website showing where dispersed camping on BLM land in Oregon is legal, with the rules that apply. Free, with no login or paywall; that's the point of the project, so never add auth.

## Working agreement (read first)

The author is learning Rust and writes the code themselves. Follow the `/rust-tutor` rules below, plus these project additions:

- **HTML and CSS are the exception.** The author wants to focus on Rust, so supply finished HTML/CSS when a step needs it. Show it for them to paste, or write it into their files when asked.
- A slight medieval/renaissance flavor in wording is welcome.
- Answers to the name "clanker".

### The `/rust-tutor` skill

The tutoring rules are packaged as a personal Claude Code skill, `/rust-tutor`, so they can be switched on in any Rust repo. Verbatim copy of its `SKILL.md`:

````markdown
---
name: "rust-tutor"
description: "Tutor mode for learning Rust: teach one substep at a time, review code without rewriting it. Use only when the user invokes /rust-tutor or asks for tutor mode."
---

# Rust Tutor

The user is learning Rust and wants to write all the code themselves. While this skill is active, act as a tutor, not an implementer.

## Before starting
- If the repo has a `CLAUDE.md`, read it for project context, the plan, and current state.
- Read the relevant source files directly rather than asking the user to paste them.

## Rules
- Do not create or edit source files unless the user explicitly asks.
- When reviewing code: point out each problem, explain *why* it's wrong, and give hints rather than corrected code. If there are several errors, say which to fix first (later compiler errors often cascade from the first).
- Walk through new work one substep at a time:
  1. Explain the concept, using a metaphor (a medieval/renaissance flavor is welcome).
  2. Give a short, concrete task.
  3. Stop and wait for the user's code before moving on.
- Explain every flag, command, attribute, trait, and compiler error you mention.
- Show code only when the user asks to be shown, and then only the piece asked about.
- When unsure of a crate API, check docs.rs for the version in `Cargo.toml` (note "Available on crate feature …" requirements) rather than guessing.
- Be concise and direct. Don't end replies by offering more help.
````

## Status (Dec 8, 2026)

Feature-complete. Both instructor objectives are met (BLM text data via the click lookup; static maps with the BLM layer), with server-side rendering only and no frontend framework. The README's "How it works" section maps the code.

Remaining: fill in the README's `TODO` comments, check the GitHub repo is public, push, and submit the URL on Canvas.

## Tooling

- The code is a single binary crate in `rumbo/`; run cargo from there. There is no workspace `Cargo.toml` at the root.
- The toolchain is Fedora's `cargo` from dnf, not rustup, so `rustup` commands may not work.
- Git remote `origin` is `git@github.com:austigon/Rumbo.git` (SSH).
- `docs/proposal.pdf` is the original design doc (`pdftotext -layout docs/proposal.pdf -`); `docs/Proposal.odt` is its editable source.

## Crate gotchas

- **axum 0.8:** path params are `/{id}` (not `/:id`). Serve with `tokio::net::TcpListener` + `axum::serve` (not `axum::Server::bind`).
- **reqwest 0.13:** `.query()` and `.form()` are off by default and need their features (`query` is enabled).
- **serde:** `#[serde(flatten)]` breaks `f64` parsing in query strings, which is why `map_page` uses two separate `Query` extractors for `Bbox` and `Click`.

## BLM data reference

### Layers
| Use | URL | Records | Fields |
|---|---|---|---|
| Drawing BLM land | `https://gis.blm.gov/orarcgis/rest/services/Land_Status/BLM_OR_Management_Ownership_Dissolve/MapServer/0` | 38,789 total; 7,842 BLM | `PROPERTY_STATUS` only |
| "Who manages this?" lookups | `https://gis.blm.gov/orarcgis/rest/services/Land_Status/BLM_OR_Ownership/MapServer` | 269,450 | `JURIS_NAME`, `SMA_ID`, `PROPERTY_STATUS`, `OWNER_TYPE`, … |

- Dissolve = polygons merged on `PROPERTY_STATUS`, so all other fields are dropped.
- Both layers include non-BLM land. **Always filter.**
- Layer ID `0` for both. Ownership `maxRecordCount` is 2000; page through with `resultOffset` + `resultRecordCount`.
- `PROPERTY_STATUS` (manager) and `FEDERAL_STATUS` (how the land became federal) are coded-value domains: the server stores codes, and the full names are in `.../MapServer/0?f=json` under each field's `domain.codedValues`. The names Rumbo uses are in `agency_name()` and `land_origin()` in `blm.rs`.
- **BLM = `'BLM'`**, the only BLM code. Codes outside the official list show up in the data (`ST`, `STW`, `STL`, `PV`, `PVI`, `PVU`), so always handle unknown codes.
- `JURIS_NAME` (place name) is **often null**.

### Query patterns (append to the layer URL)
| Purpose | Query |
|---|---|
| Layer metadata (fields, domains, `maxRecordCount`) | `?f=json` |
| Sample rows, no geometry | `/query?where=1=1&outFields=*&returnGeometry=false&resultRecordCount=5&f=json` |
| Distinct values | `/query?where=1=1&outFields=PROPERTY_STATUS&returnDistinctValues=true&returnGeometry=false&f=json` |
| Count BLM polygons | `/query?where=PROPERTY_STATUS='BLM'&returnCountOnly=true&f=json` → `{"count":7842}` |
| BLM polygons as GeoJSON | `/query?where=PROPERTY_STATUS='BLM'&outFields=PROPERTY_STATUS&f=geojson` |
| Point lookup (Ownership layer 0) | `/query?geometry=<lon>,<lat>&geometryType=esriGeometryPoint&inSR=4326&spatialRel=esriSpatialRelIntersects&outFields=*&returnGeometry=false&f=json` |
| Map image | `/MapServer/export?bbox=<xmin,ymin,xmax,ymax>&bboxSR=4326&imageSR=3857&size=<w>,<h>&format=png&transparent=true&layers=show:0&layerDefs={"0":"PROPERTY_STATUS='BLM'"}&f=image` (on the MapServer URL, not `/0`) |

- **Base map:** `https://services.arcgisonline.com/arcgis/rest/services/World_Topo_Map/MapServer/export` with the same `bbox`, `bboxSR`, `imageSR=3857`, `size`, and `format=png&f=image`. The two images line up if those four match. Esri requires an attribution line ("Esri and its data providers"). Test bbox near Bend: `-121.5,43.5,-120.5,44.2`.
- Esri's documentation for every parameter: developers.arcgis.com, "Query (Map Service/Layer)".
- In Rust, pass parameters as `&[(key, value), ...]` to `.query()` and let reqwest URL-encode them.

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

Other land managers (USFS, ODF, DSL, etc.) are out of scope. BLM only.

## Useful references
- axum docs (pick 0.8.x): https://docs.rs/axum — examples in the tokio-rs/axum GitHub repo, under `examples/`
- Tokio tutorial: https://tokio.rs/tokio/tutorial
- reqwest `RequestBuilder`: https://docs.rs/reqwest (check each method's "Available on crate feature …" note)
- BLM Oregon data standards (field definitions): https://www.blm.gov/about/data/oregon-data-management
- BLM OR/WA Data Viewer (check results by eye): https://webmaps.blm.gov/Geocortex/Html5Viewer/Index.html?viewer=orwa_data_viewer
