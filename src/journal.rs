//! Jurnalul schimbărilor din bibliotecă, în `accounts.db`: cine a publicat, a
//! schimbat potrivirea sau a șters un film, și când. Ține minte numele contului,
//! nu id-ul, ca rândurile să se poată citi și după ce contul a fost șters.

use rusqlite::params;
use serde::Serialize;

use crate::accounts::{Account, Accounts};
use crate::state::State;

pub const SCHEMA: &str = "CREATE TABLE IF NOT EXISTS journal (
    id       INTEGER PRIMARY KEY,
    at       INTEGER NOT NULL DEFAULT (unixepoch()),
    account  TEXT NOT NULL,
    action   TEXT NOT NULL,
    what     TEXT NOT NULL
)";

#[derive(Debug, PartialEq, Serialize)]
pub struct Line {
    /// Ora locală a serverului, „2026-11-28 14:02:10”.
    pub at: String,
    pub account: String,
    pub action: String,
    pub what: String,
}

impl Accounts {
    pub fn note(&self, account: &str, action: &str, what: &str) -> anyhow::Result<()> {
        let sql = "INSERT INTO journal (account, action, what) VALUES (?1, ?2, ?3)";
        self.conn.execute(sql, params![account, action, what])?;
        Ok(())
    }

    /// Ultimele `count` rânduri, cel mai vechi primul, ca într-un terminal.
    pub fn journal(&self, count: i64) -> anyhow::Result<Vec<Line>> {
        let sql = "SELECT datetime(at, 'unixepoch', 'localtime'), account, action, what
                   FROM (SELECT * FROM journal ORDER BY id DESC LIMIT ?1) ORDER BY id";
        let mut statement = self.conn.prepare(sql)?;
        let rows = statement.query_map(params![count], |row| {
            Ok(Line {
                at: row.get(0)?,
                account: row.get(1)?,
                action: row.get(2)?,
                what: row.get(3)?,
            })
        })?;
        let mut lines = Vec::new();
        for line in rows {
            lines.push(line?);
        }
        Ok(lines)
    }
}

impl State {
    /// Un jurnal care nu se poate scrie nu oprește schimbarea, care s-a făcut deja.
    pub fn note(&self, account: &Account, action: &str, what: &str) {
        let Some(accounts) = self.accounts() else {
            return;
        };
        if let Err(error) = accounts.note(&account.name, action, what) {
            eprintln!("noctura-server: nu pot scrie în jurnal: {error:#}");
        }
    }
}
