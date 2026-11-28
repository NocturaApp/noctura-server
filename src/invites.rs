//! Invitațiile: un administrator face un link cu rolul deja ales, iar cine îl
//! primește își alege numele și parola. Altfel nimeni nu-și face singur cont.
//! Un link merge o singură dată și cel mult `DAYS` zile. Ca la sesiuni, în
//! `accounts.db` stă doar hash-ul codului.

use rusqlite::{OptionalExtension, params};
use serde::Serialize;

use crate::account_roles::role_of;
use crate::accounts::{Account, Accounts};
use crate::password::new_token;
use crate::roles::Role;
use crate::sessions::hash_of;

pub const DAYS: i64 = 7;

pub const SCHEMA: &str = "CREATE TABLE IF NOT EXISTS invites (
    id          INTEGER PRIMARY KEY,
    code_hash   TEXT NOT NULL UNIQUE,
    role        TEXT NOT NULL,
    made_by     TEXT NOT NULL,
    expires_at  INTEGER NOT NULL
)";

/// Pentru pagina „Conturi”: codul nu se mai poate arăta, doar cine și până când.
#[derive(Debug, Serialize)]
pub struct Invite {
    pub id: i64,
    pub role: Role,
    pub made_by: String,
    /// Ora locală a serverului, „2026-12-05 14:02:10”.
    pub expires: String,
}

impl Accounts {
    pub fn new_invite(&self, role: Role, made_by: &str) -> anyhow::Result<String> {
        let code = new_token();
        let sql = "INSERT INTO invites (code_hash, role, made_by, expires_at)
                   VALUES (?1, ?2, ?3, unixepoch() + ?4 * 86400)";
        let values = params![hash_of(&code), role.as_str(), made_by, DAYS];
        self.conn.execute(sql, values)?;
        Ok(code)
    }

    /// Rolul invitației, dacă linkul încă merge.
    pub fn invite_role(&self, code: &str) -> anyhow::Result<Option<Role>> {
        let sql = "SELECT role FROM invites WHERE code_hash = ?1 AND expires_at > unixepoch()";
        let found: Option<String> = self
            .conn
            .query_row(sql, params![hash_of(code)], |row| row.get(0))
            .optional()?;
        Ok(found.map(|text| role_of(&text)))
    }

    /// Contul nou și sfârșitul invitației, împreună: un link folosit nu mai merge.
    /// `None` dacă linkul nu (mai) merge; un nume sau o parolă proastă dă `Refused`.
    pub fn use_invite(
        &self,
        code: &str,
        name: &str,
        password: &str,
    ) -> anyhow::Result<Option<Account>> {
        let Some(role) = self.invite_role(code)? else {
            return Ok(None);
        };
        let account = self.add_with_role(name, password, role)?;
        let sql = "DELETE FROM invites WHERE code_hash = ?1";
        self.conn.execute(sql, params![hash_of(code)])?;
        Ok(Some(account))
    }
}
