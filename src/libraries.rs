//! Bibliotecile serverului, de pildă „Filme”, „Copii”: un titlu stă în cel mult
//! una (`title_rules.rs`), iar un cont vede doar bibliotecile primite. Titlurile
//! fără bibliotecă le vede oricine are cont, ca pe un server de dinainte.

use rusqlite::params;
use serde::Serialize;

use crate::accounts::Accounts;

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Library {
    pub id: i64,
    pub name: String,
}

impl Accounts {
    pub fn libraries(&self) -> anyhow::Result<Vec<Library>> {
        let mut query = self
            .conn
            .prepare("SELECT id, name FROM libraries ORDER BY name")?;
        let rows = query.query_map([], |row| {
            Ok(Library {
                id: row.get(0)?,
                name: row.get(1)?,
            })
        })?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    /// `None` dacă numele e gol sau există deja.
    pub fn add_library(&self, name: &str) -> anyhow::Result<Option<Library>> {
        let name = name.trim();
        let sql = "INSERT OR IGNORE INTO libraries (name) VALUES (?1)";
        if name.is_empty() || self.conn.execute(sql, params![name])? == 0 {
            return Ok(None);
        }
        let id = self.conn.last_insert_rowid();
        Ok(Some(Library {
            id,
            name: name.to_string(),
        }))
    }

    /// Titlurile ei rămân fără bibliotecă, deci le vede din nou oricine.
    pub fn remove_library(&self, id: i64) -> anyhow::Result<()> {
        self.conn.execute(
            "DELETE FROM library_access WHERE library_id = ?1",
            params![id],
        )?;
        self.conn.execute(
            "UPDATE title_rules SET library_id = NULL WHERE library_id = ?1",
            params![id],
        )?;
        self.conn
            .execute("DELETE FROM libraries WHERE id = ?1", params![id])?;
        Ok(())
    }

    pub fn account_libraries(&self, account_id: i64) -> anyhow::Result<Vec<i64>> {
        let sql = "SELECT library_id FROM library_access WHERE account_id = ?1 ORDER BY library_id";
        let mut query = self.conn.prepare(sql)?;
        let rows = query.query_map(params![account_id], |row| row.get(0))?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    pub fn set_account_libraries(&self, account_id: i64, ids: &[i64]) -> anyhow::Result<()> {
        self.conn.execute(
            "DELETE FROM library_access WHERE account_id = ?1",
            params![account_id],
        )?;
        for id in ids {
            let sql = "INSERT OR IGNORE INTO library_access (account_id, library_id)
                       SELECT ?1, id FROM libraries WHERE id = ?2";
            self.conn.execute(sql, params![account_id, id])?;
        }
        Ok(())
    }
}
