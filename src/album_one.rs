//! Un album: `GET /api/albums/{id}` dă pozele (și, proprietarului, cu cine e
//! împărțit și linkurile lui), `PUT /api/albums/{id}/people` schimbă cu cine e
//! împărțit, iar `DELETE` îl șterge cu tot cu poze. Doar proprietarul schimbă ceva.

use axum::Json;
use axum::extract::{Path, State as Shared};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use serde::Deserialize;
use serde_json::json;

use crate::admin_accounts::failed;
use crate::album_access::album_seen;
use crate::album_files::remove_album;
use crate::state::State;

#[derive(Deserialize)]
pub struct People {
    people: Vec<i64>,
}

pub async fn get_album(
    Shared(state): Shared<State>,
    headers: HeaderMap,
    Path(id): Path<i64>,
) -> Response {
    let seen = match album_seen(&state, &headers, id, false) {
        Ok(seen) => seen,
        Err(status) => return status.into_response(),
    };
    let accounts = &seen.accounts;
    let read = || -> anyhow::Result<_> {
        let photos = accounts.photos(id)?;
        let (people, links) = match seen.mine {
            true => (accounts.album_people(id)?, accounts.album_links(id)?),
            false => (Vec::new(), Vec::new()),
        };
        Ok(
            json!({ "album": seen.album, "mine": seen.mine, "photos": photos, "people": people, "links": links }),
        )
    };
    match read() {
        Ok(answer) => Json(answer).into_response(),
        Err(error) => failed(error),
    }
}

pub async fn set_people(
    Shared(state): Shared<State>,
    headers: HeaderMap,
    Path(id): Path<i64>,
    Json(asked): Json<People>,
) -> Response {
    let seen = match album_seen(&state, &headers, id, true) {
        Ok(seen) => seen,
        Err(status) => return status.into_response(),
    };
    match seen.accounts.set_album_people(id, &asked.people) {
        Ok(()) => {
            state.note(&seen.account, "album-people", &seen.album.name);
            StatusCode::NO_CONTENT.into_response()
        }
        Err(error) => failed(error),
    }
}

pub async fn delete_album(
    Shared(state): Shared<State>,
    headers: HeaderMap,
    Path(id): Path<i64>,
) -> Response {
    let seen = match album_seen(&state, &headers, id, true) {
        Ok(seen) => seen,
        Err(status) => return status.into_response(),
    };
    match remove_album(&state.config, &seen.accounts, id) {
        Ok(()) => {
            state.note(&seen.account, "remove-album", &seen.album.name);
            StatusCode::NO_CONTENT.into_response()
        }
        Err(error) => failed(error),
    }
}
