//! Linkurile pentru invitați, făcute de editori din pagina unui titlu:
//! - `POST /api/shares {id, days}` dă codul (o singură dată: în fișier e doar hash-ul);
//! - `GET /api/shares` arată cele încă bune, `DELETE /api/shares/{id}` retrage unul.

use axum::Json;
use axum::extract::{Path, State as Shared};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::accounts::Accounts;
use crate::admin_accounts::failed;
use crate::state::State;

#[derive(Deserialize)]
pub struct Asked {
    id: String,
    days: Option<i64>,
}

#[derive(Serialize)]
pub struct Listed {
    id: i64,
    name: String,
    made_by: String,
    expires: String,
}

/// Cel mult o lună: un link uitat nu trebuie să meargă la nesfârșit.
pub async fn add_share(
    Shared(state): Shared<State>,
    headers: HeaderMap,
    Json(asked): Json<Asked>,
) -> Response {
    let account = match state.editor(&headers) {
        Ok(account) => account,
        Err(status) => return status.into_response(),
    };
    let Some(name) = state.catalog_for(Some(&account)).file_name(&asked.id) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let limits = state
        .accounts()
        .and_then(|accounts| accounts.limits(account.id).ok());
    if !limits.is_some_and(|limits| limits.can_share) {
        return (StatusCode::FORBIDDEN, "no-share").into_response();
    }
    let days = asked.days.unwrap_or(7).clamp(1, 30);
    let made = Accounts::open(&state.config.accounts())
        .and_then(|a| a.new_share(&asked.id, &account.name, days));
    match made {
        Ok(code) => {
            state.note(&account, "share", &format!("{name} ({days})"));
            (
                StatusCode::CREATED,
                Json(json!({ "code": code, "days": days })),
            )
                .into_response()
        }
        Err(error) => failed(error),
    }
}

pub async fn list_shares(Shared(state): Shared<State>, headers: HeaderMap) -> Response {
    if let Err(status) = state.editor(&headers) {
        return status.into_response();
    }
    let shares = match Accounts::open(&state.config.accounts()).and_then(|a| a.shares()) {
        Ok(shares) => shares,
        Err(error) => return failed(error),
    };
    let catalog = state.media.shelf.get();
    let mut listed = Vec::new();
    for share in shares {
        let name = catalog.file_name(&share.file_id).unwrap_or_default();
        let (id, made_by, expires) = (share.id, share.made_by, share.expires);
        listed.push(Listed {
            id,
            name,
            made_by,
            expires,
        });
    }
    Json(listed).into_response()
}

pub async fn delete_share(
    Shared(state): Shared<State>,
    headers: HeaderMap,
    Path(id): Path<i64>,
) -> Response {
    if let Err(status) = state.editor(&headers) {
        return status.into_response();
    }
    match Accounts::open(&state.config.accounts()).and_then(|a| a.remove_share(id)) {
        Ok(true) => StatusCode::NO_CONTENT.into_response(),
        Ok(false) => StatusCode::NOT_FOUND.into_response(),
        Err(error) => failed(error),
    }
}
