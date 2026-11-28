//! `GET /api/search?kind=movie&q=…`: „Nu e ăsta? Caută altul” din pagina
//! „Adaugă”. Rezultatele vin din Cinemeta, cu poster și an.

use axum::Json;
use axum::extract::{Query, State as Shared};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use serde::Deserialize;

use crate::cinemeta::search_list;
use crate::state::State;

/// Destule cât să găsești filmul, puține cât să încapă pe ecranul telefonului.
const SHOWN: usize = 12;

#[derive(Deserialize)]
pub struct Asked {
    kind: String,
    q: String,
}

pub async fn search_titles(
    Shared(state): Shared<State>,
    headers: HeaderMap,
    Query(asked): Query<Asked>,
) -> Response {
    if let Err(status) = state.editor(&headers) {
        return status.into_response();
    }
    let kind = match asked.kind.as_str() {
        "movie" | "series" => asked.kind.as_str(),
        _ => return StatusCode::BAD_REQUEST.into_response(),
    };
    let base = &state.media.settings.addon.cinemeta;
    if base.is_empty() || asked.q.trim().is_empty() {
        return Json(Vec::<()>::new()).into_response();
    }
    match search_list(&state.media.client, base, kind, asked.q.trim()).await {
        Ok(mut metas) => {
            metas.truncate(SHOWN);
            Json(metas).into_response()
        }
        Err(error) => {
            eprintln!("noctura-server: Cinemeta nu răspunde: {error:#}");
            (StatusCode::BAD_GATEWAY, "cinemeta").into_response()
        }
    }
}
