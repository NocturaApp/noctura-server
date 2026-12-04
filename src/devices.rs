//! Dispozitivele Noctura legate de server, ca la Netflix pe televizor: serverul
//! dă un cod scurt, valabil `CODE_LIFE`, iar aplicația de pe alt dispozitiv îl
//! scrie o dată și primește o cheie a ei. Codul nu ține de niciun cont: toate
//! dispozitivele legate văd aceleași profiluri (`sync_store.rs`). În
//! `accounts.db` păstrăm doar hash-ul cheii; scos din listă, dispozitivul nu
//! mai trece din acel moment.

use rusqlite::{OptionalExtension, params};
use serde::Serialize;

use argon2::password_hash::rand_core::{OsRng, RngCore};

use crate::accounts::Accounts;
use crate::password::new_token;
use crate::sessions::hash_of;

pub const SCHEMA: &str = "CREATE TABLE IF NOT EXISTS pair_codes (
    code        TEXT PRIMARY KEY,
    expires_at  INTEGER NOT NULL
);
CREATE TABLE IF NOT EXISTS devices (
    id          INTEGER PRIMARY KEY,
    name        TEXT NOT NULL,
    token_hash  TEXT NOT NULL UNIQUE,
    created_at  INTEGER NOT NULL DEFAULT (unixepoch())
)";

/// Cât timp merge un cod, în secunde.
pub const CODE_LIFE: i64 = 10 * 60;
/// Fără 0/O și 1/I, ca un cod citit de pe ecran să nu fie scris greșit. Cu 8
/// semne din 32 sunt 10^12 coduri: unul nu se poate ghici în 10 minute.
const LETTERS: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";
const CODE_LEN: usize = 8;

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Device {
    pub id: i64,
    pub name: String,
    /// Secunde de la 1970.
    pub created_at: i64,
}

impl Accounts {
    /// Un cod nou, de forma `ABCD-EFGH`; codurile expirate pleacă acum.
    pub fn new_pair_code(&self, now: i64) -> anyhow::Result<String> {
        self.conn.execute(
            "DELETE FROM pair_codes WHERE expires_at <= ?1",
            params![now],
        )?;
        let mut code = String::new();
        for _ in 0..CODE_LEN {
            let index = OsRng.next_u32() as usize % LETTERS.len();
            code.push(LETTERS[index] as char);
        }
        self.conn.execute(
            "INSERT OR REPLACE INTO pair_codes VALUES (?1, ?2)",
            params![code, now + CODE_LIFE],
        )?;
        Ok(format!("{}-{}", &code[..4], &code[4..]))
    }

    /// Codul bun se folosește o singură dată și dă cheia dispozitivului; altfel `None`.
    pub fn pair_device(&self, code: &str, name: &str, now: i64) -> anyhow::Result<Option<String>> {
        let code = plain_code(code);
        let removed = self.conn.execute(
            "DELETE FROM pair_codes WHERE code = ?1 AND expires_at > ?2",
            params![code, now],
        )?;
        if removed == 0 {
            return Ok(None);
        }
        let token = new_token();
        let name: String = name.trim().chars().take(60).collect();
        self.conn.execute(
            "INSERT INTO devices (name, token_hash) VALUES (?1, ?2)",
            params![name, hash_of(&token)],
        )?;
        Ok(Some(token))
    }

    /// Dispozitivul cheii; unul scos din listă nu mai trece.
    pub fn device_of(&self, token: &str) -> anyhow::Result<Option<i64>> {
        let sql = "SELECT id FROM devices WHERE token_hash = ?1";
        let found = self
            .conn
            .query_row(sql, params![hash_of(token)], |row| row.get(0))
            .optional()?;
        Ok(found)
    }

    pub fn devices(&self) -> anyhow::Result<Vec<Device>> {
        let mut statement = self
            .conn
            .prepare("SELECT id, name, created_at FROM devices ORDER BY id")?;
        let rows = statement.query_map([], |row| {
            Ok(Device {
                id: row.get(0)?,
                name: row.get(1)?,
                created_at: row.get(2)?,
            })
        })?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    /// `true` dacă dispozitivul era în listă.
    pub fn remove_device(&self, id: i64) -> anyhow::Result<bool> {
        let removed = self
            .conn
            .execute("DELETE FROM devices WHERE id = ?1", params![id])?;
        Ok(removed > 0)
    }
}

/// Omul poate scrie codul cu litere mici, cu spații sau fără liniuță.
fn plain_code(code: &str) -> String {
    let mut plain = String::new();
    for letter in code.chars() {
        if letter.is_ascii_alphanumeric() {
            plain.push(letter.to_ascii_uppercase());
        }
    }
    plain
}
