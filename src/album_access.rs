//! Cine ajunge la un album: proprietarul și conturile cu care l-a împărțit.
//! Un album pe care contul nu-l vede răspunde 404, ca și unul care nu există,
//! ca să nu se poată ghici ce albume are altcineva.

use axum::http::{HeaderMap, StatusCode};

use crate::accounts::{Account, Accounts};
use crate::albums::Album;
use crate::state::State;

pub struct Seen {
    pub account: Account,
    pub accounts: Accounts,
    pub album: Album,
    pub mine: bool,
}

/// Albumul văzut de contul logat; `own` cere să fie chiar al lui (altfel 403).
pub fn album_seen(
    state: &State,
    headers: &HeaderMap,
    id: i64,
    own: bool,
) -> Result<Seen, StatusCode> {
    let account = state.user(headers).ok_or(StatusCode::UNAUTHORIZED)?;
    let accounts = state.accounts().ok_or(StatusCode::INTERNAL_SERVER_ERROR)?;
    let broken = |_| StatusCode::INTERNAL_SERVER_ERROR;
    let album = accounts
        .album(id)
        .map_err(broken)?
        .ok_or(StatusCode::NOT_FOUND)?;
    let mine = album.owner_id == account.id;
    let shared = accounts
        .album_people(id)
        .map_err(broken)?
        .contains(&account.id);
    match (mine, shared, own) {
        (true, _, _) => Ok(Seen {
            account,
            accounts,
            album,
            mine,
        }),
        (false, true, false) => Ok(Seen {
            account,
            accounts,
            album,
            mine,
        }),
        (false, true, true) => Err(StatusCode::FORBIDDEN),
        (false, false, _) => Err(StatusCode::NOT_FOUND),
    }
}
