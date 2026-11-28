//! `DELETE /api/media/{id}`: un editor șterge un fișier de pe discul serverului.
//! Folderele rămase goale pleacă și ele, până la folderul serverului. Bucketul S3
//! e deocamdată doar de citit: acolo nu ștergem nimic.

use std::path::Path as FilePath;

use axum::extract::{Path, State as Shared};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};

use crate::media_scan::Place;
use crate::state::State;

pub async fn delete_file(
    Shared(state): Shared<State>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Response {
    let account = match state.editor(&headers) {
        Ok(account) => account,
        Err(status) => return status.into_response(),
    };
    let catalog = state.media.shelf.get();
    let Some(found) = catalog.file(&id) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let (Place::Disk(file), Some(folder)) = (&found.place, &state.media.settings.folder) else {
        return (StatusCode::CONFLICT, "s3-read-only").into_response();
    };
    if let Err(error) = remove(folder, file) {
        eprintln!("noctura-server: nu pot șterge {}: {error}", file.display());
        return StatusCode::INTERNAL_SERVER_ERROR.into_response();
    }
    state.note(&account, "delete", &found.path);
    state.media.shelf.wake();
    StatusCode::NO_CONTENT.into_response()
}

/// `remove_dir` nu șterge un folder cu ceva în el (subtitrări, poze), deci acelea rămân.
fn remove(folder: &FilePath, file: &FilePath) -> std::io::Result<()> {
    std::fs::remove_file(file)?;
    let mut parent = file.parent();
    while let Some(dir) = parent {
        if dir == folder || !dir.starts_with(folder) || std::fs::remove_dir(dir).is_err() {
            break;
        }
        parent = dir.parent();
    }
    Ok(())
}
