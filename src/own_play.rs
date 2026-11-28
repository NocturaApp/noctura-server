//! `GET /api/media/{id}`: un fișier al serverului, pentru playerul paginii web.
//! Ca la `/stream`, contul vine din cookie sau, pentru VLC, din cheia `t`.
//! Cu `?download=1` browserul îl salvează, dacă are contul voie (`limits.rs`).

use axum::extract::{Path, Query, Request, State as Shared};
use axum::http::header::CONTENT_DISPOSITION;
use axum::http::{HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use serde::Deserialize;

use crate::media_serve::serve;
use crate::state::State;

#[derive(Deserialize)]
pub struct Key {
    t: Option<String>,
    download: Option<String>,
}

pub async fn play_file(
    Shared(state): Shared<State>,
    Path(id): Path<String>,
    Query(key): Query<Key>,
    request: Request,
) -> Response {
    let Some(account) = state.player(request.headers(), key.t.as_deref()) else {
        return StatusCode::UNAUTHORIZED.into_response();
    };
    let catalog = state.catalog_for(Some(&account));
    let Some(found) = catalog.file(&id) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    if key.download.is_none() {
        return serve(&state, found, request).await;
    }
    let allowed = state
        .accounts()
        .and_then(|accounts| accounts.limits(account.id).ok());
    if !allowed.is_some_and(|limits| limits.can_download) {
        return (StatusCode::FORBIDDEN, "no-download").into_response();
    }
    let mut response = serve(&state, found, request).await;
    // Numele rămâne doar cu litere simple, ca antetul să fie valid oricum.
    let name: String = found
        .path
        .rsplit('/')
        .next()
        .unwrap_or("film")
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || ".-_ ()".contains(c) {
                c
            } else {
                '_'
            }
        })
        .collect();
    let value = format!("attachment; filename=\"{name}\"");
    if let Ok(value) = HeaderValue::from_str(&value) {
        response.headers_mut().insert(CONTENT_DISPOSITION, value);
    }
    response
}
