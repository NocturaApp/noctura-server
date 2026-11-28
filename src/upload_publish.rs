//! `POST /api/uploads/{id}/publish`: „Publică”. Abia acum filmul intră în
//! catalog. Cu un id IMDb ales, numele, anul și posterul le ia serverul din
//! Cinemeta; fără, rămân titlul și anul scrise în pagină. Filmul merge în folderul
//! serverului sau, dacă serverul are doar S3, în bucket.

use axum::Json;
use axum::extract::{Path, State as Shared};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use serde::Deserialize;
use serde_json::json;

use crate::cinemeta::Meta;
use crate::cinemeta_meta::lookup;
use crate::state::State;
use crate::upload_move::{Moved, move_in};
use crate::upload_names::{destination, extension};
use crate::upload_place::{Refusal, find_upload, upload_folder};
use crate::upload_send::send_in;

#[derive(Deserialize)]
pub struct Chosen {
    kind: String,
    imdb_id: Option<String>,
    #[serde(default)]
    title: String,
    year: Option<u16>,
    season: Option<u32>,
    episode: Option<u32>,
}

pub async fn publish(
    Shared(state): Shared<State>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Json(chosen): Json<Chosen>,
) -> Response {
    let account = match state.editor(&headers) {
        Ok(account) => account,
        Err(status) => return status.into_response(),
    };
    let folder = match upload_folder(&state) {
        Ok(folder) => folder,
        Err(refused) => return refused.into_response(),
    };
    let Some(upload) = find_upload(&folder, &id) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    if upload.received() != upload.ticket.size {
        return (StatusCode::CONFLICT, "not-finished").into_response();
    }
    let episode = match (chosen.kind.as_str(), chosen.season, chosen.episode) {
        ("movie", _, _) => None,
        ("series", Some(season), Some(episode)) => Some((season, episode)),
        _ => return (StatusCode::UNPROCESSABLE_ENTITY, "bad-episode").into_response(),
    };
    let found = match find_meta(&state, &chosen).await {
        Ok(found) => found,
        Err(refused) => return refused.into_response(),
    };
    let (title, year) = match &found {
        Some(meta) => (meta.name.clone(), meta.year()),
        None => (chosen.title.trim().to_string(), chosen.year),
    };
    let relative = destination(&title, year, episode, &extension(&upload.ticket.path));
    let kind = chosen.kind.as_str();
    let moved = match (&state.media.settings.folder, &state.media.s3) {
        (None, Some(s3)) => send_in(&state, s3, &upload, &relative, kind, found.as_ref()).await,
        _ => move_in(
            &state.media.matches,
            &folder,
            &upload,
            &relative,
            kind,
            found.as_ref(),
        ),
    };
    match moved {
        Ok(Moved::Done) => {
            state.note(&account, "publish", &relative);
            if let Some(accounts) = state.accounts() {
                let _ = accounts.own(&relative, account.id, upload.ticket.size);
            }
            state.media.shelf.wake();
            Json(json!({ "path": relative })).into_response()
        }
        Ok(Moved::Taken) => (StatusCode::CONFLICT, "exists").into_response(),
        Ok(Moved::Unreadable) => (StatusCode::UNPROCESSABLE_ENTITY, "bad-title").into_response(),
        Err(error) => {
            eprintln!("noctura-server: nu pot publica filmul: {error:#}");
            StatusCode::INTERNAL_SERVER_ERROR.into_response()
        }
    }
}

/// Titlul ales, din Cinemeta; `None` dacă editorul n-a ales unul.
async fn find_meta(state: &State, chosen: &Chosen) -> Result<Option<Meta>, Refusal> {
    let Some(imdb_id) = chosen.imdb_id.as_deref() else {
        return Ok(None);
    };
    let base = &state.media.settings.addon.cinemeta;
    match lookup(&state.media.client, base, &chosen.kind, imdb_id).await {
        Ok(Some(meta)) => Ok(Some(meta)),
        Ok(None) => Err((StatusCode::UNPROCESSABLE_ENTITY, "unknown-title")),
        Err(error) => {
            eprintln!("noctura-server: Cinemeta nu răspunde: {error:#}");
            Err((StatusCode::BAD_GATEWAY, "cinemeta"))
        }
    }
}
