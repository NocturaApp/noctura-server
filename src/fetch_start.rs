//! `POST /api/uploads/fetch {source}`: un magnet, un link `.torrent` sau un link
//! direct în loc de fișiere trase în pagină (`fetch_source.rs`). Serverul îl aduce
//! în fundal într-o încărcare obișnuită și răspunde imediat cu id-ul ei.
//! `GET /api/uploads/{id}/progress` spune cât a sosit, fără Cinemeta, ca pagina
//! să poată întreba des. Doar editorii.

use axum::Json;
use axum::extract::{Path, State as Shared};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use serde::Deserialize;
use serde_json::json;

use crate::fetch_copy::copy;
use crate::fetch_source::open_source;
use crate::state::State;
use crate::upload_names::clean_path;
use crate::upload_place::{find_upload, upload_dir, upload_folder};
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
    if let Err(status) = state.editor(&headers) {
        return status.into_response();
    }
    let folder = match upload_folder(&state) {
        Ok(folder) => folder,
        Err(refused) => return refused.into_response(),
    };
    let fetched = match open_source(&state, wanted.source.trim()).await {
        Ok(fetched) => fetched,
        Err(refused) => return refused.into_response(),
    };
    let Some(path) = clean_path(&fetched.name) else {
        if let Some(info_hash) = fetched.torrent {
            crate::ask::release(&state.asks, info_hash);
        }
        return (StatusCode::UNPROCESSABLE_ENTITY, "not-video").into_response();
    };
    let id = match new_upload(&folder, path.clone(), fetched.size) {
        Ok(id) => id,
        Err(error) => {
            eprintln!("noctura-server: nu pot începe descărcarea: {error}");
            return StatusCode::INTERNAL_SERVER_ERROR.into_response();
        }
    };
    let size = fetched.size;
    tokio::spawn(copy(fetched, upload_dir(&folder, &id), state.asks.clone()));
    Json(json!({ "id": id, "path": path, "size": size })).into_response()
}

pub async fn progress(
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
    let failed = upload.dir.join("failed").exists();
    let body =
        json!({ "received": upload.received(), "size": upload.ticket.size, "failed": failed });
    Json(body).into_response()
}
