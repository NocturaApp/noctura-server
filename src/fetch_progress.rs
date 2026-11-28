//! `GET /api/uploads/{id}/progress`: cât a sosit dintr-un film adus de server
//! (`fetch_start.rs`) și dacă s-a oprit. Fără Cinemeta, ca pagina să poată
//! întreba des. Doar editorii.

use axum::Json;
use axum::extract::{Path, State as Shared};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use serde_json::json;

use crate::state::State;
use crate::upload_place::{find_upload, upload_folder};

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
