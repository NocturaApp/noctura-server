//! `GET /api/media/{id}/check`: codecurile unui film al serverului și ce nu va
//! merge în browser, pentru pagina titlului. Doar pentru editori: membrii văd
//! filmul oricum, iar `ffprobe` costă puțin la fiecare cerere.

use axum::Json;
use axum::extract::{Path, State as Shared};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use serde::Serialize;
use std::time::Duration;

use crate::media_scan::{Found, Place};
use crate::probe::{Codecs, probe};
use crate::probe_check::problems;
use crate::state::State;

#[derive(Serialize)]
pub struct Checked {
    /// `null` dacă serverul n-are `ffprobe` sau nu înțelege fișierul.
    pub codecs: Option<Codecs>,
    pub problems: Vec<&'static str>,
}

pub async fn check_file(
    Shared(state): Shared<State>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Response {
    let account = match state.editor(&headers) {
        Ok(account) => account,
        Err(status) => return status.into_response(),
    };
    let Some(found) = state.catalog_for(Some(&account)).file(&id).cloned() else {
        return StatusCode::NOT_FOUND.into_response();
    };
    Json(checked(&state, &found).await).into_response()
}

pub async fn checked(state: &State, found: &Found) -> Checked {
    let source = match (&found.place, &state.media.s3) {
        (Place::Disk(path), _) => path.display().to_string(),
        (Place::S3(key), Some(s3)) => s3.read_url(key, Duration::from_secs(300)),
        (Place::S3(_), None) => String::new(),
    };
    let codecs = probe(&source).await;
    let problems = match &codecs {
        Some(codecs) => problems(codecs, &found.path),
        None => Vec::new(),
    };
    Checked { codecs, problems }
}
