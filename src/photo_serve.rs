//! O poză, pentru contul logat care vede albumul: `GET /api/photos/{id}/{size}`
//! (`thumb`, `medium` sau `full`). Proprietarul o șterge cu `DELETE /api/photos/{id}`.
//! Linkurile fără cont trec prin `album_link_open.rs`, care trimite tot de aici.

use axum::extract::{Path, State as Shared};
use axum::http::header::{CACHE_CONTROL, CONTENT_TYPE};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};

use crate::admin_accounts::failed;
use crate::album_access::album_seen;
use crate::album_files::{Size, photo_path, remove_photo};
use crate::config::Config;
use crate::photos::Photo;
use crate::state::State;

pub async fn get_photo(
    Shared(state): Shared<State>,
    headers: HeaderMap,
    Path((id, size)): Path<(i64, String)>,
) -> Response {
    let Some(photo) = state
        .accounts()
        .and_then(|accounts| accounts.photo(id).ok().flatten())
    else {
        return StatusCode::NOT_FOUND.into_response();
    };
    if let Err(status) = album_seen(&state, &headers, photo.album_id, false) {
        return status.into_response();
    }
    send(&state.config, &photo, &size).await
}

/// Fișierul pozei, cu tipul lui; browserul îl ține minte o zi, doar pentru el.
pub async fn send(config: &Config, photo: &Photo, size: &str) -> Response {
    let Some(size) = Size::named(size) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let kind = match (size, photo.ext.as_str()) {
        (Size::Thumb | Size::Medium, _) | (Size::Full, "jpg" | "jpeg") => "image/jpeg",
        (Size::Full, "tif" | "tiff") => "image/tiff",
        (Size::Full, "png") => "image/png",
        (Size::Full, "webp") => "image/webp",
        (Size::Full, "gif") => "image/gif",
        (Size::Full, _) => "image/bmp",
    };
    match tokio::fs::read(photo_path(config, photo, size)).await {
        Ok(bytes) => (
            [
                (CONTENT_TYPE, kind),
                (CACHE_CONTROL, "private, max-age=86400"),
            ],
            bytes,
        )
            .into_response(),
        Err(_) => StatusCode::NOT_FOUND.into_response(),
    }
}

pub async fn delete_photo(
    Shared(state): Shared<State>,
    headers: HeaderMap,
    Path(id): Path<i64>,
) -> Response {
    let Some(photo) = state
        .accounts()
        .and_then(|accounts| accounts.photo(id).ok().flatten())
    else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let seen = match album_seen(&state, &headers, photo.album_id, true) {
        Ok(seen) => seen,
        Err(status) => return status.into_response(),
    };
    match remove_photo(&state.config, &seen.accounts, &photo) {
        Ok(()) => StatusCode::NO_CONTENT.into_response(),
        Err(error) => failed(error),
    }
}
