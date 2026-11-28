//! `PUT /api/uploads/{id}?offset=N`: o bucată din film (câțiva MB), scrisă pe
//! disc pe măsură ce sosește, fără să stea toată în memorie. Bucățile vin pe rând;
//! una trimisă din nou (după o rețea căzută) o suprascrie pe cea veche.

use axum::Json;
use axum::body::Body;
use axum::extract::{Path, Query, State as Shared};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use futures::StreamExt;
use serde::Deserialize;
use serde_json::json;
use tokio::io::{AsyncSeekExt, AsyncWriteExt};

use crate::state::State;
use crate::upload_place::{Upload, find_upload, upload_folder};

/// O bucată mai mare e o greșeală a paginii (ea trimite câte 8 MB).
const PIECE_MAX: u64 = 64 * 1024 * 1024;

#[derive(Deserialize)]
pub struct At {
    offset: u64,
}

pub async fn put_piece(
    Shared(state): Shared<State>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Query(at): Query<At>,
    body: Body,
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
    // O bucată lipsă la mijloc: pagina reia de unde a rămas serverul.
    if at.offset > upload.received() {
        return (
            StatusCode::CONFLICT,
            Json(json!({ "received": upload.received() })),
        )
            .into_response();
    }
    match write(&upload, at.offset, body).await {
        Ok(Some(received)) => Json(json!({ "received": received })).into_response(),
        Ok(None) => StatusCode::PAYLOAD_TOO_LARGE.into_response(),
        Err(error) => {
            eprintln!("noctura-server: nu pot scrie bucata: {error:#}");
            StatusCode::INTERNAL_SERVER_ERROR.into_response()
        }
    }
}

/// Cât a sosit după bucata asta; `None` dacă bucata trece de mărimea anunțată.
async fn write(upload: &Upload, offset: u64, body: Body) -> anyhow::Result<Option<u64>> {
    let mut file = tokio::fs::OpenOptions::new()
        .write(true)
        .open(upload.file())
        .await?;
    file.set_len(offset).await?;
    file.seek(std::io::SeekFrom::Start(offset)).await?;
    let mut stream = body.into_data_stream();
    let mut written = 0;
    while let Some(chunk) = stream.next().await {
        let chunk = chunk?;
        written += chunk.len() as u64;
        if written > PIECE_MAX || offset + written > upload.ticket.size {
            file.set_len(offset).await?;
            return Ok(None);
        }
        file.write_all(&chunk).await?;
    }
    file.flush().await?;
    Ok(Some(offset + written))
}
