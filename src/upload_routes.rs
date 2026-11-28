//! Adresele paginii „Adaugă”, doar pe portul din casă (cu `only_lan`) și doar
//! pentru editori și administratori: fiecare cerere verifică rolul din nou
//! (`State::editor`), deci o adresă copiată nu ajunge la un membru.

use axum::Router;
use axum::routing::{get, post};

use crate::fetch_progress::progress;
use crate::fetch_start::start_fetch;
use crate::state::State;
use crate::upload_piece::put_piece;
use crate::upload_preview::preview;
use crate::upload_publish::publish;
use crate::upload_search::search_titles;
use crate::upload_start::{cancel_upload, start_upload};

pub fn upload_routes() -> Router<State> {
    Router::new()
        .route("/api/uploads", post(start_upload))
        .route(
            "/api/uploads/{id}",
            get(preview).put(put_piece).delete(cancel_upload),
        )
        .route("/api/uploads/{id}/publish", post(publish))
        .route("/api/uploads/fetch", post(start_fetch))
        .route("/api/uploads/{id}/progress", get(progress))
        .route("/api/search", get(search_titles))
}
