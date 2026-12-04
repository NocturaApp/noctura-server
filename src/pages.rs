//! Pagina web, compilată în program: un HTML, câteva scripturi mici și o foaie de
//! stil, fără nimic de pe Internet. Ele nu conțin date; lista de filme vine din
//! `/api/films`, iar fără sesiune scripturile arată formularul de login.

use axum::extract::Path;
use axum::http::StatusCode;
use axum::http::header::{CACHE_CONTROL, CONTENT_TYPE};
use axum::response::{IntoResponse, Response};

const HTML: &str = "text/html; charset=utf-8";
const JS: &str = "text/javascript; charset=utf-8";
const CSS: &str = "text/css; charset=utf-8";

pub async fn index() -> Response {
    page(HTML, include_str!("../web/index.html"))
}

/// `/css/{nume}`: foaia de stil, în trei bucăți (baza, lista de filme, panourile).
pub async fn style(Path(name): Path<String>) -> Response {
    let text = match name.as_str() {
        "base.css" => include_str!("../web/css/base.css"),
        "shelf.css" => include_str!("../web/css/shelf.css"),
        "panels.css" => include_str!("../web/css/panels.css"),
        "photos.css" => include_str!("../web/css/photos.css"),
        _ => return StatusCode::NOT_FOUND.into_response(),
    };
    page(CSS, text)
}

/// `/js/{nume}`: doar scripturile de mai jos, după nume.
pub async fn script(Path(name): Path<String>) -> Response {
    let text = match name.as_str() {
        "words.js" => include_str!("../web/words.js"),
        "words_more.js" => include_str!("../web/words_more.js"),
        "login.js" => include_str!("../web/login.js"),
        "setup.js" => include_str!("../web/setup.js"),
        "setup_place.js" => include_str!("../web/setup_place.js"),
        "list.js" => include_str!("../web/list.js"),
        "hero.js" => include_str!("../web/hero.js"),
        "episodes.js" => include_str!("../web/episodes.js"),
        "player.js" => include_str!("../web/player.js"),
        "next.js" => include_str!("../web/next.js"),
        "subtitles.js" => include_str!("../web/subtitles.js"),
        "codecs.js" => include_str!("../web/codecs.js"),
        "vlc.js" => include_str!("../web/vlc.js"),
        "add_drop.js" => include_str!("../web/add_drop.js"),
        "add_pieces.js" => include_str!("../web/add_pieces.js"),
        "add_preview.js" => include_str!("../web/add_preview.js"),
        "add_search.js" => include_str!("../web/add_search.js"),
        "add_fetch.js" => include_str!("../web/add_fetch.js"),
        "add.js" => include_str!("../web/add.js"),
        "own.js" => include_str!("../web/own.js"),
        "own_rename.js" => include_str!("../web/own_rename.js"),
        "admin.js" => include_str!("../web/admin.js"),
        "admin_space.js" => include_str!("../web/admin_space.js"),
        "admin_devices.js" => include_str!("../web/admin_devices.js"),
        "admin_forms.js" => include_str!("../web/admin_forms.js"),
        "admin_invites.js" => include_str!("../web/admin_invites.js"),
        "admin_limits.js" => include_str!("../web/admin_limits.js"),
        "admin_limits_form.js" => include_str!("../web/admin_limits_form.js"),
        "title_rule.js" => include_str!("../web/title_rule.js"),
        "people.js" => include_str!("../web/people.js"),
        "lightbox.js" => include_str!("../web/lightbox.js"),
        "albums.js" => include_str!("../web/albums.js"),
        "album.js" => include_str!("../web/album.js"),
        "album_owner.js" => include_str!("../web/album_owner.js"),
        "album_link.js" => include_str!("../web/album_link.js"),
        "app.js" => include_str!("../web/app.js"),
        _ => return StatusCode::NOT_FOUND.into_response(),
    };
    page(JS, text)
}

/// `no-cache`: după o versiune nouă de Noctura, browserul ia imediat pagina nouă.
fn page(kind: &'static str, text: &'static str) -> Response {
    ([(CONTENT_TYPE, kind), (CACHE_CONTROL, "no-cache")], text).into_response()
}
