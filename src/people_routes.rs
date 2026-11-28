//! Adresele pentru oamenii fără cont încă: invitațiile (`invites.rs`, `join.rs`)
//! și linkurile pentru invitați (`shares.rs`, `watch.rs`). Paginile `/join/{cod}`
//! și `/watch/{cod}` sunt pagina obișnuită; scripturile citesc codul din adresă.

use axum::Router;
use axum::routing::{delete, get};

use crate::admin_invites::{add_invite, delete_invite, list_invites};
use crate::join::{invite_role, join};
use crate::pages::index;
use crate::share_admin::{add_share, delete_share, list_shares};
use crate::state::State;
use crate::watch::{watch_info, watch_subtitle, watch_video};

pub fn people_routes() -> Router<State> {
    Router::new()
        .route("/join/{code}", get(index))
        .route("/watch/{code}", get(index))
        .route("/api/invites", get(list_invites).post(add_invite))
        .route("/api/invites/{id}", delete(delete_invite))
        .route("/api/join/{code}", get(invite_role).post(join))
        .route("/api/shares", get(list_shares).post(add_share))
        .route("/api/shares/{id}", delete(delete_share))
        .route("/api/watch/{code}", get(watch_info))
        .route("/api/watch/{code}/video", get(watch_video))
        .route("/api/watch/{code}/subtitles/{number}", get(watch_subtitle))
}
