//! De unde aduce serverul un film dat ca text în pagina „Adaugă”:
//! - un magnet sau un link `.torrent`: motorul de torrent îl deschide și dă cel
//!   mai mare video din el, citit apoi de la serverul local al motorului;
//! - un link direct (`https://…/Film.mp4`): se descarcă de acolo.
//!
//! Răspunsul are numele, mărimea și cererea deja pornită, ca descărcarea să
//! înceapă imediat (`fetch_copy.rs`).

use axum::http::StatusCode;
use noctura_torrent::Pick;

use crate::ask;
use crate::fetch_link::open_link;
use crate::state::State;
use crate::upload_place::Refusal;

pub struct Fetched {
    pub name: String,
    pub size: u64,
    pub response: reqwest::Response,
    /// Infohash-ul torrentului, eliberat la final; `None` la un link direct.
    pub torrent: Option<String>,
}

pub async fn open_source(state: &State, source: &str) -> Result<Fetched, Refusal> {
    let lower = source.to_lowercase();
    if lower.starts_with("magnet:") {
        return open_torrent(state, source, Pick::Largest(None)).await;
    }
    if !lower.starts_with("http://") && !lower.starts_with("https://") {
        return Err((StatusCode::UNPROCESSABLE_ENTITY, "bad-source"));
    }
    match is_torrent(source) {
        true => open_torrent(state, source, Pick::Largest(None)).await,
        false => open_link(state, source).await,
    }
}

/// Un magnet sau un link spre un fișier `.torrent`.
pub fn is_torrent(source: &str) -> bool {
    let lower = source.to_lowercase();
    let path = lower.split(['?', '#']).next().unwrap_or("");
    lower.starts_with("magnet:") || path.ends_with(".torrent")
}

pub async fn open_torrent(state: &State, source: &str, pick: Pick) -> Result<Fetched, Refusal> {
    let opened = match ask::open(&state.asks, source, pick).await {
        Ok(opened) => opened,
        Err(error) => {
            eprintln!("noctura-server: nu pot deschide torrentul: {error:#}");
            return Err((StatusCode::BAD_GATEWAY, "no-torrent"));
        }
    };
    let response = state.local.get(&opened.url).send().await;
    let Ok(response) = response.and_then(|answer| answer.error_for_status()) else {
        ask::release(&state.asks, opened.info_hash);
        return Err((StatusCode::BAD_GATEWAY, "no-torrent"));
    };
    // Numele poate avea foldere din torrent („Pack/Film.mkv”); contează ultimul.
    let name = opened.file_name.rsplit(['/', '\\']).next().unwrap_or("");
    Ok(Fetched {
        name: name.to_string(),
        size: opened.len,
        response,
        torrent: Some(opened.info_hash),
    })
}
