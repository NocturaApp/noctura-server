//! Invitațiile din pagina „Conturi”, doar pentru administratori:
//! - `POST /api/invites {role}` dă codul (o singură dată: în fișier e doar hash-ul);
//! - `GET /api/invites` arată cele încă bune, `DELETE /api/invites/{id}` retrage una.

use axum::Json;
use axum::extract::{Path, State as Shared};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use serde::Deserialize;
use serde_json::json;

use crate::accounts::Accounts;
use crate::admin_accounts::failed;
use crate::invites::DAYS;
use crate::roles::Role;
use crate::state::State;

#[derive(Deserialize)]
pub struct Asked {
    role: String,
}

pub async fn add_invite(
    Shared(state): Shared<State>,
    headers: HeaderMap,
    Json(asked): Json<Asked>,
) -> Response {
    let admin = match state.admin(&headers) {
        Ok(admin) => admin,
        Err(status) => return status.into_response(),
    };
    let Some(role) = Role::parse(&asked.role) else {
        return (StatusCode::UNPROCESSABLE_ENTITY, "bad-role").into_response();
    };
    let accounts = Accounts::open(&state.config.accounts());
    match accounts.and_then(|accounts| accounts.new_invite(role, &admin.name)) {
        Ok(code) => {
            state.note(&admin, "invite", role.as_str());
            let made = json!({ "code": code, "days": DAYS });
            (StatusCode::CREATED, Json(made)).into_response()
        }
        Err(error) => failed(error),
    }
}

pub async fn list_invites(Shared(state): Shared<State>, headers: HeaderMap) -> Response {
    if let Err(status) = state.admin(&headers) {
        return status.into_response();
    }
    match Accounts::open(&state.config.accounts()).and_then(|accounts| accounts.invites()) {
        Ok(list) => Json(list).into_response(),
        Err(error) => failed(error),
    }
}

pub async fn delete_invite(
    Shared(state): Shared<State>,
    headers: HeaderMap,
    Path(id): Path<i64>,
) -> Response {
    if let Err(status) = state.admin(&headers) {
        return status.into_response();
    }
    match Accounts::open(&state.config.accounts()).and_then(|a| a.remove_invite(id)) {
        Ok(true) => StatusCode::NO_CONTENT.into_response(),
        Ok(false) => StatusCode::NOT_FOUND.into_response(),
        Err(error) => failed(error),
    }
}
