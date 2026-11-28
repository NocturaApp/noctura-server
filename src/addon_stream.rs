//! Variantele de redare și fișierul filmului. Fiecare variantă e o adresă a
//! serverului (`/addon/file/{id}` sau `/addon/{cheie}/file/{id}`), verificată ca
//! orice altă cerere (`addon_access.rs`). Octeții vin din `media_serve.rs`. Un film
//! seed-uit are și o variantă BitTorrent (`addon_torrent.rs`).

use axum::Json;
use axum::extract::{Path, Request, State as Shared};
use axum::http::header::HOST;
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};

use crate::addon_access::{access, viewer};
use crate::addon_json::{Hints, Stream, Streams};
use crate::addon_routes::{Wanted, json_name};
use crate::addon_subtitles::subtitles_for;
use crate::addon_torrent::torrent_stream;
use crate::media_scan::Found;
use crate::media_serve::serve;
use crate::state::State;

pub async fn stream(
    Shared(state): Shared<State>,
    Path(wanted): Path<Wanted>,
    headers: HeaderMap,
) -> Response {
    let Some(entry) = access(&state, wanted.token.as_deref(), &headers) else {
        return StatusCode::UNAUTHORIZED.into_response();
    };
    let Some(id) = json_name(&wanted.file) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let catalog = state.catalog_for(viewer(&state, wanted.token.as_deref(), &headers).as_ref());
    let base = format!("{}{}", public_base(&headers), entry.prefix());
    let mut streams = Vec::new();
    for found in catalog.files_for(&wanted.kind, id) {
        streams.push(one_stream(found, &base));
        if let Some(seeded) = state.seeds.get(&found.id) {
            let trackers = &state.media.settings.seed.trackers;
            streams.push(torrent_stream(one_stream(found, &base), &seeded, trackers));
        }
    }
    Json(Streams { streams }).into_response()
}

pub(crate) fn one_stream(found: &Found, base: &str) -> Stream {
    let filename = match found.path.rsplit_once('/') {
        Some((_, name)) => name.to_string(),
        None => found.path.clone(),
    };
    let folder = found.path.rsplit_once('/').map(|(folder, _)| folder);
    let gb = found.size as f64 / 1e9;
    Stream {
        name: "Noctura",
        title: format!("{filename}\n{gb:.1} GB"),
        url: Some(format!("{base}/file/{}", found.id)),
        info_hash: None,
        file_idx: None,
        sources: Vec::new(),
        subtitles: subtitles_for(found, base),
        hints: Hints {
            not_web_ready: !filename.to_lowercase().ends_with(".mp4"),
            binge_group: format!("noctura-{}", folder.unwrap_or_default()),
            filename,
            video_size: found.size,
        },
    }
}

/// Adresa la care a ajuns cererea. În spatele unui reverse proxy cu HTTPS, proxy-ul
/// păstrează `Host` și spune protocolul în `X-Forwarded-Proto`.
fn public_base(headers: &HeaderMap) -> String {
    let header = |name: &str| headers.get(name).and_then(|value| value.to_str().ok());
    let host = header(HOST.as_str()).unwrap_or("localhost");
    let scheme = match header("x-forwarded-proto") {
        Some("https") => "https",
        _ => "http",
    };
    format!("{scheme}://{host}")
}

pub async fn file(
    Shared(state): Shared<State>,
    Path(wanted): Path<Wanted>,
    request: Request,
) -> Response {
    if access(&state, wanted.token.as_deref(), request.headers()).is_none() {
        return StatusCode::UNAUTHORIZED.into_response();
    }
    let catalog =
        state.catalog_for(viewer(&state, wanted.token.as_deref(), request.headers()).as_ref());
    let Some(found) = catalog.file(&wanted.id) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    serve(&state, found, request).await
}
