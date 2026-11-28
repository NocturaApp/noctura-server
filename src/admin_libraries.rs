//! Bibliotecile, din pagina „Conturi” (doar administratorii):
//! - `GET /api/libraries` le arată, `POST /api/libraries {name}` face una;
//! - `DELETE /api/libraries/{id}` o șterge; titlurile ei rămân, fără bibliotecă.
//!
//! Lista o pot citi și editorii, ca să aleagă biblioteca unui titlu.

use axum::Json;
use axum::extract::{Path, State as Shared};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use serde::Deserialize;

use crate::admin_accounts::failed;
use crate::state::State;

#[derive(Deserialize)]
pub struct Asked {
    name: String,
}

pub async fn list_libraries(Shared(state): Shared<State>, headers: HeaderMap) -> Response {
    if let Err(status) = state.editor(&headers) {
        return status.into_response();
    }
    let Some(accounts) = state.accounts() else {
        return StatusCode::INTERNAL_SERVER_ERROR.into_response();
    };
    match accounts.libraries() {
        Ok(list) => Json(list).into_response(),
        Err(error) => failed(error),
    }
}

pub async fn add_library(
    Shared(state): Shared<State>,
    headers: HeaderMap,
    Json(asked): Json<Asked>,
) -> Response {
    let admin = match state.admin(&headers) {
        Ok(admin) => admin,
        Err(status) => return status.into_response(),
    };
    let Some(accounts) = state.accounts() else {
        return StatusCode::INTERNAL_SERVER_ERROR.into_response();
    };
    match accounts.add_library(&asked.name) {
        Ok(Some(made)) => {
            state.note(&admin, "library", &made.name);
            (StatusCode::CREATED, Json(made)).into_response()
        }
        Ok(None) => (StatusCode::CONFLICT, "library-taken").into_response(),
        Err(error) => failed(error),
    }
}

pub async fn remove_library(
    Shared(state): Shared<State>,
    headers: HeaderMap,
    Path(id): Path<i64>,
) -> Response {
    let admin = match state.admin(&headers) {
        Ok(admin) => admin,
        Err(status) => return status.into_response(),
    };
    let Some(accounts) = state.accounts() else {
        return StatusCode::INTERNAL_SERVER_ERROR.into_response();
    };
    match accounts.remove_library(id) {
        Ok(()) => {
            state.note(&admin, "remove-library", &id.to_string());
            StatusCode::NO_CONTENT.into_response()
        }
        Err(error) => failed(error),
    }
}
