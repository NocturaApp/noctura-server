//! Adresele seed-ului:
//! - `GET /api/media/{id}/torrent`: fișierul `.torrent`, pentru orice cont logat
//!   care vede filmul (în pagina web, lângă linkul magnet);
//! - `GET /addon/seed/{id}/{nume}`: sursa web din torrent (BEP 19), pe portul
//!   add-on-ului, deci și din afara casei prin reverse proxy. E fără cont pentru
//!   că un client BitTorrent nu are cont; răspunde doar pentru filmele seed-uite,
//!   care sunt oricum publice în rețeaua BitTorrent.

use axum::extract::{Path, Request, State as Shared};
use axum::http::header::{CONTENT_DISPOSITION, CONTENT_TYPE};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};

use crate::media_serve::serve;
use crate::state::State;

pub async fn torrent_file(
    Shared(state): Shared<State>,
    Path(id): Path<String>,
    headers: HeaderMap,
) -> Response {
    let Some(account) = state.user(&headers) else {
        return StatusCode::UNAUTHORIZED.into_response();
    };
    if state.catalog_for(Some(&account)).file(&id).is_none() {
        return StatusCode::NOT_FOUND.into_response();
    }
    let Some(seeded) = state.seeds.get(&id) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    // Ghilimelele ar strica antetul; restul numelui rămâne cum e.
    let name = seeded.name.replace('"', "'");
    let disposition = format!("attachment; filename=\"{name}.torrent\"");
    let headers = [
        (CONTENT_TYPE, "application/x-bittorrent".to_string()),
        (CONTENT_DISPOSITION, disposition),
    ];
    (headers, seeded.torrent).into_response()
}

pub async fn web_seed(
    Shared(state): Shared<State>,
    Path((id, name)): Path<(String, String)>,
    request: Request,
) -> Response {
    let Some(seeded) = state.seeds.get(&id) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    if seeded.name != name {
        return StatusCode::NOT_FOUND.into_response();
    }
    let catalog = state.catalog_for(None);
    let Some(found) = catalog.file(&id) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    serve(&state, found, request).await
}
