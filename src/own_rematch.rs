//! `POST /api/titles/{kind}/{id}/match`: „Nu e ăsta?” după publicare. Editorul
//! alege alt titlu din Cinemeta; îl ținem minte în `matches.db` sub cheia pe care
//! catalogul o ghicește din primul fișier al titlului (ca `shelf_match.rs`), apoi
//! catalogul se citește din nou.

use axum::Json;
use axum::extract::{Path, State as Shared};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use serde::Deserialize;

use crate::cinemeta::Meta;
use crate::cinemeta_meta::lookup;
use crate::matches::Matches;
use crate::media_name::guess;
use crate::state::State;

#[derive(Deserialize)]
pub struct Chosen {
    imdb_id: String,
}

pub async fn rematch(
    Shared(state): Shared<State>,
    headers: HeaderMap,
    Path((kind, id)): Path<(String, String)>,
    Json(chosen): Json<Chosen>,
) -> Response {
    let account = match state.editor(&headers) {
        Ok(account) => account,
        Err(status) => return status.into_response(),
    };
    let keys = keys_of(&state, &kind, &id);
    if keys.is_empty() {
        return StatusCode::NOT_FOUND.into_response();
    }
    let base = &state.media.settings.addon.cinemeta;
    let meta = match lookup(&state.media.client, base, &kind, &chosen.imdb_id).await {
        Ok(Some(meta)) => meta,
        Ok(None) => return (StatusCode::UNPROCESSABLE_ENTITY, "unknown-title").into_response(),
        Err(error) => {
            eprintln!("noctura-server: Cinemeta nu răspunde: {error:#}");
            return (StatusCode::BAD_GATEWAY, "cinemeta").into_response();
        }
    };
    if let Err(error) = save(&state, &kind, &keys, &meta) {
        eprintln!("noctura-server: nu pot ține minte potrivirea: {error:#}");
        return StatusCode::INTERNAL_SERVER_ERROR.into_response();
    }
    state.note(
        &account,
        "match",
        &format!("{id} → {} ({})", meta.name, meta.id),
    );
    state.media.shelf.wake();
    Json(meta).into_response()
}

/// Titlul și anul ghicite din primul fișier al fiecărui titlu cu id-ul ăsta.
pub fn keys_of(state: &State, kind: &str, id: &str) -> Vec<(String, Option<u16>)> {
    let catalog = state.media.shelf.get();
    let mut keys = Vec::new();
    for shown in &catalog.titles {
        if shown.kind != kind || shown.id != id {
            continue;
        }
        if let Some(entry) = shown.entries.first() {
            let guessed = guess(&catalog.files[entry.file].path);
            keys.push((guessed.title, guessed.year));
        }
    }
    keys
}

fn save(
    state: &State,
    kind: &str,
    keys: &[(String, Option<u16>)],
    meta: &Meta,
) -> anyhow::Result<()> {
    let matches = Matches::open(&state.media.matches)?;
    for (title, year) in keys {
        matches.save(kind, title, *year, Some(&meta.to_match()))?;
    }
    Ok(())
}
