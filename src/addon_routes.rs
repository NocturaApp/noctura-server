//! Adresele add-on-ului Stremio, toate sub `/addon/{cheie}/`: cheia contului
//! (vezi `addon_tokens.rs`) se verifică la fiecare cerere, inclusiv la fișierul
//! filmului. Stremio Web le cere din browser, de pe alt site, deci răspunsurile
//! au `Access-Control-Allow-Origin: *`; fără cheie oricum nu se vede nimic.

use axum::Json;
use axum::Router;
use axum::extract::{Path, Request, State as Shared};
use axum::http::header::ACCESS_CONTROL_ALLOW_ORIGIN;
use axum::http::{HeaderValue, StatusCode};
use axum::middleware::{Next, from_fn};
use axum::response::{IntoResponse, Response};
use axum::routing::get;

use crate::addon_json::{Meta, Metas};
use crate::addon_manifest::{MOVIES, SERIES, manifest};
use crate::addon_meta::{meta, preview};
use crate::addon_stream::{file, stream};
use crate::state::State;

pub fn addon_routes() -> Router<State> {
    Router::new()
        .route("/addon/{token}/manifest.json", get(manifest_json))
        .route("/addon/{token}/catalog/{kind}/{file}", get(catalog))
        .route("/addon/{token}/meta/{kind}/{file}", get(meta))
        .route("/addon/{token}/stream/{kind}/{file}", get(stream))
        .route("/addon/{token}/file/{id}", get(file))
        .layer(from_fn(any_origin))
}

async fn any_origin(request: Request, next: Next) -> Response {
    let mut response = next.run(request).await;
    let headers = response.headers_mut();
    headers.insert(ACCESS_CONTROL_ALLOW_ORIGIN, HeaderValue::from_static("*"));
    response
}

async fn manifest_json(Shared(state): Shared<State>, Path(token): Path<String>) -> Response {
    match state.addon_user(&token) {
        Some(_) => Json(manifest()).into_response(),
        None => StatusCode::UNAUTHORIZED.into_response(),
    }
}

async fn catalog(
    Shared(state): Shared<State>,
    Path((token, kind, file)): Path<(String, String, String)>,
) -> Response {
    if state.addon_user(&token).is_none() {
        return StatusCode::UNAUTHORIZED.into_response();
    }
    let wanted = match (kind.as_str(), json_name(&file)) {
        ("movie", Some(MOVIES)) => "movie",
        ("series", Some(SERIES)) => "series",
        _ => return StatusCode::NOT_FOUND.into_response(),
    };
    let catalog = state.media.shelf.get();
    let metas: Vec<Meta> = catalog.of_kind(wanted).into_iter().map(preview).collect();
    Json(Metas { metas }).into_response()
}

/// `tt0903747:1:4.json` dă `tt0903747:1:4`; Stremio pune id-ul în nume, cu `.json`.
pub fn json_name(file: &str) -> Option<&str> {
    file.strip_suffix(".json")
}
