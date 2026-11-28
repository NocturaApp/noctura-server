//! Logarea aplicației Noctura în modul privat: `POST /addon/login` cu
//! `{"name", "password"}` dă `{"session": "…"}`, de trimis apoi la fiecare cerere
//! ca `Authorization: Bearer …` (și playerului, pentru fișierul filmului). E
//! aceeași sesiune ca în pagina web: ține 30 de zile și se închide cu
//! `POST /addon/logout`. Ca acolo, o parolă greșită mai așteaptă o secundă.

use std::time::Duration;

use axum::Json;
use axum::extract::State as Shared;
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use serde::Serialize;

use crate::addon_access::bearer;
use crate::login::{Login, check};
use crate::state::State;

#[derive(Serialize)]
struct Session {
    session: String,
}

pub async fn addon_login(Shared(state): Shared<State>, Json(login): Json<Login>) -> Response {
    let _turn = state.login_turn.lock().await;
    let path = state.config.accounts();
    let checked = tokio::task::spawn_blocking(move || check(&path, &login)).await;
    match checked {
        Ok(Ok(Some(session))) => Json(Session { session }).into_response(),
        Ok(Ok(None)) => {
            tokio::time::sleep(Duration::from_secs(1)).await;
            StatusCode::UNAUTHORIZED.into_response()
        }
        Ok(Err(error)) => {
            eprintln!("noctura-server: nu pot citi conturile: {error:#}");
            StatusCode::INTERNAL_SERVER_ERROR.into_response()
        }
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    }
}

pub async fn addon_logout(Shared(state): Shared<State>, headers: HeaderMap) -> Response {
    if let (Some(session), Some(accounts)) = (bearer(&headers), state.accounts())
        && let Err(error) = accounts.end_session(session)
    {
        eprintln!("noctura-server: nu pot închide sesiunea: {error:#}");
    }
    StatusCode::NO_CONTENT.into_response()
}
