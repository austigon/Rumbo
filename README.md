# Rumbo: Camp for Free in Oregon

**Austin Gonzalez**, CS 523 Rust Programming, Fall 2026

What if I told you there were still pockets of wilderness you can camp at without giving a single dollar to the man? Rumbo (Español for heading/direction) is a simple web map that shows the BLM land in Oregon you can dispersed camp on, built in Rust.

## Why

Dispersed camping on public land is free and legal for ~14 days at a time, but actually figuring out where you can go is up to. The BLM's own map is the best free option right now but it can't pinpoint lat/long, its colors are hard to tell apart, and you can't switch base maps. Hiking and hunting maps like onX and Gaia GPS have nicer interfaces, but they sit behind paywalls and logins. The underlying data is free straight from the BLM, so I wanted to make a better free alternative.

## What it does

Rumbo is a small web server. Opening `/map` shows you get a topographic map of Oregon with BLM managed land shaded on top. Pan and zoom with availible buttons. Or click anywhere on the map to recenter there. Each click also looks up relevant info on who manages that exact point [agency, how the land became federal, and its place name if BLM provides it]. If it's BLM land, the page shows a blurb with the dispersed camping rules and an access caveat.

## How it works

As it sits now Rumbo doesn't store any map data, it's functions as a thin layer over two public ArcGIS REST services.

- **BLM Oregon Land Status** (`gis.blm.gov`): BLM land overlay image, and point lookups ("who manages this point?")
- **Esri World Topo Map** (`services.arcgisonline.com`): base map image

When the browser loads `/map`, the page includes two stacked images pointing back at Rumbo (`/base.png` and `/map.png`). Rumbo fetches each image from the upstream server for the current bounding box and displays it. Both use the same box and projection so they line up the samel.

The map box is an `<input type="image">` inside a GET form. When clicked, the browser sends pixel coordinates of the click (`click.x`, `click.y`) along with the current bounding box. Rumbo converts the click to lon/lat, recenters the box on it, and queries BLM's ownership layer at that point. The response is turned into a readable summary and rendered into the page.

The code is one binary crate in `rumbo/`:

| File | What's in it |
|---|---|
| `main.rs` | Starts the server and sets up the routes. One shared `reqwest::Client` is passed to handlers through Axum state |
| `bbox.rs` | `Bbox`, the lon/lat box being viewed, and the math for pan, zoom and click-to-recenter |
| `blm.rs` | All requests to BLM and Esri, the serde structs that mirror ArcGIS's JSON, and the code-to-name lookups |
| `handlers.rs` | One Axum handler per route and the HTML for the map page and lookup panel |

Routes:

| Route | Returns |
|---|---|
| `/` | redirects to `/map` |
| `/map` | main page. Takes optional `?xmin=&ymin=&xmax=&ymax=` (defaults to all of Oregon) and `click.x`/`click.y`. |
| `/map.png` | transparent PNG of BLM land for a bounding box |
| `/base.png` | topo base map PNG for a bounding box |
| `/count` | text count of BLM polygons in Oregon, used as a pulse check |

