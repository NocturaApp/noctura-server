//! Linkurile unui album pentru oameni fără cont, cu expirare și parolă opțională:
//! facerea, lista și retragerea lor. Deschiderea și cheile sunt în
//! `album_link_keys.rs`. Ca la sesiuni, în bază stau doar hash-uri.

use rusqlite::params;
use serde::Serialize;

use crate::accounts::Accounts;
use crate::password::{hash, new_token};
use crate::sessions::hash_of;

#[derive(Debug, Serialize)]
pub struct AlbumLink {
    pub id: i64,
    pub expires: String,
    pub password: bool,
}

impl Accounts {
    pub fn new_album_link(
        &self,
        album_id: i64,
        days: i64,
        password: Option<&str>,
    ) -> anyhow::Result<String> {
        let code = new_token();
        let password_hash = match password {
            Some(password) => Some(hash(password)?),
            None => None,
        };
        let sql = "INSERT INTO album_links (code_hash, album_id, password_hash, expires_at)
                   VALUES (?1, ?2, ?3, unixepoch() + ?4 * 86400)";
        self.conn
            .execute(sql, params![hash_of(&code), album_id, password_hash, days])?;
        Ok(code)
    }

    pub fn album_links(&self, album_id: i64) -> anyhow::Result<Vec<AlbumLink>> {
        let sql =
            "SELECT id, datetime(expires_at, 'unixepoch', 'localtime'), password_hash IS NOT NULL
                   FROM album_links WHERE album_id = ?1 AND expires_at > unixepoch() ORDER BY id";
        let mut statement = self.conn.prepare(sql)?;
        let rows = statement.query_map(params![album_id], |row| {
            Ok(AlbumLink {
                id: row.get(0)?,
                expires: row.get(1)?,
                password: row.get(2)?,
            })
        })?;
        let mut list = Vec::new();
        for row in rows {
            list.push(row?);
        }
        Ok(list)
    }

    pub fn remove_album_link(&self, album_id: i64, id: i64) -> anyhow::Result<bool> {
        self.conn
            .execute("DELETE FROM album_keys WHERE link_id = ?1", params![id])?;
        let sql = "DELETE FROM album_links WHERE id = ?1 AND album_id = ?2";
        Ok(self.conn.execute(sql, params![id, album_id])? > 0)
    }
}
