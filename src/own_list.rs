//! `GET /api/shelf`: filmele și serialele serverului (din folder și din S3), pentru
//! pagina web, pentru orice cont logat. Titlurile cu același id (de pildă „Sintel”
//! și „Sintel 2010”) apar o dată, cu toate fișierele lor; episoadele, în ordine.
//! Fiecare fișier vine cu „unde ai rămas” al contului (`own_progress.rs`), iar
//! fiecare titlu cu biblioteca și vârsta lui (`title_rules.rs`). Contul vede doar
//! ce are voie (`sight.rs`).

use std::collections::HashMap;

use axum::Json;
use axum::extract::State as Shared;
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use serde::Serialize;

use crate::catalog::{Catalog, Shown};
use crate::own_progress::Spot;
use crate::state::State;
use crate::title_rules::{Rule, top_folder};

type Rules = HashMap<String, Rule>;

#[derive(Serialize)]
pub struct Title {
    id: String,
    kind: &'static str,
    name: String,
    year: Option<u16>,
    poster: String,
    library: Option<i64>,
    age: Option<u8>,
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
    /// Linkul magnet, doar dacă serverul seed-ează filmul (`seed_keep.rs`).
    magnet: Option<String>,
}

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

fn titles(catalog: &Catalog, spots: &HashMap<String, Spot>, rules: &Rules) -> Vec<Title> {
    let mut titles: Vec<Title> = Vec::new();
    for shown in &catalog.titles {
        let files = files_of(catalog, shown, spots);
        match titles
            .iter_mut()
            .find(|t| t.kind == shown.kind && t.id == shown.id)
        {
            Some(title) => title.files.extend(files),
            None => titles.push(title_of(catalog, shown, files, rules)),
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

/// Regula titlului e a folderului primului lui fișier.
fn title_of(catalog: &Catalog, shown: &Shown, files: Vec<File>, rules: &Rules) -> Title {
    let path = &catalog.files[shown.entries[0].file].path;
    let rule = rules.get(top_folder(path)).copied().unwrap_or_default();
    Title {
        id: shown.id.clone(),
        kind: shown.kind,
        name: shown.name.clone(),
        year: shown.year,
        poster: shown.poster.clone(),
        library: rule.library,
        age: rule.age,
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
            magnet: None,
        });
    }
    files
}

fn add_magnets(state: &State, titles: &mut [Title]) {
    for title in titles {
        for file in &mut title.files {
            file.magnet = state.seeds.get(&file.id).map(|seeded| seeded.magnet);
        }
    }
}
