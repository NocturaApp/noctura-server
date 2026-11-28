//! Variantele de redare și fișierul filmului. Fiecare variantă e o adresă a
//! serverului (`/addon/file/{id}` sau `/addon/{cheie}/file/{id}`), verificată ca
//! orice altă cerere (`addon_access.rs`). Un fișier de pe disc vine cu salt oriunde
//! (`Range`). Unul din S3, în modul public, trimite mai departe (307) la o adresă
//! pre-semnată; în modul privat octeții trec prin server (`s3_relay.rs`), deci
//! nicio adresă S3 nu ajunge la client.

use axum::Json;
use axum::body::Body;
use axum::extract::{Path, Request, State as Shared};
use axum::http::header::HOST;
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Redirect, Response};
use tower::ServiceExt;
use tower_http::services::ServeFile;

use crate::addon_access::access;
use crate::addon_json::{Hints, Stream, Streams};
use crate::addon_routes::{Wanted, json_name};
use crate::media_scan::{Found, Place};
use crate::s3_relay::relay;
use crate::settings::Mode;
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
    let catalog = state.media.shelf.get();
    let base = format!("{}{}/file", public_base(&headers), entry.prefix());
    let mut streams = Vec::new();
    for found in catalog.files_for(&wanted.kind, id) {
        streams.push(one_stream(found, &base));
    }
    Json(Streams { streams }).into_response()
}

fn one_stream(found: &Found, base: &str) -> Stream {
    let filename = match found.path.rsplit_once('/') {
        Some((_, name)) => name.to_string(),
        None => found.path.clone(),
    };
    let folder = found.path.rsplit_once('/').map(|(folder, _)| folder);
    let gb = found.size as f64 / 1e9;
    Stream {
        name: "Noctura",
        title: format!("{filename}\n{gb:.1} GB"),
        url: format!("{base}/{}", found.id),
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
    let catalog = state.media.shelf.get();
    let Some(found) = catalog.file(&wanted.id) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let (Place::S3(key), Some(s3)) = (&found.place, &state.media.s3) else {
        return match &found.place {
            Place::Disk(path) => match ServeFile::new(path).oneshot(request).await {
                Ok(response) => response.map(Body::new),
                Err(never) => match never {},
            },
            Place::S3(_) => StatusCode::NOT_FOUND.into_response(),
        };
    };
    match state.media.settings.addon.mode {
        Mode::Public => Redirect::temporary(&s3.play_url(key)).into_response(),
        Mode::Private => relay(&state.media.client, s3, key, request.headers()).await,
    }
}
