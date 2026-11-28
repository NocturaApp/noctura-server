//! `GET /api/films`: lista de filme pentru pagina web, din biblioteca aplicației,
//! cu „unde ai rămas” din biblioteca contului logat. Episoadele unui serial stau
//! împreună, sub titlul lor, ca pe Mac. Rolul contului îi spune paginii dacă să
//! arate „Adaugă”; serverul îl verifică oricum la fiecare cerere.

use axum::Json;
use axum::extract::State as Shared;
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use noctura_library::{Known, Library};
use serde::Serialize;

use crate::limits::Limits;
use crate::roles::Role;
use crate::state::State;
use crate::user_library;

#[derive(Serialize)]
pub struct Film {
    name: String,
    poster: String,
    kind: String,
    files: Vec<File>,
}

#[derive(Serialize)]
pub struct File {
    hash: String,
    index: i64,
    name: String,
    season: Option<i64>,
    episode: Option<i64>,
    /// Secunde; 0 dacă contul nu l-a pornit.
    position: f64,
    duration: f64,
    finished: bool,
}

#[derive(Serialize)]
pub struct Answer {
    user: String,
    role: Role,
    /// Ce poate face contul în pagină (partaja, descărca), ca butoanele să se vadă.
    limits: Limits,
    films: Vec<Film>,
}

pub async fn films(Shared(state): Shared<State>, headers: HeaderMap) -> Response {
    let Some(account) = state.user(&headers) else {
        return StatusCode::UNAUTHORIZED.into_response();
    };
    match list(&state, account.id) {
        Ok(films) => Json(Answer {
            user: account.name,
            role: account.role,
            limits: state
                .accounts()
                .and_then(|accounts| accounts.limits(account.id).ok())
                .unwrap_or_default(),
            films,
        })
        .into_response(),
        Err(error) => {
            eprintln!("noctura-server: nu pot citi lista de filme: {error:#}");
            StatusCode::INTERNAL_SERVER_ERROR.into_response()
        }
    }
}

fn list(state: &State, account_id: i64) -> anyhow::Result<Vec<Film>> {
    let main = Library::open(&state.config.library())?;
    let mine = user_library::open(&state.config, account_id)?;
    let mut films: Vec<Film> = Vec::new();
    let mut last_title = String::new();
    for known in main.known_files()? {
        let title = format!("{}/{}", known.title.source, known.title.source_id);
        let file = file_of(&mine, &known)?;
        match films.last_mut() {
            Some(film) if title == last_title => film.files.push(file),
            _ => films.push(film_of(known, file)),
        }
        last_title = title;
    }
    Ok(films)
}

fn file_of(mine: &Library, known: &Known) -> anyhow::Result<File> {
    let found = &known.file;
    let progress = mine.progress_of(&found.infohash, found.file_index)?;
    Ok(File {
        hash: found.infohash.clone(),
        index: found.file_index,
        name: found.file_name.clone(),
        season: found.season,
        episode: found.episode,
        position: progress.as_ref().map_or(0., |p| p.position_s),
        duration: progress.as_ref().map_or(0., |p| p.duration_s),
        finished: progress.is_some_and(|p| p.finished),
    })
}

fn film_of(known: Known, file: File) -> Film {
    Film {
        name: known.title.name,
        poster: known.title.poster,
        kind: known.title.kind,
        files: vec![file],
    }
}
