//! Conturile serverului de acasă, într-un fișier SQLite separat de bibliotecă
//! (`Noctura/server/accounts.db`): numele și hash-ul parolei. Istoricul fiecărui
//! cont stă în biblioteca lui (vezi `user_library.rs`), nu aici. Tot aici stau
//! și sesiunile de login (vezi `sessions.rs`).

use std::path::Path;

use rusqlite::{Connection, OptionalExtension, params};

use crate::password::{hash, verify};
use crate::rules::{Refused, check};
use crate::{addon_tokens, sessions};

const SCHEMA: &str = "CREATE TABLE IF NOT EXISTS accounts (
    id             INTEGER PRIMARY KEY,
    name           TEXT NOT NULL UNIQUE COLLATE NOCASE,
    password_hash  TEXT NOT NULL,
    created_at     TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now'))
)";

#[derive(Clone, Debug, PartialEq)]
pub struct Account {
    pub id: i64,
    pub name: String,
}

pub struct Accounts {
    /// Și pentru `sessions.rs`, care ține sesiunile în același fișier.
    pub(crate) conn: Connection,
}

impl Accounts {
    pub fn open(path: &Path) -> anyhow::Result<Accounts> {
        if let Some(folder) = path.parent() {
            std::fs::create_dir_all(folder)?;
        }
        let conn = Connection::open(path)?;
        Accounts::with_tables(conn)
    }

    /// Doar în memorie, pentru teste.
    pub fn open_in_memory() -> anyhow::Result<Accounts> {
        Accounts::with_tables(Connection::open_in_memory()?)
    }

    fn with_tables(conn: Connection) -> anyhow::Result<Accounts> {
        conn.execute_batch(SCHEMA)?;
        conn.execute_batch(sessions::SCHEMA)?;
        conn.execute_batch(addon_tokens::SCHEMA)?;
        Ok(Accounts { conn })
    }

    /// Un cont nou. Un nume sau o parolă nepotrivită dă eroarea `Refused`.
    pub fn add(&self, name: &str, password: &str) -> anyhow::Result<Account> {
        let name = name.trim();
        check(name, password)?;
        if self.id_of(name)?.is_some() {
            return Err(Refused::Taken.into());
        }
        self.conn.execute(
            "INSERT INTO accounts (name, password_hash) VALUES (?1, ?2)",
            params![name, hash(password)?],
        )?;
        let id = self.conn.last_insert_rowid();
        Ok(Account {
            id,
            name: name.to_string(),
        })
    }

    /// Contul pleacă împreună cu sesiunile și cheia Stremio, ca nimeni să nu mai intre cu ele.
    pub fn remove(&self, id: i64) -> anyhow::Result<()> {
        self.conn
            .execute("DELETE FROM sessions WHERE account_id = ?1", params![id])?;
        self.conn.execute(
            "DELETE FROM addon_tokens WHERE account_id = ?1",
            params![id],
        )?;
        self.conn
            .execute("DELETE FROM accounts WHERE id = ?1", params![id])?;
        Ok(())
    }

    pub fn list(&self) -> anyhow::Result<Vec<Account>> {
        let mut query = self
            .conn
            .prepare("SELECT id, name FROM accounts ORDER BY name COLLATE NOCASE")?;
        let rows = query.query_map(params![], |row| {
            Ok(Account {
                id: row.get(0)?,
                name: row.get(1)?,
            })
        })?;
        let mut list = Vec::new();
        for row in rows {
            list.push(row?);
        }
        Ok(list)
    }

    /// Contul cu id-ul dat, dacă (încă) există.
    pub fn find(&self, id: i64) -> anyhow::Result<Option<Account>> {
        let name: Option<String> = self
            .conn
            .query_row(
                "SELECT name FROM accounts WHERE id = ?1",
                params![id],
                |row| row.get(0),
            )
            .optional()?;
        Ok(name.map(|name| Account { id, name }))
    }

    /// Contul, dacă numele și parola se potrivesc. Și pentru un nume necunoscut
    /// facem un hash, ca durata răspunsului să nu spună ce nume există.
    pub fn check(&self, name: &str, password: &str) -> anyhow::Result<Option<Account>> {
        let found: Option<(i64, String, String)> = self
            .conn
            .query_row(
                "SELECT id, name, password_hash FROM accounts WHERE name = ?1",
                params![name.trim()],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            )
            .optional()?;
        let Some((id, name, stored)) = found else {
            hash(password)?;
            return Ok(None);
        };
        match verify(password, &stored) {
            true => Ok(Some(Account { id, name })),
            false => Ok(None),
        }
    }

    /// Hash-ul păstrat, ca testele să vadă că parola nu e în clar.
    #[cfg(test)]
    pub fn stored_hash(&self, name: &str) -> anyhow::Result<String> {
        let sql = "SELECT password_hash FROM accounts WHERE name = ?1";
        Ok(self.conn.query_row(sql, params![name], |row| row.get(0))?)
    }

    fn id_of(&self, name: &str) -> anyhow::Result<Option<i64>> {
        let id = self
            .conn
            .query_row(
                "SELECT id FROM accounts WHERE name = ?1",
                params![name],
                |row| row.get(0),
            )
            .optional()?;
        Ok(id)
    }
}
