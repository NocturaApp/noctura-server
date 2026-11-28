//! `GET /api/space`: cât ocupă serverul și cât loc mai e, pentru pagina „Conturi”
//! (doar administratori): filmele din folder și din S3 (din catalog), pozele
//! albumelor, filmele aduse în cache din S3 și locul liber pe discul folderului.

use std::path::Path;

use axum::Json;
use axum::extract::State as Shared;
use axum::http::HeaderMap;
use axum::response::{IntoResponse, Response};
use serde::Serialize;

use crate::media_scan::Place;
use crate::state::State;

#[derive(Serialize, Default)]
pub struct Space {
    disk_films: u64,
    s3_films: u64,
    photos: u64,
    /// `None` fără folder de filme.
    free: Option<u64>,
}

pub async fn space(Shared(state): Shared<State>, headers: HeaderMap) -> Response {
    if let Err(status) = state.admin(&headers) {
        return status.into_response();
    }
    let mut space = Space::default();
    for found in &state.media.shelf.get().files {
        match found.place {
            Place::Disk(_) => space.disk_films += found.size,
            Place::S3(_) => space.s3_films += found.size,
        }
    }
    let photos = state.config.photos();
    let folder = state.media.settings.folder.clone();
    // Parcurgerea folderelor poate dura; nu pe firele serverului.
    let measured = tokio::task::spawn_blocking(move || {
        let free = folder.and_then(|folder| fs4::available_space(&folder).ok());
        (size_of(&photos), free)
    })
    .await;
    if let Ok((photos, free)) = measured {
        space.photos = photos;
        space.free = free;
    }
    Json(space).into_response()
}

/// Mărimea tuturor fișierelor din folder, cu subfoldere; 0 dacă lipsește.
pub fn size_of(folder: &Path) -> u64 {
    let Ok(entries) = std::fs::read_dir(folder) else {
        return 0;
    };
    let mut total = 0;
    for entry in entries.flatten() {
        let Ok(meta) = entry.metadata() else {
            continue;
        };
        total += match meta.is_dir() {
            true => size_of(&entry.path()),
            false => meta.len(),
        };
    }
    total
}
