//! Adresele pentru filmele și serialele serverului în pagina web: lista și redarea,
//! pentru orice cont logat; schimbarea potrivirii și ștergerea, doar pentru editori
//! și administratori (verificat la fiecare cerere, ca în `upload_routes.rs`).

use axum::Router;
use axum::routing::{get, post, put};

use crate::own_delete::delete_file;
use crate::own_list::shelf;
use crate::own_play::play_file;
use crate::own_rematch::rematch;
use crate::own_rename::rename;
use crate::own_save::save_progress;
use crate::own_subtitles::{add_subtitle, list_subtitles, one_subtitle};
use crate::probe_route::check_file;
use crate::seed_routes::torrent_file;
use crate::state::State;
use crate::title_rule_route::set_rule;

pub fn own_routes() -> Router<State> {
    Router::new()
        .route("/api/shelf", get(shelf))
        .route("/api/shelf/progress", post(save_progress))
        .route("/api/media/{id}", get(play_file).delete(delete_file))
        .route("/api/titles/{kind}/{id}/match", post(rematch))
        .route("/api/titles/{kind}/{id}/name", post(rename))
        .route(
            "/api/media/{id}/subtitles",
            get(list_subtitles).post(add_subtitle),
        )
        .route("/api/media/{id}/subtitles/{number}", get(one_subtitle))
        .route("/api/media/{id}/check", get(check_file))
        .route("/api/media/{id}/rule", put(set_rule))
        .route("/api/media/{id}/torrent", get(torrent_file))
}
