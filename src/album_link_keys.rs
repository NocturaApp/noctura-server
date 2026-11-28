//! Deschiderea unui link de album (`album_links.rs`): cu parola bună, cine îl
//! deschide primește o cheie de o zi pentru poze (`album_keys`), ca parola să nu
//! se verifice la fiecare miniatură. Cheia moare odată cu linkul.

use rusqlite::{OptionalExtension, params};

use crate::accounts::Accounts;
use crate::password::{new_token, verify};
use crate::sessions::hash_of;

/// Ce dă un link deschis: albumul, sau „trebuie parolă”.
pub enum Opened {
    Album { album_id: i64, key: String },
    NeedsPassword,
    Unknown,
}

impl Accounts {
    pub fn open_album_link(&self, code: &str, password: &str) -> anyhow::Result<Opened> {
        let sql = "SELECT id, album_id, password_hash FROM album_links
                   WHERE code_hash = ?1 AND expires_at > unixepoch()";
        let found: Option<(i64, i64, Option<String>)> = self
            .conn
            .query_row(sql, params![hash_of(code)], |row| {
                Ok((row.get(0)?, row.get(1)?, row.get(2)?))
            })
            .optional()?;
        let Some((link_id, album_id, stored)) = found else {
            return Ok(Opened::Unknown);
        };
        if let Some(stored) = stored
            && !verify(password, &stored)
        {
            return Ok(Opened::NeedsPassword);
        }
        let key = new_token();
        let sql = "INSERT INTO album_keys (key_hash, link_id, expires_at) VALUES (?1, ?2, unixepoch() + 86400)";
        self.conn.execute(sql, params![hash_of(&key), link_id])?;
        Ok(Opened::Album { album_id, key })
    }

    /// Albumul cheii, dacă și cheia, și linkul ei încă merg.
    pub fn album_of_key(&self, key: &str) -> anyhow::Result<Option<i64>> {
        let sql = "SELECT l.album_id FROM album_keys k JOIN album_links l ON l.id = k.link_id
                   WHERE k.key_hash = ?1 AND k.expires_at > unixepoch() AND l.expires_at > unixepoch()";
        let found = self
            .conn
            .query_row(sql, params![hash_of(key)], |row| row.get(0))
            .optional()?;
        Ok(found)
    }
}
