//! `GET /api/shelf`: filmele și serialele serverului (din folder și din S3), pentru
//! pagina web, pentru orice cont logat. Titlurile cu același id (de pildă „Sintel”
//! și „Sintel 2010”) apar o dată, cu toate fișierele lor; episoadele, în ordine.
//! Fiecare fișier vine cu „unde ai rămas” al contului (`own_progress.rs`).

use std::collections::HashMap;

use axum::Json;
use axum::extract::State as Shared;
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use serde::Serialize;

use crate::catalog::{Catalog, Shown};
use crate::own_progress::Spot;
use crate::state::State;

#[derive(Serialize)]
pub struct Title {
    id: String,
    kind: &'static str,
    name: String,
    year: Option<u16>,
    poster: String,
    files: Vec<File>,
}

#[derive(Serialize)]
pub struct File {
    id: String,
    name: String,
    season: Option<u32>,
    episode: Option<u32>,
    size: u64,
    /// Secunde; 0 dacă contul nu l-a pornit.
    position: f64,
    duration: f64,
    finished: bool,
}

pub async fn shelf(Shared(state): Shared<State>, headers: HeaderMap) -> Response {
    let (Some(account), Some(accounts)) = (state.user(&headers), state.accounts()) else {
        return StatusCode::UNAUTHORIZED.into_response();
    };
    match accounts.spots(account.id) {
        Ok(spots) => Json(titles(&state.media.shelf.get(), &spots)).into_response(),
        Err(error) => {
            eprintln!("noctura-server: nu pot citi pozițiile: {error:#}");
            StatusCode::INTERNAL_SERVER_ERROR.into_response()
        }
    }
}

fn titles(catalog: &Catalog, spots: &HashMap<String, Spot>) -> Vec<Title> {
    let mut titles: Vec<Title> = Vec::new();
    for shown in &catalog.titles {
        let files = files_of(catalog, shown, spots);
        match titles
            .iter_mut()
            .find(|t| t.kind == shown.kind && t.id == shown.id)
        {
            Some(title) => title.files.extend(files),
            None => titles.push(title_of(shown, files)),
        }
    }
    for title in &mut titles {
        title
            .files
            .sort_by_key(|f| (f.season, f.episode, f.name.to_lowercase()));
    }
    titles.sort_by_key(|title| title.name.to_lowercase());
    titles
}

fn title_of(shown: &Shown, files: Vec<File>) -> Title {
    Title {
        id: shown.id.clone(),
        kind: shown.kind,
        name: shown.name.clone(),
        year: shown.year,
        poster: shown.poster.clone(),
        files,
    }
}

fn files_of(catalog: &Catalog, shown: &Shown, spots: &HashMap<String, Spot>) -> Vec<File> {
    let mut files = Vec::new();
    for entry in &shown.entries {
        let found = &catalog.files[entry.file];
        let name = match found.path.rsplit_once('/') {
            Some((_, name)) => name,
            None => &found.path,
        };
        let spot = spots.get(&found.id).copied().unwrap_or(Spot {
            position: 0.,
            duration: 0.,
        });
        files.push(File {
            id: found.id.clone(),
            name: name.to_string(),
            season: entry.episode.map(|(season, _)| season),
            episode: entry.episode.map(|(_, episode)| episode),
            size: found.size,
            position: spot.position,
            duration: spot.duration,
            finished: spot.finished(),
        });
    }
    files
}
