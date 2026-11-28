//! Subtitrările unui film al serverului, pentru playerul din pagină:
//! - `GET /api/media/{id}/subtitles`: lista, cu limba și adresa fiecăreia;
//! - `GET /api/media/{id}/subtitles/{n}`: una, ca WebVTT (`subtitles_vtt.rs`);
//! - `POST /api/media/{id}/subtitles?lang=ro`: un editor pune una lângă film.
//!   Una nouă în aceeași limbă o înlocuiește pe cea veche.

use axum::Json;
use axum::body::Bytes;
use axum::extract::{Path, Query, State as Shared};
use axum::http::header::CONTENT_TYPE;
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use serde::{Deserialize, Serialize};

use crate::catalog::Catalog;
use crate::media_scan::Place;
use crate::state::State;
use crate::subtitles_find::{new_path, sidecars};
use crate::subtitles_vtt::to_vtt;

#[derive(Deserialize)]
pub struct Key {
    t: Option<String>,
    lang: Option<String>,
}

#[derive(Serialize)]
pub struct Listed {
    lang: String,
    url: String,
}

pub async fn list_subtitles(
    Shared(state): Shared<State>,
    Path(id): Path<String>,
    Query(key): Query<Key>,
    headers: HeaderMap,
) -> Response {
    let Some(account) = state.player(&headers, key.t.as_deref()) else {
        return StatusCode::UNAUTHORIZED.into_response();
    };
    let Some(found) = state.catalog_for(Some(&account)).file(&id).cloned() else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let mut listed = Vec::new();
    for (number, sidecar) in sidecars(&found).into_iter().enumerate() {
        let url = format!("/api/media/{id}/subtitles/{number}");
        listed.push(Listed {
            lang: sidecar.lang,
            url,
        });
    }
    Json(listed).into_response()
}

pub async fn one_subtitle(
    Shared(state): Shared<State>,
    Path((id, number)): Path<(String, usize)>,
    Query(key): Query<Key>,
    headers: HeaderMap,
) -> Response {
    let Some(account) = state.player(&headers, key.t.as_deref()) else {
        return StatusCode::UNAUTHORIZED.into_response();
    };
    vtt_of(&state.catalog_for(Some(&account)), &id, number)
}

/// Și pentru add-on (`addon_subtitles.rs`), după verificarea lui.
pub fn vtt_of(catalog: &Catalog, id: &str, number: usize) -> Response {
    let Some(found) = catalog.file(id).cloned() else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let Some(sidecar) = sidecars(&found).into_iter().nth(number) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    match std::fs::read(&sidecar.path) {
        Ok(bytes) => ([(CONTENT_TYPE, "text/vtt; charset=utf-8")], to_vtt(&bytes)).into_response(),
        Err(_) => StatusCode::NOT_FOUND.into_response(),
    }
}

/// Corpul e fișierul întreg (cel mult 2 MB, limita implicită a lui axum).
pub async fn add_subtitle(
    Shared(state): Shared<State>,
    Path(id): Path<String>,
    Query(key): Query<Key>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    let account = match state.editor(&headers) {
        Ok(account) => account,
        Err(status) => return status.into_response(),
    };
    let lang = key.lang.unwrap_or_default().to_lowercase();
    let short = (2..=3).contains(&lang.len()) && lang.chars().all(|c| c.is_ascii_lowercase());
    if !short {
        return (StatusCode::UNPROCESSABLE_ENTITY, "bad-lang").into_response();
    }
    let Some(found) = state.catalog_for(Some(&account)).file(&id).cloned() else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let Place::Disk(video) = &found.place else {
        return (StatusCode::CONFLICT, "s3-read-only").into_response();
    };
    let text = to_vtt(&body);
    if !text.contains("-->") {
        return (StatusCode::UNPROCESSABLE_ENTITY, "not-subtitle").into_response();
    }
    let Some(path) = new_path(video, &lang, "vtt") else {
        return StatusCode::NOT_FOUND.into_response();
    };
    // Una în aceeași limbă, venită ca SRT, ar apărea de două ori; o scoatem.
    let _ = std::fs::remove_file(path.with_extension("srt"));
    if let Err(error) = std::fs::write(&path, text) {
        eprintln!("noctura-server: nu pot salva subtitrarea: {error}");
        return StatusCode::INTERNAL_SERVER_ERROR.into_response();
    }
    state.note(&account, "subtitle", &format!("{} ({lang})", found.path));
    StatusCode::NO_CONTENT.into_response()
}
