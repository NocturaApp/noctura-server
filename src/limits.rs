//! Bifele și limitele unui cont, pe lângă rol: limita de vârstă (pentru copii),
//! dacă poate partaja sau descărca și cota de spațiu. Un cont fără rând aici n-are
//! nicio limită, deci serverele de dinainte merg la fel. Tabelele bibliotecilor
//! (`libraries.rs`), ale regulilor pe titlu (`title_rules.rs`) și ale fișierelor
//! cu proprietar (`owned.rs`) se fac tot aici, la deschiderea `accounts.db`.

use rusqlite::{OptionalExtension, params};
use serde::{Deserialize, Serialize};

use crate::accounts::Accounts;

pub const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS limits (
    account_id   INTEGER PRIMARY KEY,
    max_age      INTEGER,
    can_share    INTEGER NOT NULL DEFAULT 1,
    can_download INTEGER NOT NULL DEFAULT 1,
    quota_mb     INTEGER
);
CREATE TABLE IF NOT EXISTS libraries (
    id   INTEGER PRIMARY KEY,
    name TEXT NOT NULL UNIQUE COLLATE NOCASE
);
CREATE TABLE IF NOT EXISTS library_access (
    account_id INTEGER NOT NULL,
    library_id INTEGER NOT NULL,
    PRIMARY KEY (account_id, library_id)
);
CREATE TABLE IF NOT EXISTS title_rules (
    folder     TEXT PRIMARY KEY,
    library_id INTEGER,
    age        INTEGER
);
CREATE TABLE IF NOT EXISTS owned (
    path       TEXT PRIMARY KEY,
    account_id INTEGER NOT NULL,
    size       INTEGER NOT NULL
);";

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
pub struct Limits {
    /// Vede doar titlurile cu vârsta cel mult atât; `None` = fără limită.
    pub max_age: Option<u8>,
    pub can_share: bool,
    pub can_download: bool,
    /// Cât poate încărca, în MB; `None` = fără cotă.
    pub quota_mb: Option<u32>,
}

impl Default for Limits {
    fn default() -> Limits {
        Limits {
            max_age: None,
            can_share: true,
            can_download: true,
            quota_mb: None,
        }
    }
}

impl Accounts {
    pub fn limits(&self, account_id: i64) -> anyhow::Result<Limits> {
        let sql =
            "SELECT max_age, can_share, can_download, quota_mb FROM limits WHERE account_id = ?1";
        let found = self.conn.query_row(sql, params![account_id], |row| {
            Ok(Limits {
                max_age: row.get(0)?,
                can_share: row.get(1)?,
                can_download: row.get(2)?,
                quota_mb: row.get(3)?,
            })
        });
        Ok(found.optional()?.unwrap_or_default())
    }

    pub fn set_limits(&self, account_id: i64, limits: &Limits) -> anyhow::Result<()> {
        self.conn.execute(
            "INSERT OR REPLACE INTO limits (account_id, max_age, can_share, can_download, quota_mb)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![
                account_id,
                limits.max_age,
                limits.can_share,
                limits.can_download,
                limits.quota_mb
            ],
        )?;
        Ok(())
    }
}
