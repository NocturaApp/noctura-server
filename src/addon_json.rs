//! Răspunsurile add-on-ului, în forma din protocolul Stremio (aceleași câmpuri pe
//! care le citește `crates/addons` din aplicație): manifestul, titlurile din
//! catalog, pagina unui titlu și variantele de redare.

use serde::Serialize;

#[derive(Serialize)]
pub struct Manifest {
    pub id: &'static str,
    pub version: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub resources: Vec<Resource>,
    pub types: [&'static str; 2],
    pub catalogs: Vec<CatalogInfo>,
    #[serde(rename = "idPrefixes")]
    pub id_prefixes: [&'static str; 2],
}

#[derive(Serialize)]
pub struct Resource {
    pub name: &'static str,
    pub types: [&'static str; 2],
    #[serde(rename = "idPrefixes", skip_serializing_if = "Vec::is_empty")]
    pub id_prefixes: Vec<&'static str>,
}

#[derive(Serialize)]
pub struct CatalogInfo {
    #[serde(rename = "type")]
    pub kind: &'static str,
    pub id: &'static str,
    pub name: &'static str,
}

#[derive(Serialize)]
pub struct Metas {
    pub metas: Vec<Meta>,
}

#[derive(Serialize)]
pub struct OneMeta {
    pub meta: Meta,
}

#[derive(Serialize)]
pub struct Meta {
    pub id: String,
    #[serde(rename = "type")]
    pub kind: &'static str,
    pub name: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub poster: String,
    #[serde(rename = "releaseInfo", skip_serializing_if = "Option::is_none")]
    pub release_info: Option<String>,
    /// Episoadele, doar la seriale și doar la pagina titlului.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub videos: Vec<Video>,
}

#[derive(Serialize)]
pub struct Video {
    pub id: String,
    pub title: String,
    pub season: u32,
    pub episode: u32,
}

#[derive(Serialize)]
pub struct Streams {
    pub streams: Vec<Stream>,
}

#[derive(Serialize)]
pub struct Stream {
    pub name: &'static str,
    /// Numele fișierului și mărimea, ca omul să aleagă între 1080p și 4K.
    pub title: String,
    pub url: String,
    /// Fișierele `.srt` și `.vtt` de lângă film (`addon_subtitles.rs`).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub subtitles: Vec<crate::addon_subtitles::Subtitle>,
    #[serde(rename = "behaviorHints")]
    pub hints: Hints,
}

#[derive(Serialize)]
pub struct Hints {
    /// Stremio Web redă direct doar MP4; restul trec prin serverul lui de streaming.
    #[serde(rename = "notWebReady")]
    pub not_web_ready: bool,
    /// Episoadele din același folder pornesc unul după altul.
    #[serde(rename = "bingeGroup")]
    pub binge_group: String,
    pub filename: String,
    #[serde(rename = "videoSize")]
    pub video_size: u64,
}
