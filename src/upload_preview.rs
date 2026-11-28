//! `GET /api/uploads/{id}`: ce crede serverul că e filmul încărcat, pentru
//! previzualizare: titlul, anul și episodul din nume (`media_name.rs`) și cel mai
//! potrivit titlu din Cinemeta, cu poster. Editorul îl poate schimba înainte de
//! „Publică” (vezi `upload_search.rs`). Cu `ffprobe` spune și dacă browserele
//! îl vor putea reda (`probe_check.rs`).

use axum::Json;
use axum::extract::{Path, State as Shared};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use serde::Serialize;

use crate::cinemeta::{Meta, search_list};
use crate::cinemeta_pick::pick;
use crate::media_name::guess;
use crate::probe::{Codecs, probe};
use crate::probe_check::problems;
use crate::state::State;
use crate::upload_place::{find_upload, upload_folder};

#[derive(Serialize)]
pub struct Preview {
    path: String,
    size: u64,
    received: u64,
    /// `movie` sau `series`.
    kind: &'static str,
    title: String,
    year: Option<u16>,
    season: Option<u32>,
    episode: Option<u32>,
    /// Ce a găsit Cinemeta; `null` dacă nimic sau dacă nu răspunde.
    found: Option<Meta>,
    /// `null` fără `ffprobe` sau înainte să fi sosit tot fișierul.
    codecs: Option<Codecs>,
    problems: Vec<&'static str>,
}

pub async fn preview(
    Shared(state): Shared<State>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Response {
    if let Err(status) = state.editor(&headers) {
        return status.into_response();
    }
    let folder = match upload_folder(&state) {
        Ok(folder) => folder,
        Err(refused) => return refused.into_response(),
    };
    let Some(upload) = find_upload(&folder, &id) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let guessed = guess(&upload.ticket.path);
    let kind = match guessed.episode {
        Some(_) => "series",
        None => "movie",
    };
    let found = best(&state, kind, &guessed.title, guessed.year).await;
    let codecs = match upload.received() == upload.ticket.size {
        true => probe(&upload.file().display().to_string()).await,
        false => None,
    };
    let problems = match &codecs {
        Some(codecs) => problems(codecs, &upload.ticket.path),
        None => Vec::new(),
    };
    Json(Preview {
        path: upload.ticket.path.clone(),
        size: upload.ticket.size,
        received: upload.received(),
        kind,
        title: guessed.title,
        year: guessed.year,
        season: guessed.episode.map(|(season, _)| season),
        episode: guessed.episode.map(|(_, episode)| episode),
        found,
        codecs,
        problems,
    })
    .into_response()
}

/// Cinemeta căzută nu oprește previzualizarea: editorul poate căuta din nou.
async fn best(state: &State, kind: &str, title: &str, year: Option<u16>) -> Option<Meta> {
    let base = &state.media.settings.addon.cinemeta;
    if base.is_empty() || title.is_empty() {
        return None;
    }
    match search_list(&state.media.client, base, kind, title).await {
        Ok(metas) => pick(&metas, title, year),
        Err(error) => {
            eprintln!("noctura-server: Cinemeta nu răspunde: {error:#}");
            None
        }
    }
}
