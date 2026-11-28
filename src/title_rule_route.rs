//! `PUT /api/media/{id}/rule {library, age}`: un editor pune titlul fișierului
//! într-o bibliotecă și îi spune vârsta (`title_rules.rs`). Regula ține de
//! folderul de sus, deci prinde tot serialul sau toate variantele filmului.

use axum::Json;
use axum::extract::{Path, State as Shared};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};

use crate::admin_accounts::failed;
use crate::state::State;
use crate::title_rules::{Rule, top_folder};

pub async fn set_rule(
    Shared(state): Shared<State>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Json(rule): Json<Rule>,
) -> Response {
    let account = match state.editor(&headers) {
        Ok(account) => account,
        Err(status) => return status.into_response(),
    };
    if rule.age.is_some_and(|age| age > 18) {
        return (StatusCode::UNPROCESSABLE_ENTITY, "bad-age").into_response();
    }
    let Some(found) = state.catalog_for(Some(&account)).file(&id).cloned() else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let Some(accounts) = state.accounts() else {
        return StatusCode::INTERNAL_SERVER_ERROR.into_response();
    };
    let folder = top_folder(&found.path);
    let known = accounts.libraries().map(|list| {
        rule.library
            .is_none_or(|wanted| list.iter().any(|library| library.id == wanted))
    });
    match known.and_then(|known| match known {
        true => accounts.set_title_rule(folder, rule).map(|_| true),
        false => Ok(false),
    }) {
        Ok(true) => {
            state.note(&account, "rule", folder);
            StatusCode::NO_CONTENT.into_response()
        }
        Ok(false) => (StatusCode::UNPROCESSABLE_ENTITY, "bad-library").into_response(),
        Err(error) => failed(error),
    }
}
