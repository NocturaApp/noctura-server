//! Filmul cerut de browser, gata de citit: dacă e deja deschis, adresa lui; altfel
//! îl căutăm în biblioteca aplicației și cerem motorului să-l deschidă.

use noctura_library::Library;
use noctura_torrent::Pick;

use crate::ask::{self, Asks};
use crate::live::Live;
use crate::state::State;

pub enum Film {
    Ready(String),
    /// Biblioteca nu știe fișierul: nu se deschid torente oarecare de pe server.
    Unknown,
}

pub async fn open_film(state: &State, info_hash: &str, file_index: i64) -> anyhow::Result<Film> {
    let key = format!("{info_hash}/{file_index}");
    if let Some(url) = state.live.url(&key) {
        return Ok(Film::Ready(url));
    }
    let library = Library::open(&state.config.library())?;
    let Some(known) = library.find_file(info_hash, file_index)? else {
        return Ok(Film::Unknown);
    };
    drop(library);
    let pick = Pick::Index(file_index as usize);
    let opened = ask::open(&state.asks, &known.file.magnet, pick).await?;
    keep(&state.live, &state.asks, &key, &opened);
    Ok(Film::Ready(opened.url))
}

fn keep(live: &Live, asks: &Asks, key: &str, opened: &noctura_torrent::Opened) {
    if !live.insert(key, opened) {
        ask::release(asks, opened.info_hash.clone());
    }
}