Uses [Axum](https://docs.rs/axum) 0.8, [Tokio](https://tokio.rs), [reqwest](https://docs.rs/reqwest) 0.13 and [serde](https://serde.rs)

## Building and running

You need Rust 1.85 or newer (the crate uses edition 2024) and a consistent internet connection since every map image and lookup is pulled from BLM's and Esri's servers.

```bash
git clone https://github.com/austigon/Rumbo.git
cd Rumbo/rumbo
cargo run
```

Then open <http://127.0.0.1:3000/map> in a browser.

The server listens on `127.0.0.1:3000` only (set by `ADDR` in `main.rs`).

To run the tests:

```bash
cd rumbo
cargo test
```

To browse the code docs:

```bash
cargo doc --no-deps --open
```

## Example

Open `/map`, zoom in on southeast Oregon, and click on the Owyhee country. That's the same as loading:

```
http://127.0.0.1:3000/map?xmin=-118&ymin=42.5&xmax=-117&ymax=43.5&click.x=400&click.y=300
```

The map recenters on the click, and the panel below it reads:

> **Bureau of Land Management**
> `43.00000, -117.50000`
> **Place:** Unnamed
> **Land origin:** Original public domain
>
> **Dispersed camping on BLM land**
> - Generally allowed unless posted "Closed to Camping."
> - Stay up to 14 days in any 28-day period, then move at least 25 miles.
> - At developed recreation sites, camp only in designated sites.
> - Check current fire restrictions before you go.
>
> *BLM land isn't always reachable by public road...*

Clicking near Bend (−121.0, 43.8) instead shows **U.S. Forest Service**, *Deschutes NF*, and no camping rules, because Rumbo only covers BLM. Clicking out in the Pacific shows "No land record found."

![Example Image](docs/images/ex1.png)

## Testing

**Unit tests** (`cargo test`, 16 tests)

- `bbox.rs`: pan, zoom, recenter (including the pixel-to-latitude y-flip with a top-left click), center, and both string formats. These use small hand-made boxes like 0–10 so the expected answers are easy to check by hand. Floats are compared within a tolerance with a `close_enough` helper, and the helper has its own test.
- `blm.rs`: agency and land-origin code names, including unknown codes passing through unchanged, and turning a hand-built ArcGIS response into a `LandInfo`, both empty and BLM.
- `handlers.rs`: the lookup panel shows camping rules for BLM land, hides them for other land, and shows "no record" when nothing is found.

**Manual testing** Server was checked on every route with `curl` and a browser. Images load, `/` redirects ok, bad query values get a 400, and map clicks on known BLM land (Owyhee), Forest Service land (Deschutes NF) and the ocean show correct panels.

`cargo build`, `cargo clippy --all-targets` and `cargo fmt --check` all pass A OK

## What worked well
After adding the navigation buttons it still felt like the program could benifit from an addition form of navigation. Trying to keep this project simple and javascript free led to the use of the 'input type="image"' feature in HTML, which allows you to use the entire image as a button that reports where it was clicked. From there, it's able to modify the bounding box parameters in the URL to recenter the image on the clicked point. This approach came with the additional benifit of allowing any map view to be saved as a specific URL.

This project also lent itself well to being built incrementally. This allowed me to learn how to query the BLM API, display the map layers, add navigation controls, and complete the rest of the functionality and testing at an enjoyable pace. Part of staying engaged with a project like this stacking up small wins and enjoying getting each component as it came together.

I also created an agent skill called /rust-tutor that I found very valuable throughout my developmet. I used it throughout the develpment process to give further details and instruction when I was stuck, and it also had standing instructions to refrain from generating any code itself. I'll use this skill in the future on projects like this where I want to take my time and implement a piece of software step by step.

### Limitations
- **Phone Access** Obviously many people use their phone to access webpages, and Rumbo does not work well on mobile yet. Clicks land in the wrong place at times. Need to fix that.
- **Navigation** The server side rendering component means that every map adjustment is a new request, and the map can only be moved incrementally and has to load between requests.
- **BLM only** Rules are shown only for BLM land. Forest Service, state forest and other land managers have different rules, Rumbo doesn't cover these (yet).
- **No caching** Every load fetches fresh images from BLM and Esri, Rumbo is only as fast and as available as they are.
- **Text from BLM isn't HTML-escaped** Agency and place names from BLM's data go into the page as-is. The source is a government server, so you think the risk would be low but then again who knows these days...a more robust solution would be nice to implement in the future.

## How satisfied I am, and what's next
I love how it turned out! As the project started to come to fruition, it became clear that making a superior map (even to the mediocre options out there) wasn't something I was going tobe able to figure out in a month or two. I'm really happy with the fact that I was able to create something functional that will serve me as a foundation to build on in the future. Taking my time and keeping my expectations realistic meant that I got to explore some new sides of the Rust Programming Language (tm) that I wouldn't have seen before.

Ideas for the future, many from the original proposal:

- Add option for sattelite base map
- Explore options for smoother map navigation
- Road layers to help plan access
- Save points and export them (e.g. to Google Maps)
- Cover Forest Service and Oregon state forest land
- Deploy on open internet

## My contribution, sources, and AI assistance

**My contribution.** I came up with the project and wrote the proposal. I worked out the BLM and Esri queries by hand in the browser and wrote most of the Rust: the Axum server and routes, the shared client, the image proxy handlers, the `Bbox` math (pan, zoom, click-to-recenter), the serde structs, the BLM fetch functions, the code-to-name lookups, `LandInfo`, the lookup panel logic, and most of the unit tests.

**AI assistance.** I used Claude (Anthropic) through Claude Code throughout the project, mostly as a tutor. The working agreement is in [`docs/CLAUDE.md`](docs/CLAUDE.md): Claude explained concepts and reviewed my code with hints instead of fixes, and I wrote the code myself. The exceptions, where Claude wrote code directly:

- **All HTML and CSS** (page markup, styles, the lookup panel and camping-rules text), so my focus was on the Rust
- **Splitting `main.rs` into modules** (`bbox`, `blm`, `handlers`), moving my existing code without changing it
- **Finishing the click-to-lookup wiring in `map_page`**, starting from my partial version
- **A cleanup and documentation pass:** the `width`/`height`/`to_arcgis` helpers, `#[must_use]`, `image_size`, the `bad_gateway` helper, the `/` redirect, consistent argument order, the rustdoc comments, and 6 extra tests (`to_query`, `to_arcgis`, `image_size`, and three `land_panel` tests)
- **README**, The structure of this README, as well as some of the technical elements mentioned here.

Claude also helped me read compiler errors, look up crate APIs, and find the BLM layers.

**Sources.**

- BLM Oregon land status data: [BLM_OR_Ownership](https://gis.blm.gov/orarcgis/rest/services/Land_Status/BLM_OR_Ownership/MapServer) and [BLM_OR_Management_Ownership_Dissolve](https://gis.blm.gov/orarcgis/rest/services/Land_Status/BLM_OR_Management_Ownership_Dissolve/MapServer) MapServers; [BLM Oregon data management](https://www.blm.gov/about/data/oregon-data-management)
- Base map: [Esri World Topo Map](https://services.arcgisonline.com/arcgis/rest/services/World_Topo_Map/MapServer), Esri and its data providers
- Esri's [ArcGIS REST API docs](https://developers.arcgis.com/rest/) for the `query` and `export` parameters
- Camping rules: [BLM camping](https://www.blm.gov/camping) and the 2005 Oregon/Washington supplementary rules, [70 FR 48584](https://www.govinfo.gov/content/pkg/FR-2005-08-18/pdf/05-16162.pdf)
- Crate docs and examples for [axum](https://docs.rs/axum), [reqwest](https://docs.rs/reqwest), [serde](https://serde.rs) and the [Tokio tutorial](https://tokio.rs/tokio/tutorial)

Rumbo shows you where BLM land is, not whether a spot is open. Check posted closures and [fire restrictions](https://www.blm.gov/orwafire) before you head out.

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or [MIT license](LICENSE-MIT) at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in the work by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions.
