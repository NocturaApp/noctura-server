//! Adresele serverului. Totul trece întâi prin `only_lan`: din afara rețelei din
//! casă nu răspunde nimic, nici măcar pagina de login. Add-on-ul Stremio e și
//! aici, pentru Stremio din casă; din afară ajunge doar el, prin `addon_listen.rs`.
//! Pagina „Adaugă” (`upload_routes.rs`) și filmele proprii ale serverului în pagina
//! web (`own_routes.rs`), invitațiile și linkurile pentru invitați
//! (`people_routes.rs`) și albumele de poze (`album_routes.rs`) sunt doar aici, în casă,
//! la fel ca legarea dispozitivelor cu cod (`device_routes.rs`) și sincronizarea
//! lor (`sync_routes.rs`).

use axum::Router;
use axum::middleware::from_fn;
use axum::routing::{get, post};

use crate::addon_routes::addon_routes;
use crate::admin_routes::admin_routes;
use crate::album_routes::album_routes;
use crate::device_routes::device_routes;
use crate::films::films;
use crate::lan::only_lan;
use crate::login::{login, logout, play_key};
use crate::own_routes::own_routes;
use crate::pages::{index, script, style};
use crate::people_routes::people_routes;
use crate::progress::progress;
use crate::setup::{setup, setup_needed};
use crate::state::State;
use crate::stream::stream;
use crate::sync_routes::{sync_get, sync_post};
use crate::upload_routes::upload_routes;

pub fn routes(state: State) -> Router {
    Router::new()
        .route("/", get(index))
        .route("/js/{name}", get(script))
        .route("/css/{name}", get(style))
        .route("/api/login", post(login))
        .route("/api/logout", post(logout))
        .route("/api/setup", get(setup_needed).post(setup))
        .route("/api/play-key", post(play_key))
        .route("/api/films", get(films))
        .route("/api/progress", post(progress))
        .route("/api/sync", get(sync_get).post(sync_post))
        .route("/stream/{info_hash}/{file_index}", get(stream))
        .merge(addon_routes())
        .merge(upload_routes())
        .merge(own_routes())
        .merge(admin_routes())
        .merge(device_routes())
        .merge(people_routes())
        .merge(album_routes())
        .layer(from_fn(only_lan))
        .with_state(state)
}
