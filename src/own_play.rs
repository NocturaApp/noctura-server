//! `GET /api/media/{id}`: un fișier al serverului, pentru playerul paginii web.
//! Ca la `/stream`, contul vine din cookie sau, pentru VLC, din cheia `t`.

use axum::extract::{Path, Query, Request, State as Shared};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde::Deserialize;

use crate::media_serve::serve;
use crate::state::State;

#[derive(Deserialize)]
pub struct Key {
    t: Option<String>,
}

pub async fn play_file(
    Shared(state): Shared<State>,
    Path(id): Path<String>,
    Query(key): Query<Key>,
    request: Request,
) -> Response {
    if state.player(request.headers(), key.t.as_deref()).is_none() {
        return StatusCode::UNAUTHORIZED.into_response();
    }
    let catalog = state.media.shelf.get();
    let Some(found) = catalog.file(&id) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    serve(&state, found, request).await
}
