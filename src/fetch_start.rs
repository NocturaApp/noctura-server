//! `POST /api/uploads/fetch {source}`: un magnet, un link `.torrent` sau un link
//! direct în loc de fișiere trase în pagină (`fetch_source.rs`). Serverul îl aduce
//! în fundal într-o încărcare obișnuită și răspunde imediat cu id-ul ei; pagina
//! întreabă apoi cât a sosit (`fetch_progress.rs`). Un pachet de sezon devine
//! câte o încărcare pe episod (`fetch_pack.rs`). Doar editorii.

use axum::Json;
use axum::extract::State as Shared;
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use serde::Deserialize;
use serde_json::json;

use crate::fetch_copy::copy;
use crate::fetch_pack::{episodes, start_pack};
use crate::fetch_source::{is_torrent, open_source};
use crate::state::State;
use crate::upload_names::clean_path;
use crate::upload_place::{upload_dir, upload_folder};
use crate::upload_start::new_upload;

#[derive(Deserialize)]
pub struct Wanted {
    source: String,
}

pub async fn start_fetch(
    Shared(state): Shared<State>,
    headers: HeaderMap,
    Json(wanted): Json<Wanted>,
) -> Response {
    let account = match state.editor(&headers) {
        Ok(account) => account,
        Err(status) => return status.into_response(),
    };
    let folder = match upload_folder(&state) {
        Ok(folder) => folder,
        Err(refused) => return refused.into_response(),
    };
    let source = wanted.source.trim();
    if is_torrent(source)
        && let Some(episodes) = episodes(&state, source).await
    {
        return start_pack(&state, &account, &folder, source, episodes);
    }
    let fetched = match open_source(&state, source).await {
        Ok(fetched) => fetched,
        Err(refused) => return refused.into_response(),
    };
    // Peste cotă sau nu e un film: torrentul deschis degeaba se eliberează.
    let mut refused = match state
        .accounts()
        .map(|a| a.check_quota(account.id, fetched.size))
    {
        Some(Err(refused)) => Some(refused),
        _ => None,
    };
    let path = clean_path(&fetched.name).unwrap_or_default();
    if path.is_empty() {
        refused = Some((StatusCode::UNPROCESSABLE_ENTITY, "not-video"));
    }
    if let Some(refused) = refused {
        if let Some(info_hash) = fetched.torrent {
            crate::ask::release(&state.asks, info_hash);
        }
        return refused.into_response();
    }
    let id = match new_upload(&folder, path.clone(), fetched.size) {
        Ok(id) => id,
        Err(error) => {
            eprintln!("noctura-server: nu pot începe descărcarea: {error}");
            return StatusCode::INTERNAL_SERVER_ERROR.into_response();
        }
    };
    let size = fetched.size;
    tokio::spawn(copy(fetched, upload_dir(&folder, &id), state.asks.clone()));
    let started = json!({ "id": id, "path": path, "size": size });
    Json(json!({ "uploads": [started] })).into_response()
}
