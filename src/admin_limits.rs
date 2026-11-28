//! Bifele, limitele și bibliotecile unui cont, din pagina „Conturi” (doar
//! administratorii): `GET /api/accounts/{id}/limits` și `PUT` cu același JSON.
//! Răspunsul spune și cât a încărcat contul până acum, pentru cotă.

use axum::Json;
use axum::extract::{Path, State as Shared};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use serde::{Deserialize, Serialize};

use crate::accounts::Accounts;
use crate::admin_accounts::failed;
use crate::limits::Limits;
use crate::state::State;

#[derive(Deserialize, Serialize)]
pub struct Settings {
    #[serde(flatten)]
    limits: Limits,
    libraries: Vec<i64>,
    #[serde(default, skip_deserializing)]
    used_mb: u64,
}

pub async fn get_limits(
    Shared(state): Shared<State>,
    headers: HeaderMap,
    Path(id): Path<i64>,
) -> Response {
    if let Err(status) = state.admin(&headers) {
        return status.into_response();
    }
    match Accounts::open(&state.config.accounts()).and_then(|a| read(&a, id)) {
        Ok(settings) => Json(settings).into_response(),
        Err(error) => failed(error),
    }
}

fn read(accounts: &Accounts, id: i64) -> anyhow::Result<Settings> {
    Ok(Settings {
        limits: accounts.limits(id)?,
        libraries: accounts.account_libraries(id)?,
        used_mb: accounts.used_by(id)?.div_ceil(1024 * 1024),
    })
}

pub async fn set_limits(
    Shared(state): Shared<State>,
    headers: HeaderMap,
    Path(id): Path<i64>,
    Json(settings): Json<Settings>,
) -> Response {
    let admin = match state.admin(&headers) {
        Ok(admin) => admin,
        Err(status) => return status.into_response(),
    };
    let saved = Accounts::open(&state.config.accounts()).and_then(|accounts| {
        let name = accounts.find(id)?.map(|account| account.name);
        accounts.set_limits(id, &settings.limits)?;
        accounts.set_account_libraries(id, &settings.libraries)?;
        Ok(name)
    });
    match saved {
        Ok(Some(name)) => {
            state.note(&admin, "limits", &name);
            StatusCode::NO_CONTENT.into_response()
        }
        Ok(None) => StatusCode::NOT_FOUND.into_response(),
        Err(error) => failed(error),
    }
}
