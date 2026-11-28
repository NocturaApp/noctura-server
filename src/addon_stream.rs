//! Variantele de redare și fișierul filmului. Fiecare variantă e o adresă HTTP a
//! serverului (`/addon/{cheie}/file/{id}`), care merge cât timp merge cheia: un
//! fișier de pe disc vine cu salt oriunde (`Range`), iar unul din S3 trimite mai
//! departe, cu 307, la o adresă pre-semnată nouă la fiecare cerere.

use axum::Json;
use axum::body::Body;
use axum::extract::{Path, Request, State as Shared};
use axum::http::header::HOST;
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Redirect, Response};
use tower::ServiceExt;
use tower_http::services::ServeFile;

use crate::addon_json::{Hints, Stream, Streams};
use crate::addon_routes::json_name;
use crate::media_scan::{Found, Place};
use crate::state::State;

pub async fn stream(
    Shared(state): Shared<State>,
    Path((token, kind, file)): Path<(String, String, String)>,
    headers: HeaderMap,
) -> Response {
    if state.addon_user(&token).is_none() {
        return StatusCode::UNAUTHORIZED.into_response();
    }
    let Some(id) = json_name(&file) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let catalog = state.media.shelf.get();
    let base = format!("{}/addon/{token}/file", public_base(&headers));
    let mut streams = Vec::new();
    for found in catalog.files_for(&kind, id) {
        streams.push(one_stream(found, &base));
    }
    Json(Streams { streams }).into_response()
}

fn one_stream(found: &Found, base: &str) -> Stream {
    let filename = found
        .path
        .rsplit('/')
        .next()
        .unwrap_or(&found.path)
        .to_string();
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
    Path((token, id)): Path<(String, String)>,
    request: Request,
) -> Response {
    if state.addon_user(&token).is_none() {
        return StatusCode::UNAUTHORIZED.into_response();
    }
    let catalog = state.media.shelf.get();
    let Some(found) = catalog.file(&id) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    match (&found.place, &state.media.s3) {
        (Place::Disk(path), _) => match ServeFile::new(path).oneshot(request).await {
            Ok(response) => response.map(Body::new),
            Err(never) => match never {},
        },
        (Place::S3(key), Some(s3)) => Redirect::temporary(&s3.play_url(key)).into_response(),
        (Place::S3(_), None) => StatusCode::NOT_FOUND.into_response(),
    }
}
