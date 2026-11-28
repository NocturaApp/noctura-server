//! Subtitrările date lui Stremio, în fiecare variantă de redare (`subtitles`), cu
//! o adresă sub același prefix ca filmul, deci verificată la fel (`addon_access.rs`).

use axum::extract::{Path, Request, State as Shared};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde::Serialize;

use crate::addon_access::{access, viewer};
use crate::addon_routes::Wanted;
use crate::media_scan::Found;
use crate::own_subtitles::vtt_of;
use crate::state::State;
use crate::subtitles_find::sidecars;

#[derive(Serialize)]
pub struct Subtitle {
    pub id: String,
    pub url: String,
    pub lang: String,
}

/// `base` e ca la film: `http://casa:8788/addon/{cheie}`.
pub fn subtitles_for(found: &Found, base: &str) -> Vec<Subtitle> {
    let mut list = Vec::new();
    for (number, sidecar) in sidecars(found).into_iter().enumerate() {
        list.push(Subtitle {
            id: format!("noctura-{}-{number}", found.id),
            url: format!("{base}/subtitle/{}/{number}.vtt", found.id),
            lang: sidecar.lang,
        });
    }
    list
}

pub async fn subtitle(
    Shared(state): Shared<State>,
    Path(wanted): Path<Wanted>,
    request: Request,
) -> Response {
    if access(&state, wanted.token.as_deref(), request.headers()).is_none() {
        return StatusCode::UNAUTHORIZED.into_response();
    }
    match wanted
        .file
        .strip_suffix(".vtt")
        .and_then(|n| n.parse().ok())
    {
        Some(number) => {
            let catalog = state
                .catalog_for(viewer(&state, wanted.token.as_deref(), request.headers()).as_ref());
            vtt_of(&catalog, &wanted.id, number)
        }
        None => StatusCode::NOT_FOUND.into_response(),
    }
}
