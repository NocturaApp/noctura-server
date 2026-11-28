//! Proprietarul unui album îi face linkuri pentru oameni fără cont, dacă are voie
//! să partajeze (`limits.rs`): `POST /api/albums/{id}/links {days, password}` și
//! `DELETE /api/albums/{id}/links/{link}`. Linkul merge cel mult 30 de zile.

use axum::Json;
use axum::extract::{Path, State as Shared};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use serde::Deserialize;
use serde_json::json;

use crate::admin_accounts::failed;
use crate::album_access::album_seen;
use crate::state::State;

#[derive(Deserialize)]
pub struct Asked {
    days: i64,
    #[serde(default)]
    password: String,
}

pub async fn add_album_link(
    Shared(state): Shared<State>,
    headers: HeaderMap,
    Path(id): Path<i64>,
    Json(asked): Json<Asked>,
) -> Response {
    let seen = match album_seen(&state, &headers, id, true) {
        Ok(seen) => seen,
        Err(status) => return status.into_response(),
    };
    if !seen
        .accounts
        .limits(seen.account.id)
        .is_ok_and(|limits| limits.can_share)
    {
        return (StatusCode::FORBIDDEN, "no-share").into_response();
    }
    let password = Some(asked.password.as_str()).filter(|password| !password.is_empty());
    let days = asked.days.clamp(1, 30);
    match seen.accounts.new_album_link(id, days, password) {
        Ok(code) => {
            state.note(&seen.account, "album-link", &seen.album.name);
            (StatusCode::CREATED, Json(json!({ "code": code }))).into_response()
        }
        Err(error) => failed(error),
    }
}

pub async fn delete_album_link(
    Shared(state): Shared<State>,
    headers: HeaderMap,
    Path((id, link)): Path<(i64, i64)>,
) -> Response {
    let seen = match album_seen(&state, &headers, id, true) {
        Ok(seen) => seen,
        Err(status) => return status.into_response(),
    };
    match seen.accounts.remove_album_link(id, link) {
        Ok(true) => StatusCode::NO_CONTENT.into_response(),
        Ok(false) => StatusCode::NOT_FOUND.into_response(),
        Err(error) => failed(error),
    }
}
