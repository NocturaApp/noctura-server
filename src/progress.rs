//! `POST /api/progress`: playerul din pagină spune la ~10 secunde unde a ajuns.
//! Poziția intră în biblioteca contului, cu titlul copiat din biblioteca aplicației,
//! deci istoricul fiecăruia rămâne al lui.

use axum::Json;
use axum::extract::State as Shared;
use axum::http::{HeaderMap, StatusCode};
use noctura_library::Library;
use serde::Deserialize;

use crate::state::State;
use crate::user_library;

#[derive(Deserialize)]
pub struct Position {
    hash: String,
    index: i64,
    position: f64,
    duration: f64,
}

pub async fn progress(
    Shared(state): Shared<State>,
    headers: HeaderMap,
    Json(position): Json<Position>,
) -> StatusCode {
    let Some(account) = state.user(&headers) else {
        return StatusCode::UNAUTHORIZED;
    };
    // Cât timp cineva se uită, filmul nu e „uitat” (vezi `live.rs`).
    state
        .live
        .url(&format!("{}/{}", position.hash, position.index));
    match save(&state, account.id, &position) {
        Ok(true) => StatusCode::NO_CONTENT,
        Ok(false) => StatusCode::NOT_FOUND,
        Err(error) => {
            eprintln!("noctura-server: nu pot salva poziția: {error:#}");
            StatusCode::INTERNAL_SERVER_ERROR
        }
    }
}

/// `false` dacă biblioteca aplicației nu știe fișierul.
fn save(state: &State, account_id: i64, position: &Position) -> anyhow::Result<bool> {
    let main = Library::open(&state.config.library())?;
    let Some(known) = main.find_file(&position.hash, position.index)? else {
        return Ok(false);
    };
    if !position.position.is_finite() || !position.duration.is_finite() {
        return Ok(false);
    }
    let mine = user_library::open(&state.config, account_id)?;
    let file_id = mine.watch(&known.title, &known.file)?;
    mine.save_position(file_id, position.position, position.duration)?;
    Ok(true)
}
