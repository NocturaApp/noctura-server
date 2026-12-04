//! Legarea dispozitivelor Noctura cu cod (`devices.rs`). `POST /api/pair` e
//! pentru aplicație: codul și numele dispozitivului, cheia înapoi. Restul e
//! pentru administratorii din pagina „Conturi”: un cod nou, lista de
//! dispozitive și scoaterea unuia. Ca tot `/api`, doar în casă și pe Tailscale.

use axum::extract::{Path, State as Shared};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{delete, get, post};
use axum::{Json, Router};
use serde::Deserialize;
use serde_json::json;

use crate::devices::CODE_LIFE;
use crate::state::State;
use crate::sync_routes::now_ms;

#[derive(Deserialize)]
pub struct Pairing {
    code: String,
    #[serde(default)]
    name: String,
}

pub fn device_routes() -> Router<State> {
    Router::new()
        .route("/api/pair", post(pair))
        .route("/api/devices", get(list))
        .route("/api/devices/code", post(new_code))
        .route("/api/devices/{id}", delete(remove))
}

/// 403 pentru un cod greșit, expirat sau folosit deja.
async fn pair(Shared(state): Shared<State>, Json(pairing): Json<Pairing>) -> Response {
    let Some(accounts) = state.accounts() else {
        return StatusCode::INTERNAL_SERVER_ERROR.into_response();
    };
    match accounts.pair_device(&pairing.code, &pairing.name, now_ms() / 1000) {
        Ok(Some(token)) => Json(json!({ "token": token })).into_response(),
        Ok(None) => StatusCode::FORBIDDEN.into_response(),
        Err(error) => broken(error),
    }
}

async fn new_code(Shared(state): Shared<State>, headers: HeaderMap) -> Response {
    if let Err(status) = state.admin(&headers) {
        return status.into_response();
    }
    let Some(accounts) = state.accounts() else {
        return StatusCode::INTERNAL_SERVER_ERROR.into_response();
    };
    match accounts.new_pair_code(now_ms() / 1000) {
        Ok(code) => Json(json!({ "code": code, "expires_in": CODE_LIFE })).into_response(),
        Err(error) => broken(error),
    }
}

async fn list(Shared(state): Shared<State>, headers: HeaderMap) -> Response {
    if let Err(status) = state.admin(&headers) {
        return status.into_response();
    }
    let Some(accounts) = state.accounts() else {
        return StatusCode::INTERNAL_SERVER_ERROR.into_response();
    };
    match accounts.devices() {
        Ok(devices) => Json(devices).into_response(),
        Err(error) => broken(error),
    }
}

async fn remove(Shared(state): Shared<State>, headers: HeaderMap, Path(id): Path<i64>) -> Response {
    if let Err(status) = state.admin(&headers) {
        return status.into_response();
    }
    let Some(accounts) = state.accounts() else {
        return StatusCode::INTERNAL_SERVER_ERROR.into_response();
    };
    match accounts.remove_device(id) {
        Ok(true) => StatusCode::NO_CONTENT.into_response(),
        Ok(false) => StatusCode::NOT_FOUND.into_response(),
        Err(error) => broken(error),
    }
}

fn broken(error: anyhow::Error) -> Response {
    eprintln!("noctura-server: nu pot schimba dispozitivele: {error:#}");
    StatusCode::INTERNAL_SERVER_ERROR.into_response()
}
