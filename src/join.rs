//! Pagina de înscriere a unui invitat (`/join/{cod}`):
//! - `GET /api/join/{code}` spune rolul, ca pagina să știe că linkul merge;
//! - `POST /api/join/{code} {name, password}` face contul și îl loghează direct.
//!
//! Ca la login, încercările merg pe rând și un cod greșit mai așteaptă o secundă:
//! codurile nu se pot ghici încercând.

use std::time::Duration;

use axum::Json;
use axum::extract::{Path, State as Shared};
use axum::http::StatusCode;
use axum::http::header::SET_COOKIE;
use axum::response::{IntoResponse, Response};
use serde_json::json;

use crate::accounts::{Account, Accounts};
use crate::admin_accounts::failed;
use crate::cookie;
use crate::login::Login;
use crate::state::State;

pub async fn invite_role(Shared(state): Shared<State>, Path(code): Path<String>) -> Response {
    let _turn = state.login_turn.lock().await;
    let role = Accounts::open(&state.config.accounts()).and_then(|a| a.invite_role(&code));
    match role {
        Ok(Some(role)) => Json(json!({ "role": role })).into_response(),
        Ok(None) => unknown().await,
        Err(error) => failed(error),
    }
}

pub async fn join(
    Shared(state): Shared<State>,
    Path(code): Path<String>,
    Json(login): Json<Login>,
) -> Response {
    let _turn = state.login_turn.lock().await;
    let path = state.config.accounts();
    let made = tokio::task::spawn_blocking(move || make(&path, &code, &login)).await;
    match made {
        Ok(Ok(Some((account, token)))) => {
            state.note(&account, "join", account.role.as_str());
            let set = [(SET_COOKIE, cookie::set(&token))];
            (StatusCode::CREATED, set, Json(account)).into_response()
        }
        Ok(Ok(None)) => unknown().await,
        Ok(Err(error)) => failed(error),
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    }
}

fn make(
    path: &std::path::Path,
    code: &str,
    login: &Login,
) -> anyhow::Result<Option<(Account, String)>> {
    let accounts = Accounts::open(path)?;
    let Some(account) = accounts.use_invite(code, &login.name, &login.password)? else {
        return Ok(None);
    };
    let token = accounts.create_session(account.id)?;
    Ok(Some((account, token)))
}

/// Un link folosit, expirat sau inventat: 404, după o secundă.
async fn unknown() -> Response {
    tokio::time::sleep(Duration::from_secs(1)).await;
    StatusCode::NOT_FOUND.into_response()
}
