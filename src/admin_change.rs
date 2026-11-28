//! Schimbările unui cont din pagina „Conturi”: rolul, parola, ștergerea. Un
//! administrator nu-și poate lua singur rolul și nu se poate șterge (409 „self”):
//! altfel serverul ar putea rămâne fără niciun administrator.

use axum::Json;
use axum::extract::{Path, State as Shared};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use serde::Deserialize;

use crate::accounts::{Account, Accounts};
use crate::admin_accounts::failed;
use crate::roles::Role;
use crate::state::State;
use crate::user_library::remove_account;

#[derive(Deserialize)]
pub struct Change {
    role: Option<String>,
    password: Option<String>,
}

/// `PATCH /api/accounts/{id}` cu `role` sau `password`.
pub async fn change_account(
    Shared(state): Shared<State>,
    headers: HeaderMap,
    Path(id): Path<i64>,
    Json(change): Json<Change>,
) -> Response {
    let (admin, account) = match admin_and(&state, &headers, id) {
        Ok(both) => both,
        Err(status) => return status.into_response(),
    };
    let path = state.config.accounts();
    if let Some(text) = change.role {
        let Some(role) = Role::parse(&text) else {
            return (StatusCode::UNPROCESSABLE_ENTITY, "bad-role").into_response();
        };
        if admin.id == id {
            return (StatusCode::CONFLICT, "self").into_response();
        }
        if let Err(error) = Accounts::open(&path).and_then(|a| a.set_role(id, role)) {
            return failed(error);
        }
        state.note(
            &admin,
            "role",
            &format!("{} → {}", account.name, role.as_str()),
        );
    }
    if let Some(password) = change.password {
        let set =
            tokio::task::spawn_blocking(move || Accounts::open(&path)?.set_password(id, &password));
        match set.await {
            Ok(Ok(())) => state.note(&admin, "password", &account.name),
            Ok(Err(error)) => return failed(error),
            Err(_) => return StatusCode::INTERNAL_SERVER_ERROR.into_response(),
        }
    }
    StatusCode::NO_CONTENT.into_response()
}

/// `DELETE /api/accounts/{id}`: contul și istoricul lui.
pub async fn delete_account(
    Shared(state): Shared<State>,
    headers: HeaderMap,
    Path(id): Path<i64>,
) -> Response {
    let (admin, account) = match admin_and(&state, &headers, id) {
        Ok(both) => both,
        Err(status) => return status.into_response(),
    };
    if admin.id == id {
        return (StatusCode::CONFLICT, "self").into_response();
    }
    if let Err(error) = remove_account(&state.config, id) {
        return failed(error);
    }
    state.note(&admin, "remove-account", &account.name);
    StatusCode::NO_CONTENT.into_response()
}

/// Administratorul care cere și contul cerut (404 dacă nu există).
fn admin_and(
    state: &State,
    headers: &HeaderMap,
    id: i64,
) -> Result<(Account, Account), StatusCode> {
    let admin = state.admin(headers)?;
    let found = state
        .accounts()
        .and_then(|accounts| accounts.find(id).ok().flatten());
    match found {
        Some(account) => Ok((admin, account)),
        None => Err(StatusCode::NOT_FOUND),
    }
}
