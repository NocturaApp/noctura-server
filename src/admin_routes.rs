//! Pagina „Conturi”, doar pentru administratori (verificat la fiecare cerere, cu
//! `State::admin`): conturile, rolurile, parolele și jurnalul schimbărilor.

use axum::Json;
use axum::Router;
use axum::extract::State as Shared;
use axum::http::HeaderMap;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, patch};

use crate::admin_accounts::{add_account, failed, list_accounts};
use crate::admin_change::{change_account, delete_account};
use crate::state::State;

pub fn admin_routes() -> Router<State> {
    Router::new()
        .route("/api/accounts", get(list_accounts).post(add_account))
        .route(
            "/api/accounts/{id}",
            patch(change_account).delete(delete_account),
        )
        .route("/api/journal", get(journal))
}

/// Ultimele 200 de rânduri din jurnal, cel mai nou primul (pagina le arată de sus).
async fn journal(Shared(state): Shared<State>, headers: HeaderMap) -> Response {
    if let Err(status) = state.admin(&headers) {
        return status.into_response();
    }
    let lines =
        crate::accounts::Accounts::open(&state.config.accounts()).and_then(|a| a.journal(200));
    match lines {
        Ok(mut lines) => {
            lines.reverse();
            Json(lines).into_response()
        }
        Err(error) => failed(error),
    }
}
