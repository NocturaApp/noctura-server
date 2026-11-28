//! Ce vede un invitat cu linkul `/watch/{cod}`, fără cont: doar fișierul dat.
//! - `GET /api/watch/{code}`: numele și subtitrările;
//! - `GET /api/watch/{code}/video`: fișierul, cu `Range`, ca la conturi;
//! - `GET /api/watch/{code}/subtitles/{n}`: o subtitrare, ca WebVTT.
//!
//! Codul se verifică la fiecare cerere, deci un link retras se oprește imediat.

use axum::Json;
use axum::extract::{Path, Request, State as Shared};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde_json::json;

use crate::media_serve::serve;
use crate::own_subtitles::vtt_of;
use crate::state::State;
use crate::subtitles_find::sidecars;

/// Fișierul linkului; `None` pentru un link retras, expirat sau inventat.
fn shared(state: &State, code: &str) -> Option<String> {
    state.accounts()?.shared_file(code).ok()?
}

pub async fn watch_info(Shared(state): Shared<State>, Path(code): Path<String>) -> Response {
    let catalog = state.media.shelf.get();
    let found = shared(&state, &code).and_then(|id| catalog.file(&id).cloned());
    let Some(found) = found else {
        // Ca la login: un cod greșit așteaptă, deci nu se poate ghici încercând.
        tokio::time::sleep(std::time::Duration::from_secs(1)).await;
        return StatusCode::NOT_FOUND.into_response();
    };
    let mut subtitles = Vec::new();
    for (number, sidecar) in sidecars(&found).into_iter().enumerate() {
        let url = format!("/api/watch/{code}/subtitles/{number}");
        subtitles.push(json!({ "lang": sidecar.lang, "url": url }));
    }
    let name = catalog.file_name(&found.id).unwrap_or_default();
    Json(json!({ "name": name, "subtitles": subtitles })).into_response()
}

pub async fn watch_video(
    Shared(state): Shared<State>,
    Path(code): Path<String>,
    request: Request,
) -> Response {
    let Some(id) = shared(&state, &code) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let catalog = state.media.shelf.get();
    match catalog.file(&id) {
        Some(found) => serve(&state, found, request).await,
        None => StatusCode::NOT_FOUND.into_response(),
    }
}

pub async fn watch_subtitle(
    Shared(state): Shared<State>,
    Path((code, number)): Path<(String, usize)>,
) -> Response {
    match shared(&state, &code) {
        Some(id) => vtt_of(&state.media.shelf.get(), &id, number),
        None => StatusCode::NOT_FOUND.into_response(),
    }
}
