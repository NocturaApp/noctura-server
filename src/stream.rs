//! `GET /stream/{infohash}/{index}`: filmul, cu salt oriunde (HTTP Range). Doar
//! pentru un cont logat și doar fișiere din bibliotecă. Dacă motorul a fost
//! repornit între timp, adresa veche nu mai merge: o uităm și deschidem din nou.

use axum::extract::{Path, Query, State as Shared};
use axum::http::header::RANGE;
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use serde::Deserialize;

use crate::ask;
use crate::forward::forward;
use crate::open_film::{Film, open_film};
use crate::reader::Reader;
use crate::state::State;

#[derive(Deserialize)]
pub struct Key {
    t: Option<String>,
}

pub async fn stream(
    Shared(state): Shared<State>,
    Path((info_hash, file_index)): Path<(String, i64)>,
    Query(key): Query<Key>,
    headers: HeaderMap,
) -> Response {
    if state.player(&headers, key.t.as_deref()).is_none() {
        return StatusCode::UNAUTHORIZED.into_response();
    }
    let name = format!("{info_hash}/{file_index}");
    let range = headers.get(RANGE);
    for _ in 0..2 {
        let url = match open_film(&state, &info_hash, file_index).await {
            Ok(Film::Ready(url)) => url,
            Ok(Film::Unknown) => return StatusCode::NOT_FOUND.into_response(),
            Err(error) => return unavailable(&error),
        };
        let reader = Reader::new(&state.live, &name);
        match forward(&state.local, &url, range, reader).await {
            Ok(response) => return response,
            Err(error) => {
                eprintln!("noctura-server: {name} nu răspunde ({error:#}); îl deschid din nou");
                if let Some(hash) = state.live.forget(&name) {
                    ask::release(&state.asks, hash);
                }
            }
        }
    }
    StatusCode::BAD_GATEWAY.into_response()
}

/// Motorul n-a putut deschide filmul (kill switch, disc plin, fără peers).
fn unavailable(error: &anyhow::Error) -> Response {
    eprintln!("noctura-server: nu pot deschide filmul: {error:#}");
    (StatusCode::SERVICE_UNAVAILABLE, format!("{error:#}")).into_response()
}
