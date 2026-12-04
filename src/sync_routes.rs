//! `GET /api/sync?since=N` și `POST /api/sync`: aplicațiile Noctura ale unui cont își
//! trimit și își iau schimbările (unde ai rămas, Lista mea, gusturile), păstrate de
//! `sync_store.rs`. Aplicația se loghează prin `/addon/login` și trimite sesiunea ca
//! `Authorization: Bearer …`; merge și cu cookie-ul paginii. Fiecare cont își vede
//! doar schimbările lui. Ca restul `/api`, răspunde doar în casă și pe Tailscale.

use std::time::{SystemTime, UNIX_EPOCH};

use axum::Json;
use axum::extract::{Query, State as Shared};
use axum::http::{HeaderMap, StatusCode};
use serde::Deserialize;

use crate::accounts::Account;
use crate::addon_access::viewer;
use crate::state::State;
use crate::sync_store::{SyncItem, SyncPage};

/// Felurile de date pe care le știe aplicația; altceva e refuzat, ca serverul să nu
/// devină un loc în care se poate pune orice.
const KINDS: [&str; 3] = ["progress", "list", "taste"];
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
    let account = who(&state, &headers).ok_or(StatusCode::UNAUTHORIZED)?;
    let accounts = state.accounts().ok_or(StatusCode::INTERNAL_SERVER_ERROR)?;
    match accounts.sync_since(account.id, since.since, PAGE) {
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
    let Some(account) = who(&state, &headers) else {
        return StatusCode::UNAUTHORIZED;
    };
    if !acceptable(&changes.items) {
        return StatusCode::BAD_REQUEST;
    }
    let Some(accounts) = state.accounts() else {
        return StatusCode::INTERNAL_SERVER_ERROR;
    };
    match accounts.sync_put(account.id, &changes.items, now_ms()) {
        Ok(_) => StatusCode::NO_CONTENT,
        Err(error) => {
            eprintln!("noctura-server: nu pot salva sincronizarea: {error:#}");
            StatusCode::INTERNAL_SERVER_ERROR
        }
    }
}

/// Aplicația vine cu sesiunea ca Bearer; pagina web, cu cookie.
fn who(state: &State, headers: &HeaderMap) -> Option<Account> {
    match viewer(state, None, headers) {
        Some(account) => Some(account),
        None => state.user(headers),
    }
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

fn now_ms() -> i64 {
    match SystemTime::now().duration_since(UNIX_EPOCH) {
        Ok(time) => time.as_millis() as i64,
        Err(_) => 0,
    }
}
