//! Cine e logat: cheia de sesiune din cookie duce la id-ul contului. Pentru VLC
//! și alte playere fără cookie-uri există și chei „doar pentru filme”, puse în
//! adresa filmului; ele nu deschid restul paginii. Totul stă doar în memorie,
//! deci după o repornire a serverului fiecare se loghează din nou.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard};

use crate::password::new_token;

#[derive(Clone, Copy)]
struct Session {
    account_id: i64,
    /// Merge doar pentru `/stream/...` (linkul pentru VLC).
    play_only: bool,
}

#[derive(Clone, Default)]
pub struct Sessions {
    known: Arc<Mutex<HashMap<String, Session>>>,
}

impl Sessions {
    /// O sesiune nouă pentru cont; dă cheia de pus în cookie.
    pub fn create(&self, account_id: i64) -> String {
        self.insert(account_id, false)
    }

    /// O cheie doar pentru filme, de pus în adresa pentru VLC.
    pub fn create_play_key(&self, account_id: i64) -> String {
        self.insert(account_id, true)
    }

    /// Contul unei sesiuni din cookie.
    pub fn account(&self, token: &str) -> Option<i64> {
        let session = self.lock().get(token).copied()?;
        match session.play_only {
            true => None,
            false => Some(session.account_id),
        }
    }

    /// Contul unei chei din adresa filmului; merge și cu cheia din cookie.
    pub fn player_account(&self, token: &str) -> Option<i64> {
        self.lock().get(token).map(|session| session.account_id)
    }

    pub fn end(&self, token: &str) {
        self.lock().remove(token);
    }

    fn insert(&self, account_id: i64, play_only: bool) -> String {
        let token = new_token();
        let session = Session {
            account_id,
            play_only,
        };
        self.lock().insert(token.clone(), session);
        token
    }

    /// Lista e doar o hartă; dacă un fir a căzut ținând lacătul, ea e tot bună.
    fn lock(&self) -> MutexGuard<'_, HashMap<String, Session>> {
        self.known
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn play_keys_open_only_films() {
        let sessions = Sessions::default();
        let full = sessions.create(1);
        let play = sessions.create_play_key(1);
        assert_eq!(sessions.account(&full), Some(1));
        assert_eq!(sessions.account(&play), None);
        assert_eq!(sessions.player_account(&play), Some(1));
        sessions.end(&full);
        assert_eq!(sessions.account(&full), None);
    }
}
