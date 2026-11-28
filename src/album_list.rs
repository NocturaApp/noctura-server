//! Lista de albume a contului logat și un album nou. Orice cont își poate face
//! albume (și membrii), cât îi permite cota. `GET /api/people` dă numele
//! celorlalte conturi, ca proprietarul să aleagă cu cine împarte un album.

use axum::Json;
use axum::extract::State as Shared;
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::admin_accounts::failed;
use crate::state::State;

#[derive(Deserialize)]
pub struct Asked {
    name: String,
}

#[derive(Serialize)]
struct Person {
    id: i64,
    name: String,
}

pub async fn list_albums(Shared(state): Shared<State>, headers: HeaderMap) -> Response {
    let (Some(account), Some(accounts)) = (state.user(&headers), state.accounts()) else {
        return StatusCode::UNAUTHORIZED.into_response();
    };
    match accounts.albums_for(account.id) {
        Ok(list) => Json(list).into_response(),
        Err(error) => failed(error),
    }
}

pub async fn add_album(
    Shared(state): Shared<State>,
    headers: HeaderMap,
    Json(asked): Json<Asked>,
) -> Response {
    let (Some(account), Some(accounts)) = (state.user(&headers), state.accounts()) else {
        return StatusCode::UNAUTHORIZED.into_response();
    };
    if asked.name.trim().is_empty() {
        return (StatusCode::UNPROCESSABLE_ENTITY, "no-name").into_response();
    }
    match accounts.add_album(account.id, &asked.name) {
        Ok(id) => {
            state.note(&account, "album", asked.name.trim());
            (StatusCode::CREATED, Json(json!({ "id": id }))).into_response()
        }
        Err(error) => failed(error),
    }
}

pub async fn list_people(Shared(state): Shared<State>, headers: HeaderMap) -> Response {
    let (Some(account), Some(accounts)) = (state.user(&headers), state.accounts()) else {
        return StatusCode::UNAUTHORIZED.into_response();
    };
    let mut people = Vec::new();
    for other in accounts.list().unwrap_or_default() {
        if other.id != account.id {
            people.push(Person {
                id: other.id,
                name: other.name,
            });
        }
    }
    Json(people).into_response()
}
