//! `POST /api/albums/{id}/photos?name=poza.jpg`, cu poza în corpul cererii: doar
//! proprietarul albumului, cât îi permite cota. Poza se scrie pe disc, apoi se
//! fac miniaturile (`photo_sizes.rs`); un fișier care nu e poză se șterge la loc.

use axum::Json;
use axum::body::Bytes;
use axum::extract::{Path, Query, State as Shared};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use serde::Deserialize;

use crate::admin_accounts::failed;
use crate::album_access::album_seen;
use crate::photo_store::store;
use crate::photos::Photo;
use crate::state::State;

/// Cât poate avea o poză; un RAW mare de la un aparat foto încape.
pub const MAX_PHOTO: usize = 80 * 1024 * 1024;
const KINDS: [&str; 8] = ["jpg", "jpeg", "png", "webp", "gif", "tif", "tiff", "bmp"];

#[derive(Deserialize)]
pub struct Named {
    name: String,
}

pub async fn add_photo(
    Shared(state): Shared<State>,
    headers: HeaderMap,
    Path(id): Path<i64>,
    Query(named): Query<Named>,
    body: Bytes,
) -> Response {
    let seen = match album_seen(&state, &headers, id, true) {
        Ok(seen) => seen,
        Err(status) => return status.into_response(),
    };
    let ext = named
        .name
        .rsplit_once('.')
        .map(|(_, ext)| ext.to_lowercase())
        .unwrap_or_default();
    if !KINDS.contains(&ext.as_str()) {
        return (StatusCode::UNPROCESSABLE_ENTITY, "photo-kind").into_response();
    }
    if let Err(refusal) = seen
        .accounts
        .check_quota(seen.account.id, body.len() as u64)
    {
        return refusal.into_response();
    }
    let name = named
        .name
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or("")
        .to_string();
    let photo = Photo {
        id: 0,
        album_id: id,
        name,
        ext,
        size: body.len() as i64,
        width: 0,
        height: 0,
        taken: None,
        camera: None,
    };
    let (config, owner) = (state.config.clone(), seen.account.id);
    let made = tokio::task::spawn_blocking(move || store(&config, photo, &body, owner)).await;
    match made {
        Ok(Ok(Some(photo))) => (StatusCode::CREATED, Json(photo)).into_response(),
        Ok(Ok(None)) => (StatusCode::UNPROCESSABLE_ENTITY, "not-photo").into_response(),
        Ok(Err(error)) => failed(error),
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    }
}
