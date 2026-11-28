//! Ce împart toate cererile: unde sunt datele, sesiunile, filmele deschise,
//! canalul către motor și clientul HTTP spre serverul local al motorului.

use std::sync::Arc;

use axum::http::HeaderMap;

use crate::accounts::{Account, Accounts};
use crate::ask::Asks;
use crate::config::Config;
use crate::cookie;
use crate::live::Live;
use crate::sessions::Sessions;

#[derive(Clone)]
pub struct State {
    pub config: Config,
    pub sessions: Sessions,
    pub live: Live,
    pub asks: Asks,
    /// Doar spre 127.0.0.1, deci fără proxy și fără VPN (vezi `forward.rs`).
    pub local: reqwest::Client,
    /// Încercările de login merg pe rând (vezi `login.rs`).
    pub login_turn: Arc<tokio::sync::Mutex<()>>,
}

impl State {
    /// Contul logat, din cookie. Un cont șters între timp nu mai trece.
    pub fn user(&self, headers: &HeaderMap) -> Option<Account> {
        let token = cookie::token(headers)?;
        self.account(self.sessions.account(&token)?)
    }

    /// Contul care cere filmul: din cookie sau, pentru VLC, din cheia `t` din adresă.
    pub fn player(&self, headers: &HeaderMap, key: Option<&str>) -> Option<Account> {
        if let Some(account) = self.user(headers) {
            return Some(account);
        }
        self.account(self.sessions.player_account(key?)?)
    }

    fn account(&self, id: i64) -> Option<Account> {
        let accounts = Accounts::open(&self.config.accounts()).ok()?;
        accounts.find(id).ok()?
    }
}
