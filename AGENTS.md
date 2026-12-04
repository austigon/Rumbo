# AGENTS.md

CS 523 (Rust Programming) course project: **Rumbo**, a web map of Oregon BLM land open to dispersed camping.

## Current state
- Fresh `cargo new` scaffold: one binary crate (`course_project`), `src/main.rs` is still hello-world, no dependencies, no tests, no CI, no commits yet.
- Edition is `2024`, so it needs Rust 1.85 or newer. Local toolchain is Fedora's `cargo` 1.99 from dnf, not rustup, so `rustup` commands (toolchain pinning, `rustup component add`) may not work.

## Spec
- `proposal.pdf` is the only design doc (`Proposal.odt` is its editable source; both are binary, so don't edit them). Read it with `pdftotext -layout proposal.pdf -`.
- Planned architecture: an **Axum** server that queries the BLM's public mapserver (endpoint not chosen yet) for BLM-owned land and overlays it on an OpenStreetMap base map.
- Core goal: a simple, responsive site that shows campable BLM land. Stretch goals: a cartographic/satellite base map toggle, picking lat/long for points of interest, road segments, and saving/exporting POIs (e.g. to Google Maps).
- No paywall and no login required. That's the point of the project, so don't add auth.
