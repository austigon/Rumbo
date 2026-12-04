# AGENTS.md

CS 523 (Rust Programming) course project: **Rumbo**, a web map of Oregon BLM land open to dispersed camping.

## Layout
- Repo root holds docs only: `README.md` (public project overview), `LICENSE` (MIT), `project_notes.md` (data-source links), `proposal.pdf`/`Proposal.odt`.
- The Rust code is one binary crate, `rumbo`, in `rumbo/`. Run cargo from there (`cd rumbo && cargo run`); there is no workspace `Cargo.toml` at the root.
- `.gitignore` excludes `target/` in any folder and Vim swap files. Never commit build output.

## Current state
- Early prototype in `rumbo/src/main.rs`: an Axum server on `127.0.0.1:3000` whose `/` route returns a placeholder string. At startup it queries the BLM mapserver for a count of BLM-owned features and prints it.
- BLM endpoint: `https://gis.blm.gov/orarcgis/rest/services/Land_Status/BLM_OR_Management_Ownership_Dissolve/MapServer/0/query`, filtered with `PROPERTY_STATUS='BLM'`.
- Dependencies: axum 0.8, tokio (full), reqwest 0.13 (`json`, `query`), serde (derive). No tests and no CI yet. Errors are handled with `unwrap()` for now.
- Edition is `2024`, so it needs Rust 1.85 or newer. Local toolchain is Fedora's `cargo` 1.99 from dnf, not rustup, so `rustup` commands (toolchain pinning, `rustup component add`) may not work.
- Git: branch `main` tracks `origin/main` at `git@github.com:austigon/Rumbo.git` (SSH).

## Spec
- `proposal.pdf` is the only design doc (`Proposal.odt` is its editable source; both are binary, so don't edit them). Read it with `pdftotext -layout proposal.pdf -`.
- Planned architecture: an **Axum** server that queries the BLM's public mapserver (endpoint above) for BLM-owned land and overlays it on an OpenStreetMap base map.
- Core goal: a simple, responsive site that shows campable BLM land. Stretch goals: a cartographic/satellite base map toggle, picking lat/long for points of interest, road segments, and saving/exporting POIs (e.g. to Google Maps).
- No paywall and no login required. That's the point of the project, so don't add auth.
