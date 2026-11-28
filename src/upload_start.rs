//! `POST /api/uploads` începe o încărcare: pagina spune calea și mărimea
//! filmului și primește un id. `DELETE /api/uploads/{id}` o renunță. Doar
//! editorii și administratorii.

use axum::Json;
use axum::extract::{Path, State as Shared};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use serde::Deserialize;
use serde_json::json;

use crate::password::new_token;
use crate::state::State;
use crate::upload_names::clean_path;
use crate::upload_place::{Ticket, find_upload, forget_old, upload_dir, upload_folder};

#[derive(Deserialize)]
pub struct Wanted {
    path: String,
    size: u64,
}

pub async fn start_upload(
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
    let Some(path) = clean_path(&wanted.path).filter(|_| wanted.size > 0) else {
        return (StatusCode::UNPROCESSABLE_ENTITY, "not-video").into_response();
    };
    if let Some(Err(refused)) = state
        .accounts()
        .map(|a| a.check_quota(account.id, wanted.size))
    {
        return refused.into_response();
    }
    match new_upload(&folder, path, wanted.size) {
        Ok(id) => Json(json!({ "id": id })).into_response(),
        Err(error) => {
            eprintln!("noctura-server: nu pot începe încărcarea: {error}");
            StatusCode::INTERNAL_SERVER_ERROR.into_response()
        }
    }
}

/// Folderul unei încărcări noi, cu `ticket.json` și un `file` gol; și pentru
/// filmele aduse de server dintr-un magnet sau link (`fetch_start.rs`).
pub fn new_upload(folder: &std::path::Path, path: String, size: u64) -> std::io::Result<String> {
    forget_old(folder);
    let id = new_token();
    let dir = upload_dir(folder, &id);
    let ticket = Ticket { path, size };
    std::fs::create_dir_all(&dir)?;
    std::fs::write(dir.join("ticket.json"), json!(ticket).to_string())?;
    std::fs::write(dir.join("file"), b"")?;
    Ok(id)
}

pub async fn cancel_upload(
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
    if let Some(upload) = find_upload(&folder, &id) {
        let _ = std::fs::remove_dir_all(&upload.dir);
    }
    StatusCode::NO_CONTENT.into_response()
}
