//! Cine e logat: cheia de sesiune din cookie duce la contul ei. Sesiunile stau în
//! `accounts.db`, lângă conturi, ca să rămână valabile după o repornire a
//! serverului. Păstrăm doar hash-ul SHA-256 al cheii: cine copiază fișierul nu
//! poate intra cu el. Pentru VLC există și chei „doar pentru filme”, puse în
//! adresa filmului; ele nu deschid restul paginii.

use rusqlite::{OptionalExtension, params};
use sha2::{Digest, Sha256};

use crate::accounts::Accounts;
use crate::cookie::MAX_AGE;
use crate::password::new_token;

pub const SCHEMA: &str = "CREATE TABLE IF NOT EXISTS sessions (
    token_hash  TEXT PRIMARY KEY,
    account_id  INTEGER NOT NULL,
    play_only   INTEGER NOT NULL,
    created_at  INTEGER NOT NULL DEFAULT (unixepoch())
)";

impl Accounts {
    /// O sesiune nouă pentru cont; dă cheia de pus în cookie.
    pub fn create_session(&self, account_id: i64) -> anyhow::Result<String> {
        self.insert_session(account_id, false)
    }

    /// O cheie doar pentru filme, de pus în adresa pentru VLC.
    pub fn create_play_key(&self, account_id: i64) -> anyhow::Result<String> {
        self.insert_session(account_id, true)
    }

    /// Contul unei sesiuni din cookie; o cheie doar pentru filme nu trece.
    pub fn session_account(&self, token: &str) -> anyhow::Result<Option<i64>> {
        match self.session(token)? {
            Some((account_id, false)) => Ok(Some(account_id)),
            _ => Ok(None),
        }
    }

    /// Contul unei chei din adresa filmului; merge și cu cheia din cookie.
    pub fn player_account(&self, token: &str) -> anyhow::Result<Option<i64>> {
        Ok(self.session(token)?.map(|(account_id, _)| account_id))
    }

    pub fn end_session(&self, token: &str) -> anyhow::Result<()> {
        let sql = "DELETE FROM sessions WHERE token_hash = ?1";
        self.conn.execute(sql, params![hash_of(token)])?;
        Ok(())
    }

    fn insert_session(&self, account_id: i64, play_only: bool) -> anyhow::Result<String> {
        // Sesiunile expirate pleacă la fiecare sesiune nouă, ca tabelul să nu crească.
        let old = "DELETE FROM sessions WHERE created_at < unixepoch() - ?1";
        self.conn.execute(old, params![MAX_AGE])?;
        let token = new_token();
        self.conn.execute(
            "INSERT INTO sessions (token_hash, account_id, play_only) VALUES (?1, ?2, ?3)",
            params![hash_of(&token), account_id, play_only],
        )?;
        Ok(token)
    }

    /// Contul și felul cheii, dacă sesiunea există și n-a expirat (30 de zile,
    /// cât ține și cookie-ul).
    fn session(&self, token: &str) -> anyhow::Result<Option<(i64, bool)>> {
        let sql = "SELECT account_id, play_only FROM sessions
                   WHERE token_hash = ?1 AND created_at >= unixepoch() - ?2";
        let found = self
            .conn
            .query_row(sql, params![hash_of(token), MAX_AGE], |row| {
                Ok((row.get(0)?, row.get(1)?))
            })
            .optional()?;
        Ok(found)
    }
}

/// Ajunge SHA-256, fără argon2: cheia are deja 32 de octeți aleatori, nu e o parolă.
pub(crate) fn hash_of(token: &str) -> String {
    let mut hex = String::new();
    for byte in Sha256::digest(token.as_bytes()) {
        hex.push_str(&format!("{byte:02x}"));
    }
    hex
}
