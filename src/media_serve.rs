//! Octeții unui fișier al serverului, la fel pentru Stremio (`addon_stream.rs`) și
//! pentru pagina web (`own_play.rs`). De pe disc vine cu salt oriunde (`Range`),
//! la fel un film din S3 care e deja în cache-ul local (`s3_cache.rs`). Altfel, din
//! S3, în modul public trimite mai departe (307) la o adresă pre-semnată; în modul
//! privat octeții trec prin server (`s3_relay.rs`), deci nicio adresă S3 nu ajunge
//! la client.

use axum::body::Body;
use axum::extract::Request;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Redirect, Response};
use tower::ServiceExt;
use tower_http::services::ServeFile;

use crate::media_scan::{Found, Place};
use crate::s3_cache::cached;
use crate::s3_relay::relay;
use crate::settings::Mode;
use crate::state::State;

pub async fn serve(state: &State, found: &Found, request: Request) -> Response {
    let path = match &found.place {
        Place::Disk(path) => path.clone(),
        Place::S3(key) => match cached(&state.config.s3_cache(), found) {
            Some(path) => path,
            None => return from_s3(state, key, request).await,
        },
    };
    match ServeFile::new(path).oneshot(request).await {
        Ok(response) => response.map(Body::new),
        Err(never) => match never {},
    }
}

async fn from_s3(state: &State, key: &str, request: Request) -> Response {
    let Some(s3) = &state.media.s3 else {
        return StatusCode::NOT_FOUND.into_response();
    };
    match state.media.settings.addon.mode {
        Mode::Public => Redirect::temporary(&s3.play_url(key)).into_response(),
        Mode::Private => relay(&state.media.client, s3, key, request.headers()).await,
    }
}
