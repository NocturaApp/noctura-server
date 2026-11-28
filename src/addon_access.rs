//! Cine poate folosi add-on-ul, la fiecare cerere, inclusiv la fișierul filmului:
//! - în modul public, oricine;
//! - în modul privat, aplicația Noctura cu sesiunea din `POST /addon/login`
//!   (`Authorization: Bearer …`) sau Stremio cu linkul personal `/addon/{cheie}/`,
//!   dacă administratorul n-a oprit linkurile (`stremio_links = false`).
//!
//! Adresele filmelor date în răspunsuri păstrează felul în care s-a intrat, deci
//! nu ocolesc modul ales: cu cheia în adresă, ele au aceeași cheie.

use axum::http::HeaderMap;
use axum::http::header::AUTHORIZATION;

use crate::accounts::Account;
use crate::settings::Mode;
use crate::state::State;

/// Cum a intrat cererea; de aici începe adresa filmelor din răspuns.
pub enum Access {
    /// Modul public, sau aplicația Noctura (care trimite din nou sesiunea).
    Plain,
    /// Stremio, cu cheia personală în adresă.
    Link(String),
}

impl Access {
    /// `/addon` sau `/addon/{cheie}`.
    pub fn prefix(&self) -> String {
        match self {
            Access::Plain => "/addon".to_string(),
            Access::Link(token) => format!("/addon/{token}"),
        }
    }
}

/// `None` înseamnă 401. `token` e cheia din adresă, dacă adresa are una.
pub fn access(state: &State, token: Option<&str>, headers: &HeaderMap) -> Option<Access> {
    let addon = &state.media.settings.addon;
    if let Some(token) = token {
        // O cheie e verificată și în modul public: un link revocat nu mai merge.
        let allowed = addon.mode == Mode::Public || addon.stremio_links;
        return match allowed && state.addon_user(token).is_some() {
            true => Some(Access::Link(token.to_string())),
            false => None,
        };
    }
    match addon.mode {
        Mode::Public => Some(Access::Plain),
        Mode::Private => {
            let session = bearer(headers)?;
            let accounts = state.accounts()?;
            let id = accounts.session_account(session).ok()??;
            accounts.find(id).ok()??;
            Some(Access::Plain)
        }
    }
}

/// Contul care cere, pentru ce poate vedea (`sight.rs`): din cheia din adresă sau
/// din sesiunea aplicației. `None` în modul public, fără niciuna.
pub fn viewer(state: &State, token: Option<&str>, headers: &HeaderMap) -> Option<Account> {
    if let Some(token) = token {
        return state.addon_user(token);
    }
    let session = bearer(headers)?;
    let accounts = state.accounts()?;
    let id = accounts.session_account(session).ok()??;
    accounts.find(id).ok()?
}

pub fn bearer(headers: &HeaderMap) -> Option<&str> {
    let value = headers.get(AUTHORIZATION)?.to_str().ok()?;
    value.strip_prefix("Bearer ")
}
