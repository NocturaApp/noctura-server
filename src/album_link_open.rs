//! Albumul văzut printr-un link, fără cont (`/album/{cod}`):
//! - `POST /api/album-link/{code} {password}` dă numele, pozele și o cheie de o zi;
//!   o parolă greșită sau un cod inventat mai așteaptă o secundă, ca la login;
//! - `GET /api/album-link/photo/{id}/{size}?k=cheie` dă o poză a acelui album.

use std::time::Duration;

use axum::Json;
use axum::extract::{Path, Query, State as Shared};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::accounts::Accounts;
use crate::admin_accounts::failed;
use crate::album_link_keys::Opened;
use crate::photo_serve::send;
use crate::state::State;

#[derive(Deserialize)]
pub struct Asked {
    #[serde(default)]
    password: String,
}

#[derive(Deserialize)]
pub struct Key {
    k: String,
}

pub async fn open_link(
    Shared(state): Shared<State>,
    Path(code): Path<String>,
    Json(asked): Json<Asked>,
) -> Response {
    let _turn = state.login_turn.lock().await;
    match read(&state, &code, &asked.password) {
        Ok(Ok(answer)) => Json(answer).into_response(),
        Ok(Err(why)) => {
            tokio::time::sleep(Duration::from_secs(1)).await;
            let status = if why == "password" {
                StatusCode::UNAUTHORIZED
            } else {
                StatusCode::NOT_FOUND
            };
            (status, why).into_response()
        }
        Err(error) => failed(error),
    }
}

/// Albumul linkului, sau de ce nu: `password` (lipsă ori greșită) sau `unknown`.
fn read(state: &State, code: &str, password: &str) -> anyhow::Result<Result<Value, &'static str>> {
    let accounts = Accounts::open(&state.config.accounts())?;
    let (album_id, key) = match accounts.open_album_link(code, password)? {
        Opened::Album { album_id, key } => (album_id, key),
        Opened::NeedsPassword => return Ok(Err("password")),
        Opened::Unknown => return Ok(Err("unknown")),
    };
    let name = accounts
        .album(album_id)?
        .map(|album| album.name)
        .unwrap_or_default();
    Ok(Ok(
        json!({ "key": key, "name": name, "photos": accounts.photos(album_id)? }),
    ))
}

pub async fn link_photo(
    Shared(state): Shared<State>,
    Path((id, size)): Path<(i64, String)>,
    Query(key): Query<Key>,
) -> Response {
    let Some(accounts) = state.accounts() else {
        return StatusCode::INTERNAL_SERVER_ERROR.into_response();
    };
    let album = accounts.album_of_key(&key.k).ok().flatten();
    match accounts.photo(id).ok().flatten() {
        Some(photo) if Some(photo.album_id) == album => send(&state.config, &photo, &size).await,
        _ => StatusCode::NOT_FOUND.into_response(),
    }
}
