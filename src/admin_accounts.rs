//! `GET /api/accounts` și `POST /api/accounts`: lista conturilor și un cont nou,
//! din pagina „Conturi”, doar pentru administratori. Hash-ul parolei durează,
//! deci rulează pe un fir de fundal, ca la login.

use axum::Json;
use axum::extract::State as Shared;
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use serde::Deserialize;

use crate::accounts::Accounts;
use crate::roles::Role;
use crate::rules::Refused;
use crate::state::State;

#[derive(Deserialize)]
pub struct New {
    name: String,
    password: String,
    role: String,
}

pub async fn list_accounts(Shared(state): Shared<State>, headers: HeaderMap) -> Response {
    if let Err(status) = state.admin(&headers) {
        return status.into_response();
    }
    match Accounts::open(&state.config.accounts()).and_then(|accounts| accounts.list()) {
        Ok(list) => Json(list).into_response(),
        Err(error) => failed(error),
    }
}

pub async fn add_account(
    Shared(state): Shared<State>,
    headers: HeaderMap,
    Json(new): Json<New>,
) -> Response {
    let admin = match state.admin(&headers) {
        Ok(admin) => admin,
        Err(status) => return status.into_response(),
    };
    let Some(role) = Role::parse(&new.role) else {
        return (StatusCode::UNPROCESSABLE_ENTITY, "bad-role").into_response();
    };
    let path = state.config.accounts();
    let made = tokio::task::spawn_blocking(move || {
        Accounts::open(&path)?.add_with_role(&new.name, &new.password, role)
    })
    .await;
    match made {
        Ok(Ok(account)) => {
            state.note(
                &admin,
                "add-account",
                &format!("{} ({})", account.name, role.as_str()),
            );
            (StatusCode::CREATED, Json(account)).into_response()
        }
        Ok(Err(error)) => failed(error),
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    }
}

/// Un nume sau o parolă refuzată e vina cererii (422, cu motivul); restul, a serverului.
pub fn failed(error: anyhow::Error) -> Response {
    if let Some(refused) = error.downcast_ref::<Refused>() {
        return (StatusCode::UNPROCESSABLE_ENTITY, refused.code()).into_response();
    }
    eprintln!("noctura-server: nu pot schimba conturile: {error:#}");
    StatusCode::INTERNAL_SERVER_ERROR.into_response()
}
