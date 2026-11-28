//! `GET /api/shelf`: filmele și serialele serverului (din folder și din S3), pentru
//! pagina web, pentru orice cont logat. Titlurile cu același id (de pildă „Sintel”
//! și „Sintel 2010”) apar o dată, cu toate fișierele lor; episoadele, în ordine.

use axum::Json;
use axum::extract::State as Shared;
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use serde::Serialize;

use crate::catalog::{Catalog, Shown};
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
}

pub async fn shelf(Shared(state): Shared<State>, headers: HeaderMap) -> Response {
    if state.user(&headers).is_none() {
        return StatusCode::UNAUTHORIZED.into_response();
    }
    Json(titles(&state.media.shelf.get())).into_response()
}

pub fn titles(catalog: &Catalog) -> Vec<Title> {
    let mut titles: Vec<Title> = Vec::new();
    for shown in &catalog.titles {
        let files = files_of(catalog, shown);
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

fn files_of(catalog: &Catalog, shown: &Shown) -> Vec<File> {
    let mut files = Vec::new();
    for entry in &shown.entries {
        let found = &catalog.files[entry.file];
        let name = match found.path.rsplit_once('/') {
            Some((_, name)) => name,
            None => &found.path,
        };
        files.push(File {
            id: found.id.clone(),
            name: name.to_string(),
            season: entry.episode.map(|(season, _)| season),
            episode: entry.episode.map(|(_, episode)| episode),
            size: found.size,
        });
    }
    files
}
