//! Conturile serverului de acasă, într-un fișier SQLite separat de bibliotecă
//! (`Noctura/server/accounts.db`): numele și hash-ul parolei. Istoricul fiecărui
//! cont stă în biblioteca lui (vezi `user_library.rs`), nu aici. Tot aici stau
//! și sesiunile de login (vezi `sessions.rs`), rolul contului (`account_roles.rs`)
//! jurnalul schimbărilor din bibliotecă (`journal.rs`), invitațiile (`invites.rs`)
//! linkurile pentru invitați (`shares.rs`), bibliotecile și limitele (`limits.rs`)
//! dispozitivele Noctura legate cu un cod (`devices.rs`) și ce își sincronizează
//! ele (`sync_store.rs`).

use std::path::Path;

use rusqlite::{Connection, OptionalExtension, Row, params};
use serde::Serialize;

use crate::account_roles::{add_role_column, role_of};
use crate::password::{hash, verify};
use crate::roles::Role;
use crate::rules::{Refused, check};
use crate::{
    addon_tokens, albums_schema, devices, invites, journal, limits, own_progress, sessions, shares,
    sync_store,
};

const SCHEMA: &str = "CREATE TABLE IF NOT EXISTS accounts (
    id             INTEGER PRIMARY KEY,
    name           TEXT NOT NULL UNIQUE COLLATE NOCASE,
    password_hash  TEXT NOT NULL,
    created_at     TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now'))
)";

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Account {
    pub id: i64,
    pub name: String,
    pub role: Role,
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
        add_role_column(&conn)?;
        conn.execute_batch(sessions::SCHEMA)?;
        conn.execute_batch(addon_tokens::SCHEMA)?;
        conn.execute_batch(journal::SCHEMA)?;
        conn.execute_batch(own_progress::SCHEMA)?;
        conn.execute_batch(invites::SCHEMA)?;
        conn.execute_batch(shares::SCHEMA)?;
        conn.execute_batch(limits::SCHEMA)?;
        conn.execute_batch(albums_schema::SCHEMA)?;
        conn.execute_batch(devices::SCHEMA)?;
        conn.execute_batch(sync_store::SCHEMA)?;
        Ok(Accounts { conn })
    }

    /// Un cont nou, membru (sau administrator, dacă e primul).
    pub fn add(&self, name: &str, password: &str) -> anyhow::Result<Account> {
        self.add_with_role(name, password, Role::Member)
    }

    /// Un nume sau o parolă nepotrivită dă eroarea `Refused`.
    pub fn add_with_role(&self, name: &str, password: &str, role: Role) -> anyhow::Result<Account> {
        let name = name.trim();
        check(name, password)?;
        if self.id_of(name)?.is_some() {
            return Err(Refused::Taken.into());
        }
        let role = self.role_for_new(role)?;
        self.conn.execute(
            "INSERT INTO accounts (name, password_hash, role) VALUES (?1, ?2, ?3)",
            params![name, hash(password)?, role.as_str()],
        )?;
        let id = self.conn.last_insert_rowid();
        Ok(Account {
            id,
            name: name.to_string(),
            role,
        })
    }

    /// Contul pleacă împreună cu sesiunile și cheia Stremio, ca nimeni să nu mai intre
    /// cu ele, cu pozițiile din filmele serverului și cu ce își sincronizau aplicațiile lui.
    pub fn remove(&self, id: i64) -> anyhow::Result<()> {
        self.conn.execute(
            "DELETE FROM own_progress WHERE account_id = ?1",
            params![id],
        )?;
        self.conn
            .execute("DELETE FROM sessions WHERE account_id = ?1", params![id])?;
        self.conn.execute(
            "DELETE FROM addon_tokens WHERE account_id = ?1",
            params![id],
        )?;
        let tables = ["limits", "library_access", "owned", "album_people"];
        for table in tables {
            let sql = format!("DELETE FROM {table} WHERE account_id = ?1");
            self.conn.execute(&sql, params![id])?;
        }
        self.conn
            .execute("DELETE FROM accounts WHERE id = ?1", params![id])?;
        Ok(())
    }

    pub fn list(&self) -> anyhow::Result<Vec<Account>> {
        let mut query = self
            .conn
            .prepare("SELECT id, name, role FROM accounts ORDER BY name COLLATE NOCASE")?;
        let rows = query.query_map(params![], account_of)?;
        let mut list = Vec::new();
        for row in rows {
            list.push(row?);
        }
        Ok(list)
    }

    /// Contul cu id-ul dat, dacă (încă) există.
    pub fn find(&self, id: i64) -> anyhow::Result<Option<Account>> {
        let sql = "SELECT id, name, role FROM accounts WHERE id = ?1";
        let found = self
            .conn
            .query_row(sql, params![id], account_of)
            .optional()?;
        Ok(found)
    }

    /// Contul, dacă numele și parola se potrivesc. Și pentru un nume necunoscut
    /// facem un hash, ca durata răspunsului să nu spună ce nume există.
    pub fn check(&self, name: &str, password: &str) -> anyhow::Result<Option<Account>> {
        let sql = "SELECT id, name, role, password_hash FROM accounts WHERE name = ?1";
        let found = self
            .conn
            .query_row(sql, params![name.trim()], |row| {
                Ok((account_of(row)?, row.get::<_, String>(3)?))
            })
            .optional()?;
        let Some((account, stored)) = found else {
            hash(password)?;
            return Ok(None);
        };
        match verify(password, &stored) {
            true => Ok(Some(account)),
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

/// Un rând cu `id, name, role`, în ordinea asta.
fn account_of(row: &Row) -> rusqlite::Result<Account> {
    let role: String = row.get(2)?;
    Ok(Account {
        id: row.get(0)?,
        name: row.get(1)?,
        role: role_of(&role),
    })
}
