//! Linkurile pentru invitați: un editor dă cuiva fără cont un singur film (sau un
//! episod), pentru câteva zile. Linkul arată doar acel fișier, cu subtitrările
//! lui, și nu mai merge după `expires_at` sau după retragere. În `accounts.db`
//! stă doar hash-ul codului, ca la sesiuni.

use rusqlite::{OptionalExtension, params};
use serde::Serialize;

use crate::accounts::Accounts;
use crate::password::new_token;
use crate::sessions::hash_of;

pub const SCHEMA: &str = "CREATE TABLE IF NOT EXISTS shares (
    id          INTEGER PRIMARY KEY,
    code_hash   TEXT NOT NULL UNIQUE,
    file_id     TEXT NOT NULL,
    made_by     TEXT NOT NULL,
    expires_at  INTEGER NOT NULL
)";

#[derive(Debug, Serialize)]
pub struct Share {
    pub id: i64,
    pub file_id: String,
    pub made_by: String,
    pub expires: String,
}

impl Accounts {
    pub fn new_share(&self, file_id: &str, made_by: &str, days: i64) -> anyhow::Result<String> {
        let code = new_token();
        let sql = "INSERT INTO shares (code_hash, file_id, made_by, expires_at)
                   VALUES (?1, ?2, ?3, unixepoch() + ?4 * 86400)";
        let values = params![hash_of(&code), file_id, made_by, days];
        self.conn.execute(sql, values)?;
        Ok(code)
    }

    /// Fișierul linkului, dacă linkul încă merge.
    pub fn shared_file(&self, code: &str) -> anyhow::Result<Option<String>> {
        let sql = "SELECT file_id FROM shares WHERE code_hash = ?1 AND expires_at > unixepoch()";
        let found = self
            .conn
            .query_row(sql, params![hash_of(code)], |row| row.get(0))
            .optional()?;
        Ok(found)
    }

    /// Cele încă bune; cele expirate se șterg acum.
    pub fn shares(&self) -> anyhow::Result<Vec<Share>> {
        self.conn.execute(
            "DELETE FROM shares WHERE expires_at <= unixepoch()",
            params![],
        )?;
        let sql = "SELECT id, file_id, made_by, datetime(expires_at, 'unixepoch', 'localtime')
                   FROM shares ORDER BY id";
        let mut statement = self.conn.prepare(sql)?;
        let rows = statement.query_map(params![], |row| {
            let (id, file_id, made_by, expires) =
                (row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?);
            Ok(Share {
                id,
                file_id,
                made_by,
                expires,
            })
        })?;
        let mut list = Vec::new();
        for row in rows {
            list.push(row?);
        }
        Ok(list)
    }

    pub fn remove_share(&self, id: i64) -> anyhow::Result<bool> {
        let sql = "DELETE FROM shares WHERE id = ?1";
        Ok(self.conn.execute(sql, params![id])? > 0)
    }
}

#[cfg(test)]
mod tests {
    use crate::accounts::Accounts;

    #[test]
    fn a_share_ends_when_it_expires_or_is_removed() {
        let accounts = Accounts::open_in_memory().unwrap();
        let code = accounts.new_share("abc", "Ana", 3).unwrap();
        assert_eq!(accounts.shared_file(&code).unwrap().as_deref(), Some("abc"));
        let old = accounts.new_share("abc", "Ana", -1).unwrap();
        assert_eq!(accounts.shared_file(&old).unwrap(), None);
        let list = accounts.shares().unwrap();
        assert_eq!(list.len(), 1);
        assert!(accounts.remove_share(list[0].id).unwrap());
        assert_eq!(accounts.shared_file(&code).unwrap(), None);
    }
}
