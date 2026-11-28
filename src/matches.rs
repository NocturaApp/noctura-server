//! Răspunsurile Cinemeta, ținute minte în `server/matches.db`, ca o repornire să
//! nu caute din nou toată biblioteca. Un titlu negăsit se mai încearcă după o
//! săptămână: poate între timp a apărut în Cinemeta.

use std::path::Path;

use rusqlite::{Connection, OptionalExtension, params};

use crate::cinemeta::Match;

const SCHEMA: &str = "CREATE TABLE IF NOT EXISTS matches (
    kind        TEXT NOT NULL,
    title       TEXT NOT NULL,
    year        INTEGER NOT NULL,
    imdb_id     TEXT,
    name        TEXT,
    poster      TEXT,
    checked_at  INTEGER NOT NULL DEFAULT (unixepoch()),
    PRIMARY KEY (kind, title, year)
)";

const RETRY_MISSES: i64 = 7 * 24 * 3600;

pub struct Matches {
    conn: Connection,
}

/// Ce știm despre un titlu: găsit, sigur negăsit, sau încă necăutat.
pub enum Known {
    Found(Match),
    Missing,
    Unknown,
}

impl Matches {
    pub fn open(path: &Path) -> anyhow::Result<Matches> {
        if let Some(folder) = path.parent() {
            std::fs::create_dir_all(folder)?;
        }
        let conn = Connection::open(path)?;
        conn.execute_batch(SCHEMA)?;
        Ok(Matches { conn })
    }

    pub fn get(&self, kind: &str, title: &str, year: Option<u16>) -> anyhow::Result<Known> {
        let sql = "SELECT imdb_id, name, poster, checked_at >= unixepoch() - ?4 FROM matches
                   WHERE kind = ?1 AND title = ?2 AND year = ?3";
        let key = title.to_lowercase();
        let row = self
            .conn
            .query_row(
                sql,
                params![kind, key, year.unwrap_or(0), RETRY_MISSES],
                |row| {
                    let id: Option<String> = row.get(0)?;
                    let name: Option<String> = row.get(1)?;
                    let poster: Option<String> = row.get(2)?;
                    let fresh: bool = row.get(3)?;
                    Ok((id, name, poster, fresh))
                },
            )
            .optional()?;
        let known = match row {
            None => Known::Unknown,
            Some((Some(imdb_id), name, poster, _)) => Known::Found(Match {
                imdb_id,
                name: name.unwrap_or_default(),
                poster: poster.unwrap_or_default(),
            }),
            Some((None, _, _, true)) => Known::Missing,
            Some((None, _, _, false)) => Known::Unknown,
        };
        Ok(known)
    }

    pub fn save(
        &self,
        kind: &str,
        title: &str,
        year: Option<u16>,
        found: Option<&Match>,
    ) -> anyhow::Result<()> {
        let sql = "INSERT OR REPLACE INTO matches (kind, title, year, imdb_id, name, poster)
                   VALUES (?1, ?2, ?3, ?4, ?5, ?6)";
        let key = title.to_lowercase();
        let (id, name, poster) = match found {
            Some(found) => (Some(&found.imdb_id), Some(&found.name), Some(&found.poster)),
            None => (None, None, None),
        };
        self.conn
            .execute(sql, params![kind, key, year.unwrap_or(0), id, name, poster])?;
        Ok(())
    }
}
