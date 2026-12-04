//! `GET /api/sync?since=N` și `POST /api/sync`: dispozitivele Noctura legate de
//! server își trimit și își iau schimbările (profilurile, unde ai rămas, Lista mea,
//! gusturile), păstrate de `sync_store.rs`. Aplicația trimite cheia primită la
//! legarea cu cod (`devices.rs`) ca `Authorization: Bearer …`. Ca restul `/api`,
//! răspunde doar în casă și pe Tailscale.

use std::time::{SystemTime, UNIX_EPOCH};

use axum::Json;
use axum::extract::{Query, State as Shared};
use axum::http::header::AUTHORIZATION;
use axum::http::{HeaderMap, StatusCode};
use serde::Deserialize;

use crate::accounts::Accounts;
use crate::state::State;
use crate::sync_store::{SyncItem, SyncPage};

/// Felurile de date pe care le știe aplicația; altceva e refuzat, ca serverul să nu
/// devină un loc în care se poate pune orice.
const KINDS: [&str; 4] = ["profile", "progress", "list", "taste"];
/// Limite pentru o singură cerere, ca o aplicație stricată să nu umple discul.
const MAX_ITEMS: usize = 1000;
const MAX_KEY: usize = 512;
const MAX_BODY: usize = 64 * 1024;
const PAGE: usize = 500;

#[derive(Deserialize)]
pub struct Since {
    #[serde(default)]
    since: i64,
}

#[derive(Deserialize)]
pub struct Changes {
    items: Vec<SyncItem>,
}

pub async fn sync_get(
    Shared(state): Shared<State>,
    headers: HeaderMap,
    Query(since): Query<Since>,
) -> Result<Json<SyncPage>, StatusCode> {
    let accounts = state.accounts().ok_or(StatusCode::INTERNAL_SERVER_ERROR)?;
    if !linked(&accounts, &headers) {
        return Err(StatusCode::UNAUTHORIZED);
    }
    match accounts.sync_since(since.since, PAGE) {
        Ok(page) => Ok(Json(page)),
        Err(error) => {
            eprintln!("noctura-server: nu pot citi sincronizarea: {error:#}");
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}

pub async fn sync_post(
    Shared(state): Shared<State>,
    headers: HeaderMap,
    Json(changes): Json<Changes>,
) -> StatusCode {
    let Some(accounts) = state.accounts() else {
        return StatusCode::INTERNAL_SERVER_ERROR;
    };
    if !linked(&accounts, &headers) {
        return StatusCode::UNAUTHORIZED;
    }
    if !acceptable(&changes.items) {
        return StatusCode::BAD_REQUEST;
    }
    match accounts.sync_put(&changes.items, now_ms()) {
        Ok(_) => StatusCode::NO_CONTENT,
        Err(error) => {
            eprintln!("noctura-server: nu pot salva sincronizarea: {error:#}");
            StatusCode::INTERNAL_SERVER_ERROR
        }
    }
}

/// Cererea vine de la un dispozitiv legat, cu cheia lui ca Bearer.
fn linked(accounts: &Accounts, headers: &HeaderMap) -> bool {
    let Some(token) = bearer(headers) else {
        return false;
    };
    matches!(accounts.device_of(token), Ok(Some(_)))
}

fn bearer(headers: &HeaderMap) -> Option<&str> {
    let value = headers.get(AUTHORIZATION)?.to_str().ok()?;
    value.strip_prefix("Bearer ")
}

pub fn acceptable(items: &[SyncItem]) -> bool {
    if items.len() > MAX_ITEMS {
        return false;
    }
    for item in items {
        let known = KINDS.contains(&item.kind.as_str());
        let short = !item.key.is_empty() && item.key.len() <= MAX_KEY;
        if !known || !short || item.body.to_string().len() > MAX_BODY {
            return false;
        }
    }
    true
}

pub fn now_ms() -> i64 {
    match SystemTime::now().duration_since(UNIX_EPOCH) {
        Ok(time) => time.as_millis() as i64,
        Err(_) => 0,
    }
}
