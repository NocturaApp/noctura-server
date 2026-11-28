//! Adresele albumelor de poze: albumele contului (`album_list.rs`, `album_one.rs`),
//! pozele (`photo_add.rs`, `photo_serve.rs`) și linkurile fără cont
//! (`album_link_admin.rs`, `album_link_open.rs`). Pagina `/album/{cod}` e pagina
//! obișnuită; scriptul citește codul din adresă.

use axum::Router;
use axum::extract::DefaultBodyLimit;
use axum::routing::{delete, get, post};

use crate::album_link_admin::{add_album_link, delete_album_link};
use crate::album_link_open::{link_photo, open_link};
use crate::album_list::{add_album, list_albums, list_people};
use crate::album_one::{delete_album, get_album, set_people};
use crate::pages::index;
use crate::photo_add::{MAX_PHOTO, add_photo};
use crate::photo_serve::{delete_photo, get_photo};
use crate::state::State;

pub fn album_routes() -> Router<State> {
    Router::new()
        .route("/album/{code}", get(index))
        .route("/api/people", get(list_people))
        .route("/api/albums", get(list_albums).post(add_album))
        .route("/api/albums/{id}", get(get_album).delete(delete_album))
        .route("/api/albums/{id}/people", axum::routing::put(set_people))
        .route(
            "/api/albums/{id}/photos",
            post(add_photo).layer(DefaultBodyLimit::max(MAX_PHOTO)),
        )
        .route("/api/albums/{id}/links", post(add_album_link))
        .route("/api/albums/{id}/links/{link}", delete(delete_album_link))
        .route("/api/photos/{id}", delete(delete_photo))
        .route("/api/photos/{id}/{size}", get(get_photo))
        .route("/api/album-link/{code}", post(open_link))
        .route("/api/album-link/photo/{id}/{size}", get(link_photo))
}
