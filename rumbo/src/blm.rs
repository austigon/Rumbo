//! Talking to the outside world: BLM's ArcGIS MapServers for land status, and
//! Esri's World Topo map for the base layer. Also turns BLM's terse codes
//! into names a human can read.

use axum::body::Bytes;
use serde::Deserialize;

use crate::bbox::{Bbox, MAP_H, MAP_W};

/// Dissolved BLM land layer: polygons merged by manager. Good for counting and drawing.
const BLM_QUERY: &str = "https://gis.blm.gov/orarcgis/rest/services/Land_Status/BLM_OR_Management_Ownership_Dissolve/MapServer/0/query";
/// Same dissolved layer, but the endpoint that renders a PNG.
const BLM_MAP: &str = "https://gis.blm.gov/orarcgis/rest/services/Land_Status/BLM_OR_Management_Ownership_Dissolve/MapServer/export";
/// Esri's topo base map, rendered as a PNG.
const ESRI_BASE: &str =
    "https://services.arcgisonline.com/arcgis/rest/services/World_Topo_Map/MapServer/export";
/// Full ownership layer, which has the per-parcel detail used for point lookups.
const BLM_OWNERSHIP: &str =
    "https://gis.blm.gov/orarcgis/rest/services/Land_Status/BLM_OR_Ownership/MapServer/0/query";

/// Answer to a `returnCountOnly` query.
#[derive(Deserialize)]
pub struct BlmInfo {
    /// How many polygons matched.
    pub count: u32,
}

/// Raw ArcGIS JSON from a point lookup. Use [`QueryResponse::land_info`] to get
/// something useful out of it.
#[derive(Deserialize, Debug)]
pub struct QueryResponse {
    features: Vec<Feature>,
}

impl QueryResponse {
    /// Boils the response down to a readable summary of the first parcel hit,
    /// or `None` if the point didn't land on anything (e.g. out in the ocean).
    pub fn land_info(&self) -> Option<LandInfo> {
        let feature = self.features.first()?;

        let agency = feature
            .attributes
            .property_status
            .as_deref()
            .map(agency_name)
            .unwrap_or("Unknown")
            .to_string();

        let origin = feature
            .attributes
            .federal_status
            .as_deref()
            .map(land_origin)
            .map(|s| s.to_string());

        let place = feature.attributes.juris_name.clone();

        let is_blm = feature.attributes.property_status.as_deref() == Some("BLM");

        Some(LandInfo {
            agency,
            origin,
            place,
            is_blm,
        })
    }
}

#[derive(Deserialize, Debug)]
struct Feature {
    attributes: Ownership,
}

/// The fields we ask for from the ownership layer. Any of them can be null.
#[derive(Deserialize, Debug)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
struct Ownership {
    property_status: Option<String>,
    federal_status: Option<String>,
    juris_name: Option<String>,
}

/// Page-ready summary of who manages a spot.
pub struct LandInfo {
    /// Managing agency, spelled out (e.g. "Bureau of Land Management").
    pub agency: String,
    /// How the land became federal (e.g. "Original public domain"), if known.
    pub origin: Option<String>,
    /// Place name from BLM's data. Often missing.
    pub place: Option<String>,
    /// True if BLM manages it, which means the camping rules apply.
    pub is_blm: bool,
}

/// The `size` parameter for map exports, matching the page's image size.
fn image_size() -> String {
    format!("{MAP_W},{MAP_H}")
}

/// Counts BLM-managed polygons in Oregon. Handy as a "can we reach BLM?" check.
pub async fn fetch_blm_count(client: &reqwest::Client) -> Result<BlmInfo, reqwest::Error> {
    let params = [
        ("where", "PROPERTY_STATUS='BLM'"),
        ("returnCountOnly", "true"),
        ("f", "json"),
    ];

    client
        .get(BLM_QUERY)
        .query(&params)
        .send()
        .await?
        .json()
        .await
}

