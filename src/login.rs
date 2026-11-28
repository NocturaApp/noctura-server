//! Logarea din pagina web. Încercările merg pe rând, iar o parolă greșită mai
//! așteaptă o secundă, deci cineva din rețea poate încerca cel mult o parolă pe
//! secundă. Hash-ul argon2 durează, așa că rulează pe un fir de fundal. Aplicația
//! Noctura se loghează la fel, prin `addon_login.rs`.

use std::time::Duration;

use axum::Json;
use axum::extract::State as Shared;
use axum::http::header::SET_COOKIE;
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use serde::Deserialize;

use crate::accounts::Accounts;
use crate::cookie;
use crate::state::State;

#[derive(Deserialize)]
pub struct Login {
    pub name: String,
    pub password: String,
}

pub async fn login(Shared(state): Shared<State>, Json(login): Json<Login>) -> Response {
    let _turn = state.login_turn.lock().await;
    let path = state.config.accounts();
    let checked = tokio::task::spawn_blocking(move || check(&path, &login)).await;
    match checked {
        Ok(Ok(Some(token))) => [(SET_COOKIE, cookie::set(&token))].into_response(),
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

/// Cheia sesiunii noi, dacă numele și parola se potrivesc.
pub fn check(path: &std::path::Path, login: &Login) -> anyhow::Result<Option<String>> {
    let accounts = Accounts::open(path)?;
    match accounts.check(&login.name, &login.password)? {
        Some(account) => Ok(Some(accounts.create_session(account.id)?)),
        None => Ok(None),
    }
}

pub async fn logout(Shared(state): Shared<State>, headers: HeaderMap) -> Response {
    if let (Some(token), Some(accounts)) = (cookie::token(&headers), state.accounts())
        && let Err(error) = accounts.end_session(&token)
    {
        eprintln!("noctura-server: nu pot închide sesiunea: {error:#}");
    }
    [(SET_COOKIE, cookie::clear())].into_response()
}

/// O cheie doar pentru filme, pentru linkul „Deschide în VLC” (VLC nu știe de
/// cookie-uri). Cheia din cookie rămâne `HttpOnly`, nevăzută de scripturi.
pub async fn play_key(Shared(state): Shared<State>, headers: HeaderMap) -> Response {
    let (Some(account), Some(accounts)) = (state.user(&headers), state.accounts()) else {
        return StatusCode::UNAUTHORIZED.into_response();
    };
    match accounts.create_play_key(account.id) {
        Ok(key) => key.into_response(),
        Err(error) => {
            eprintln!("noctura-server: nu pot face cheia pentru VLC: {error:#}");
            StatusCode::INTERNAL_SERVER_ERROR.into_response()
        }
    }
}
