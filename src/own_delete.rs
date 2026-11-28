//! `DELETE /api/media/{id}`: un editor șterge un fișier de pe discul serverului.
//! Folderele rămase goale pleacă și ele, până la folderul serverului. Un fișier
//! din bucketul S3 se șterge din bucket (`s3_write.rs`).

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
    let catalog = state.catalog_for(Some(&account));
    let Some(found) = catalog.file(&id) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let removed = match (&found.place, &state.media.settings.folder, &state.media.s3) {
        (Place::Disk(file), Some(folder), _) => remove(folder, file).map_err(anyhow::Error::from),
        (Place::S3(key), _, Some(s3)) => s3.delete(&state.media.client, key).await,
        _ => return StatusCode::NOT_FOUND.into_response(),
    };
    if let Err(error) = removed {
        eprintln!("noctura-server: nu pot șterge {}: {error:#}", found.path);
        return StatusCode::INTERNAL_SERVER_ERROR.into_response();
    }
    state.note(&account, "delete", &found.path);
    if let Some(accounts) = state.accounts() {
        let _ = accounts.disown(&found.path);
    }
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
