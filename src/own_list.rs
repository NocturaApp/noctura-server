//! `GET /api/shelf`: filmele și serialele serverului (din folder și din S3), pentru
//! pagina web, pentru orice cont logat. Titlurile cu același id (de pildă „Sintel”
//! și „Sintel 2010”) apar o dată, cu toate fișierele lor; episoadele, în ordine.
//! Fiecare fișier vine cu „unde ai rămas” al contului (`own_progress.rs`), iar
//! fiecare titlu cu biblioteca și vârsta lui (`title_rules.rs`). Contul vede doar
//! ce are voie (`sight.rs`).

use axum::Json;
use axum::extract::State as Shared;
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};

use crate::own_list_build::{add_magnets, titles};
use crate::state::State;

pub async fn shelf(Shared(state): Shared<State>, headers: HeaderMap) -> Response {
    let (Some(account), Some(accounts)) = (state.user(&headers), state.accounts()) else {
        return StatusCode::UNAUTHORIZED.into_response();
    };
    let catalog = state.catalog_for(Some(&account));
    match accounts
        .spots(account.id)
        .and_then(|s| Ok((s, accounts.title_rules()?)))
    {
        Ok((spots, rules)) => {
            let mut titles = titles(&catalog, &spots, &rules);
            add_magnets(&state, &mut titles);
            Json(titles).into_response()
        }
        Err(error) => {
            eprintln!("noctura-server: nu pot citi pozițiile: {error:#}");
            StatusCode::INTERNAL_SERVER_ERROR.into_response()
        }
    }
}
