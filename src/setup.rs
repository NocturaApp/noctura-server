//! Asistentul de la prima pornire, cât timp serverul n-are niciun cont:
//! - `GET /api/setup` spune dacă mai trebuie făcut și dacă știe deja unde stau
//!   filmele (de pildă din fișierul de configurare pus de Docker);
//! - `POST /api/setup` face contul de administrator, îl loghează și, dacă i se
//!   spune, scrie folderul sau bucketul S3 în `noctura-server.toml`.
//!
//! Cu primul cont făcut, ambele răspund „gata”: nimeni nu mai poate prelua serverul.
//! Pagina răspunde oricum doar în casă (`lan.rs`).

use axum::Json;
use axum::extract::State as Shared;
use axum::http::StatusCode;
use axum::http::header::SET_COOKIE;
use axum::response::{IntoResponse, Response};
use serde::Deserialize;
use serde_json::json;

use crate::accounts::Accounts;
use crate::admin_accounts::failed;
use crate::cookie;
use crate::rules::check;
use crate::settings::S3Settings;
use crate::setup_place::save_place;
use crate::state::State;

#[derive(Deserialize)]
pub struct Asked {
    name: String,
    password: String,
    folder: Option<String>,
    s3: Option<S3Settings>,
}

pub async fn setup_needed(Shared(state): Shared<State>) -> Response {
    let needed = state
        .accounts()
        .is_some_and(|a| a.list().is_ok_and(|l| l.is_empty()));
    let has_media = state.media.settings.has_media();
    Json(json!({ "needed": needed, "has_media": has_media })).into_response()
}

pub async fn setup(Shared(state): Shared<State>, Json(asked): Json<Asked>) -> Response {
    // Pe rând cu login-ul și înscrierile, ca două pagini să nu facă două conturi.
    let _turn = state.login_turn.lock().await;
    let Some(accounts) = state.accounts() else {
        return StatusCode::INTERNAL_SERVER_ERROR.into_response();
    };
    if !accounts.list().is_ok_and(|list| list.is_empty()) {
        return (StatusCode::CONFLICT, "set-up").into_response();
    }
    // Numele și parola întâi, ca o parolă prea scurtă să nu lase setările scrise.
    if let Err(error) = check(asked.name.trim(), &asked.password) {
        return failed(error.into());
    }
    let restart = asked.folder.is_some() || asked.s3.is_some();
    if restart {
        let place = save_place(&state, asked.folder.as_deref(), asked.s3.as_ref()).await;
        if let Err(refusal) = place {
            return refusal.into_response();
        }
    }
    match make_admin(&accounts, &asked) {
        Ok(token) => {
            let set = [(SET_COOKIE, cookie::set(&token))];
            (
                StatusCode::CREATED,
                set,
                Json(json!({ "restart": restart })),
            )
                .into_response()
        }
        Err(error) => failed(error),
    }
}

/// Primul cont e mereu administrator (`accounts.rs`).
fn make_admin(accounts: &Accounts, asked: &Asked) -> anyhow::Result<String> {
    let account = accounts.add(&asked.name, &asked.password)?;
    accounts.note(&account.name, "setup", "")?;
    accounts.create_session(account.id)
}
