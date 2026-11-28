//! Ce împart toate cererile: unde sunt datele (conturi și sesiuni), catalogul
//! add-on-ului Stremio, filmele deschise,
//! canalul către motor și clientul HTTP spre serverul local al motorului.

use std::sync::Arc;

use axum::http::{HeaderMap, StatusCode};

use crate::accounts::{Account, Accounts};
use crate::ask::Asks;
use crate::config::Config;
use crate::cookie;
use crate::live::Live;
use crate::roles::Role;
use crate::seeds::Seeds;
use crate::shelf::Media;

#[derive(Clone)]
pub struct State {
    pub config: Config,
    pub live: Live,
    pub media: Media,
    pub asks: Asks,
    /// Doar spre 127.0.0.1, deci fără proxy și fără VPN (vezi `forward.rs`).
    pub local: reqwest::Client,
    /// Încercările de login merg pe rând (vezi `login.rs`).
    pub login_turn: Arc<tokio::sync::Mutex<()>>,
    /// Filmele seed-uite acum (`seed_keep.rs`); goală fără `[seed] enabled`.
    pub seeds: Seeds,
}

impl State {
    /// Contul logat, din cookie. Un cont șters între timp nu mai trece.
    pub fn user(&self, headers: &HeaderMap) -> Option<Account> {
        let token = cookie::token(headers)?;
        let accounts = self.accounts()?;
        let id = accounts.session_account(&token).ok()??;
        accounts.find(id).ok()?
    }

    /// Contul logat care poate schimba filmele: editor sau administrator. Rolul
    /// se citește la fiecare cerere, deci un rol luat înapoi contează imediat.
    /// 401 fără login, 403 pentru un membru.
    pub fn editor(&self, headers: &HeaderMap) -> Result<Account, StatusCode> {
        let account = self.user(headers).ok_or(StatusCode::UNAUTHORIZED)?;
        match account.role.can_edit() {
            true => Ok(account),
            false => Err(StatusCode::FORBIDDEN),
        }
    }

    /// Contul logat care administrează conturile. 401 fără login, 403 altfel.
    pub fn admin(&self, headers: &HeaderMap) -> Result<Account, StatusCode> {
        let account = self.user(headers).ok_or(StatusCode::UNAUTHORIZED)?;
        match account.role {
            Role::Administrator => Ok(account),
            _ => Err(StatusCode::FORBIDDEN),
        }
    }

    /// Contul care cere filmul: din cookie sau, pentru VLC, din cheia `t` din adresă.
    pub fn player(&self, headers: &HeaderMap, key: Option<&str>) -> Option<Account> {
        if let Some(account) = self.user(headers) {
            return Some(account);
        }
        let accounts = self.accounts()?;
        let id = accounts.player_account(key?).ok()??;
        accounts.find(id).ok()?
    }

    /// Contul cheii din adresa add-on-ului Stremio; un cont șters nu mai trece.
    pub fn addon_user(&self, token: &str) -> Option<Account> {
        let accounts = self.accounts()?;
        let id = accounts.addon_account(token).ok()??;
        accounts.find(id).ok()?
    }

    /// Un fișier de conturi care nu se poate citi înseamnă „nelogat”, nu o eroare.
    pub fn accounts(&self) -> Option<Accounts> {
        match Accounts::open(&self.config.accounts()) {
            Ok(accounts) => Some(accounts),
            Err(error) => {
                eprintln!("noctura-server: nu pot citi conturile: {error:#}");
                None
            }
        }
    }
}
