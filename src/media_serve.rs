//! Octeții unui fișier al serverului, la fel pentru Stremio (`addon_stream.rs`) și
//! pentru pagina web (`own_play.rs`). De pe disc vine cu salt oriunde (`Range`).
//! Din S3, în modul public, trimite mai departe (307) la o adresă pre-semnată; în
//! modul privat octeții trec prin server (`s3_relay.rs`), deci nicio adresă S3 nu
//! ajunge la client.

use axum::body::Body;
use axum::extract::Request;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Redirect, Response};
use tower::ServiceExt;
use tower_http::services::ServeFile;

use crate::media_scan::{Found, Place};
use crate::s3_relay::relay;
use crate::settings::Mode;
use crate::state::State;

pub async fn serve(state: &State, found: &Found, request: Request) -> Response {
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
