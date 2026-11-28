//! „Unde ai rămas” la filmele serverului, pe cont, în `accounts.db`. Biblioteca
//! contului (`user_library.rs`) știe doar de torrente; aici cheia e id-ul
//! fișierului din catalog, care rămâne același cât timp fișierul nu se mută.

use std::collections::HashMap;

use rusqlite::params;

use crate::accounts::Accounts;

pub const SCHEMA: &str = "CREATE TABLE IF NOT EXISTS own_progress (
    account_id  INTEGER NOT NULL,
    file_id     TEXT NOT NULL,
    position    REAL NOT NULL,
    duration    REAL NOT NULL,
    updated_at  INTEGER NOT NULL DEFAULT (unixepoch()),
    PRIMARY KEY (account_id, file_id)
)";

/// Secunde, ca playerul din pagină.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spot {
    pub position: f64,
    pub duration: f64,
}

impl Spot {
    /// Genericul de final nu contează: la 90% filmul e văzut, ca în pagină.
    pub fn finished(self) -> bool {
        self.duration > 0. && self.position >= self.duration * 0.9
    }
}

impl Accounts {
    pub fn save_spot(&self, account_id: i64, file_id: &str, spot: Spot) -> anyhow::Result<()> {
        let sql = "INSERT OR REPLACE INTO own_progress (account_id, file_id, position, duration)
                   VALUES (?1, ?2, ?3, ?4)";
        let values = params![account_id, file_id, spot.position, spot.duration];
        self.conn.execute(sql, values)?;
        Ok(())
    }

    /// Toate pozițiile contului, după id-ul fișierului.
    pub fn spots(&self, account_id: i64) -> anyhow::Result<HashMap<String, Spot>> {
        let sql = "SELECT file_id, position, duration FROM own_progress WHERE account_id = ?1";
        let mut statement = self.conn.prepare(sql)?;
        let rows = statement.query_map(params![account_id], |row| {
            let spot = Spot {
                position: row.get(1)?,
                duration: row.get(2)?,
            };
            Ok((row.get::<_, String>(0)?, spot))
        })?;
        let mut spots = HashMap::new();
        for row in rows {
            let (file_id, spot) = row?;
            spots.insert(file_id, spot);
        }
        Ok(spots)
    }
}
