//! `POST /api/titles/{kind}/{id}/name {name, year}`: numele și anul scrise de mână,
//! pentru un titlu pe care Cinemeta nu-l știe (un film de familie, un concert) sau
//! îl numește altfel. Se ține minte în `matches.db`, ca o potrivire aleasă
//! (`own_rematch.rs`), cu id-ul și posterul de acum. Doar editorii.

use axum::Json;
use axum::extract::{Path, State as Shared};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use serde::Deserialize;

use crate::cinemeta::Match;
use crate::matches::Matches;
use crate::own_rematch::keys_of;
use crate::state::State;

#[derive(Deserialize)]
pub struct Named {
    name: String,
    year: Option<u16>,
}

pub async fn rename(
    Shared(state): Shared<State>,
    headers: HeaderMap,
    Path((kind, id)): Path<(String, String)>,
    Json(named): Json<Named>,
) -> Response {
    let account = match state.editor(&headers) {
        Ok(account) => account,
        Err(status) => return status.into_response(),
    };
    let name = named.name.trim();
    if name.is_empty() || name.len() > 200 {
        return (StatusCode::UNPROCESSABLE_ENTITY, "bad-name").into_response();
    }
    let catalog = state.media.shelf.get();
    let Some(shown) = catalog.titles.iter().find(|s| s.kind == kind && s.id == id) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let chosen = Match {
        imdb_id: shown.id.clone(),
        name: name.to_string(),
        poster: shown.poster.clone(),
        year: named.year,
    };
    let saved = Matches::open(&state.media.matches).and_then(|matches| {
        for (title, year) in keys_of(&state, &kind, &id) {
            matches.save(&kind, &title, year, Some(&chosen))?;
        }
        Ok(())
    });
    if let Err(error) = saved {
        eprintln!("noctura-server: nu pot ține minte numele: {error:#}");
        return StatusCode::INTERNAL_SERVER_ERROR.into_response();
    }
    state.note(&account, "rename", &format!("{id} → {name}"));
    state.media.shelf.wake();
    StatusCode::NO_CONTENT.into_response()
}
