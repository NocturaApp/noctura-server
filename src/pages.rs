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

pub async fn style() -> Response {
    page(CSS, include_str!("../web/style.css"))
}

/// `/js/{nume}`: doar scripturile de mai jos, după nume.
pub async fn script(Path(name): Path<String>) -> Response {
    let text = match name.as_str() {
        "words.js" => include_str!("../web/words.js"),
        "login.js" => include_str!("../web/login.js"),
        "list.js" => include_str!("../web/list.js"),
        "episodes.js" => include_str!("../web/episodes.js"),
        "player.js" => include_str!("../web/player.js"),
        "subtitles.js" => include_str!("../web/subtitles.js"),
        "vlc.js" => include_str!("../web/vlc.js"),
        "add_drop.js" => include_str!("../web/add_drop.js"),
        "add_pieces.js" => include_str!("../web/add_pieces.js"),
        "add_preview.js" => include_str!("../web/add_preview.js"),
        "add_search.js" => include_str!("../web/add_search.js"),
        "add.js" => include_str!("../web/add.js"),
        "own.js" => include_str!("../web/own.js"),
        "admin.js" => include_str!("../web/admin.js"),
        "admin_forms.js" => include_str!("../web/admin_forms.js"),
        "admin_invites.js" => include_str!("../web/admin_invites.js"),
        "people.js" => include_str!("../web/people.js"),
        "app.js" => include_str!("../web/app.js"),
        _ => return StatusCode::NOT_FOUND.into_response(),
    };
    page(JS, text)
}

/// `no-cache`: după o versiune nouă de Noctura, browserul ia imediat pagina nouă.
fn page(kind: &'static str, text: &'static str) -> Response {
    ([(CONTENT_TYPE, kind), (CACHE_CONTROL, "no-cache")], text).into_response()
}
