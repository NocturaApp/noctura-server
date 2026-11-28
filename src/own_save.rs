//! `POST /api/shelf/progress`: playerul din pagină spune la ~10 secunde unde a
//! ajuns într-un film al serverului (`own_progress.rs`).

use axum::Json;
use axum::extract::State as Shared;
use axum::http::{HeaderMap, StatusCode};
use serde::Deserialize;

use crate::own_progress::Spot;
use crate::state::State;

#[derive(Deserialize)]
pub struct Position {
    id: String,
    position: f64,
    duration: f64,
}

pub async fn save_progress(
    Shared(state): Shared<State>,
    headers: HeaderMap,
    Json(position): Json<Position>,
) -> StatusCode {
    let (Some(account), Some(accounts)) = (state.user(&headers), state.accounts()) else {
        return StatusCode::UNAUTHORIZED;
    };
    let finite = position.position.is_finite() && position.duration.is_finite();
    if !finite
        || state
            .catalog_for(Some(&account))
            .file(&position.id)
            .is_none()
    {
        return StatusCode::NOT_FOUND;
    }
    let spot = Spot {
        position: position.position,
        duration: position.duration,
    };
    match accounts.save_spot(account.id, &position.id, spot) {
        Ok(()) => StatusCode::NO_CONTENT,
        Err(error) => {
            eprintln!("noctura-server: nu pot salva poziția: {error:#}");
            StatusCode::INTERNAL_SERVER_ERROR
        }
    }
}
