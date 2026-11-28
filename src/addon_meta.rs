//! Pagina unui titlu din catalog. Pe cele cu id IMDb le arată Cinemeta, deci aici
//! ajung doar titlurile `noctura:…`, pe care Cinemeta nu le-a recunoscut: numele
//! din fișier și, la seriale, episoadele pe care le are serverul.

use axum::Json;
use axum::extract::{Path, State as Shared};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};

use crate::addon_access::{access, viewer};
use crate::addon_json::{Meta, OneMeta, Video};
use crate::addon_routes::{Wanted, json_name};
use crate::catalog::Shown;
use crate::state::State;

pub async fn meta(
    Shared(state): Shared<State>,
    Path(wanted): Path<Wanted>,
    headers: HeaderMap,
) -> Response {
    if access(&state, wanted.token.as_deref(), &headers).is_none() {
        return StatusCode::UNAUTHORIZED.into_response();
    }
    let catalog = state.catalog_for(viewer(&state, wanted.token.as_deref(), &headers).as_ref());
    let found = json_name(&wanted.file).and_then(|id| catalog.title(&wanted.kind, id));
    let Some(shown) = found else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let mut meta = preview(shown);
    meta.videos = videos(shown);
    Json(OneMeta { meta }).into_response()
}

/// Titlul așa cum apare în catalog: nume, poster, an.
pub fn preview(shown: &Shown) -> Meta {
    Meta {
        id: shown.id.clone(),
        kind: shown.kind,
        name: shown.name.clone(),
        poster: shown.poster.clone(),
        release_info: shown.year.map(|year| year.to_string()),
        videos: Vec::new(),
    }
}

/// Episoadele serverului, în ordine, cu id-ul cerut apoi la `stream`.
fn videos(shown: &Shown) -> Vec<Video> {
    let mut list: Vec<Video> = Vec::new();
    for entry in &shown.entries {
        let Some((season, episode)) = entry.episode else {
            continue;
        };
        let id = format!("{}:{season}:{episode}", shown.id);
        if list.iter().any(|video| video.id == id) {
            continue;
        }
        let title = format!("S{season:02}E{episode:02}");
        list.push(Video {
            id,
            title,
            season,
            episode,
        });
    }
    list.sort_by_key(|video| (video.season, video.episode));
    list
}