/// Fetches a transparent PNG of just the BLM land inside `bbox`, meant to sit
/// on top of the base map.
pub async fn fetch_blm_map(client: &reqwest::Client, bbox: &Bbox) -> Result<Bytes, reqwest::Error> {
    let bounds = bbox.to_arcgis();
    let size = image_size();
    let params = [
        ("bbox", bounds.as_str()),
        ("bboxSR", "4326"),
        ("imageSR", "3857"),
        ("size", size.as_str()),
        ("format", "png"),
        ("transparent", "true"),
        ("layers", "show:0"),
        ("layerDefs", r#"{"0":"PROPERTY_STATUS='BLM'"}"#),
        ("f", "image"),
    ];

    client
        .get(BLM_MAP)
        .query(&params)
        .send()
        .await?
        .bytes()
        .await
}

/// Fetches the Esri topo base map for `bbox` as a PNG. Same projection and size
/// as [`fetch_blm_map`], so the two line up when stacked.
pub async fn fetch_base_map(
    client: &reqwest::Client,
    bbox: &Bbox,
) -> Result<Bytes, reqwest::Error> {
    let bounds = bbox.to_arcgis();
    let size = image_size();
    let params = [
        ("bbox", bounds.as_str()),
        ("bboxSR", "4326"),
        ("imageSR", "3857"),
        ("size", size.as_str()),
        ("format", "png"),
        ("f", "image"),
    ];

    client
        .get(ESRI_BASE)
        .query(&params)
        .send()
        .await?
        .bytes()
        .await
}

/// Asks BLM who manages the land at a single point. Note it's lon first:
/// mix them up and you end up in Antarctica with an empty result.
pub async fn fetch_ownership(
    client: &reqwest::Client,
    lon: f64,
    lat: f64,
) -> Result<QueryResponse, reqwest::Error> {
    let coords = format!("{},{}", lon, lat);
    let params = [
        ("geometry", coords.as_str()),
        ("geometryType", "esriGeometryPoint"),
        ("inSR", "4326"),
        ("spatialRel", "esriSpatialRelIntersects"),
        ("outFields", "PROPERTY_STATUS,FEDERAL_STATUS,JURIS_NAME"),
        ("returnGeometry", "false"),
        ("f", "json"),
    ];

    client
        .get(BLM_OWNERSHIP)
        .query(&params)
        .send()
        .await?
        .json()
        .await
}

/// `PROPERTY_STATUS` code to agency name. Unknown codes pass through as-is.
fn agency_name(code: &str) -> &str {
    match code {
        "BLM" => "Bureau of Land Management",
        "USFS" => "U.S. Forest Service",
        "NPS" => "National Park Service",
        "FWS" => "U.S. Fish and Wildlife Service",
        "BR" => "Bureau of Reclamation",
        "BIA" => "Bureau of Indian Affairs",
        "COE" => "Corps of Engineers",
        "DOD" => "Department of Defense",
        "WATER" => "Water",
        "ST" => "State of Oregon",
        "PV" => "Private",
        _ => code,
    }
}

/// `FEDERAL_STATUS` code to a description of where the land came from.
/// Unknown codes pass through as-is.
fn land_origin(code: &str) -> &str {
    match code {
        "PD" => "Original public domain",
        "OC" => "Revested Oregon & California Railroad lands",
        "CB" => "Revested Coos Bay Wagon Road lands",
        "AQ" => "Other land acquisitions",
        "LWCF" => "Acquired with the Land and Water Conservation Fund",
        "LU" => "Land Utilization Projects",
        "HST" => "Historic state lands",
        "IAF" | "IAT" => "Indian fee / trust lands",
        "UND" => "Undetermined ownership",
        _ => code,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_agency_name() {
        assert_eq!(agency_name("BLM"), "Bureau of Land Management");
        assert_eq!(agency_name("XYZ"), "XYZ");
    }

    #[test]
    fn test_land_origin() {
        assert_eq!(land_origin("PD"), "Original public domain");
        assert_eq!(land_origin("IAT"), "Indian fee / trust lands");
        assert_eq!(land_origin("IAF"), "Indian fee / trust lands");
        assert_eq!(land_origin("XYZ"), "XYZ");
    }

    #[test]
    fn test_land_info_empty() {
        let empty_query = QueryResponse { features: vec![] };
        let info = empty_query.land_info();

        assert!(info.is_none());
    }

    #[test]
    fn test_blm() {
        let test_own = Ownership {
            property_status: Some("BLM".to_string()),
            federal_status: Some("PD".to_string()),
            juris_name: None,
        };
        let test_feature = Feature {
            attributes: test_own,
        };
        let test_query = QueryResponse {
            features: vec![test_feature],
        };

        let info = test_query.land_info().unwrap();

        assert!(info.is_blm);
        assert_eq!(info.agency, "Bureau of Land Management");
        assert_eq!(info.origin, Some("Original public domain".to_string()));
        assert_eq!(info.place, None);
    }

    #[test]
    fn test_image_size() {
        assert_eq!(image_size(), "800,600");
    }
}
