//! Adresele add-on-ului Stremio, sub `/addon/` (modul public și aplicația
//! Noctura) și sub `/addon/{cheie}/` (linkul personal de Stremio). Cine are voie
//! se verifică la fiecare cerere, inclusiv la fișierul filmului (`addon_access.rs`).
//! Stremio Web le cere din browser, de pe alt site, deci răspunsurile au
//! `Access-Control-Allow-Origin: *`; fără acces oricum nu se vede nimic.

use axum::Json;
use axum::Router;
use axum::extract::{Path, Request, State as Shared};
use axum::http::header::ACCESS_CONTROL_ALLOW_ORIGIN;
use axum::http::{HeaderMap, HeaderValue, StatusCode};
use axum::middleware::{Next, from_fn};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use serde::Deserialize;

use crate::addon_access::{access, viewer};
use crate::addon_json::{Meta, Metas};
use crate::addon_login::{addon_login, addon_logout};
use crate::addon_manifest::{MOVIES, SERIES, manifest};
use crate::addon_meta::{meta, preview};
use crate::addon_stream::{file, stream};
use crate::addon_subtitles::subtitle;
use crate::seed_routes::web_seed;
use crate::state::State;

pub fn addon_routes() -> Router<State> {
    let mut router = Router::new()
        .route("/addon/login", post(addon_login))
        .route("/addon/logout", post(addon_logout))
        .route("/addon/seed/{id}/{name}", get(web_seed));
    for prefix in ["/addon", "/addon/{token}"] {
        router = router
            .route(&format!("{prefix}/manifest.json"), get(manifest_json))
            .route(&format!("{prefix}/catalog/{{kind}}/{{file}}"), get(catalog))
            .route(&format!("{prefix}/meta/{{kind}}/{{file}}"), get(meta))
            .route(&format!("{prefix}/stream/{{kind}}/{{file}}"), get(stream))
            .route(&format!("{prefix}/file/{{id}}"), get(file))
            .route(&format!("{prefix}/subtitle/{{id}}/{{file}}"), get(subtitle));
    }
    router.layer(from_fn(any_origin))
}

/// Ce e în adresă: cheia lipsește în modul public și la aplicația Noctura.
#[derive(Deserialize)]
pub struct Wanted {
    pub token: Option<String>,
    #[serde(default)]
    pub kind: String,
    #[serde(default)]
    pub file: String,
    #[serde(default)]
    pub id: String,
}

async fn any_origin(request: Request, next: Next) -> Response {
    let mut response = next.run(request).await;
    let headers = response.headers_mut();
    headers.insert(ACCESS_CONTROL_ALLOW_ORIGIN, HeaderValue::from_static("*"));
    response
}

async fn manifest_json(
    Shared(state): Shared<State>,
    Path(wanted): Path<Wanted>,
    headers: HeaderMap,
) -> Response {
    match access(&state, wanted.token.as_deref(), &headers) {
        Some(_) => Json(manifest()).into_response(),
        None => StatusCode::UNAUTHORIZED.into_response(),
    }
}

async fn catalog(
    Shared(state): Shared<State>,
    Path(wanted): Path<Wanted>,
    headers: HeaderMap,
) -> Response {
    if access(&state, wanted.token.as_deref(), &headers).is_none() {
        return StatusCode::UNAUTHORIZED.into_response();
    }
    let kind = match (wanted.kind.as_str(), json_name(&wanted.file)) {
        ("movie", Some(MOVIES)) => "movie",
        ("series", Some(SERIES)) => "series",
        _ => return StatusCode::NOT_FOUND.into_response(),
    };
    let catalog = state.catalog_for(viewer(&state, wanted.token.as_deref(), &headers).as_ref());
    let metas: Vec<Meta> = catalog.of_kind(kind).into_iter().map(preview).collect();
    Json(Metas { metas }).into_response()
}

/// `tt0903747:1:4.json` dă `tt0903747:1:4`; Stremio pune id-ul în nume, cu `.json`.
pub fn json_name(file: &str) -> Option<&str> {
    file.strip_suffix(".json")
}
