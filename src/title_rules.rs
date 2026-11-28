//! Biblioteca și vârsta unui titlu, puse de un editor. Cheia e folderul de sus al
//! fișierului („Sintel (2010)”, „Breaking Bad”): rămâne aceeași când titlul
//! primește alt id din Cinemeta și cuprinde toate episoadele unui serial.

use std::collections::HashMap;

use rusqlite::params;
use serde::{Deserialize, Serialize};

use crate::accounts::Accounts;

#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Serialize)]
pub struct Rule {
    pub library: Option<i64>,
    /// Vârsta de la care e potrivit (7, 12, 15, 18); `None` = neîncadrat.
    pub age: Option<u8>,
}

/// „Sintel (2010)/Sintel (2010).mp4” dă „Sintel (2010)”; un fișier fără folder, pe el.
pub fn top_folder(path: &str) -> &str {
    path.split('/').next().unwrap_or(path)
}

impl Accounts {
    pub fn title_rules(&self) -> anyhow::Result<HashMap<String, Rule>> {
        let mut query = self
            .conn
            .prepare("SELECT folder, library_id, age FROM title_rules")?;
        let rows = query.query_map([], |row| {
            let rule = Rule {
                library: row.get(1)?,
                age: row.get(2)?,
            };
            Ok((row.get(0)?, rule))
        })?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    pub fn set_title_rule(&self, folder: &str, rule: Rule) -> anyhow::Result<()> {
        self.conn.execute(
            "INSERT OR REPLACE INTO title_rules (folder, library_id, age) VALUES (?1, ?2, ?3)",
            params![folder, rule.library, rule.age],
        )?;
        Ok(())
    }
}
