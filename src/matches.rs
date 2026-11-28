//! Răspunsurile Cinemeta, ținute minte în `server/matches.db`, ca o repornire să
//! nu caute din nou toată biblioteca. Un titlu negăsit se mai încearcă după o
//! săptămână: poate între timp a apărut în Cinemeta. Anul găsit (`found_year`)
//! a venit mai târziu; fișierele mai vechi primesc coloana în `matches_year.rs`.

use std::path::Path;

use rusqlite::{Connection, OptionalExtension, params};

use crate::cinemeta::Match;
use crate::matches_year::add_year_column;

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
        add_year_column(&conn)?;
        Ok(Matches { conn })
    }

    pub fn get(&self, kind: &str, title: &str, year: Option<u16>) -> anyhow::Result<Known> {
        let sql = "SELECT imdb_id, name, poster, checked_at >= unixepoch() - ?4, found_year
                   FROM matches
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
                    let found_year: Option<u16> = row.get(4)?;
                    Ok((id, name, poster, fresh, found_year))
                },
            )
            .optional()?;
        let known = match row {
            None => Known::Unknown,
            Some((Some(imdb_id), name, poster, _, found_year)) => Known::Found(Match {
                imdb_id,
                name: name.unwrap_or_default(),
                poster: poster.unwrap_or_default(),
                year: found_year,
            }),
            Some((None, _, _, true, _)) => Known::Missing,
            Some((None, _, _, false, _)) => Known::Unknown,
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
        let sql = "INSERT OR REPLACE INTO matches
                   (kind, title, year, imdb_id, name, poster, found_year)
                   VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)";
        let key = title.to_lowercase();
        let (id, name, poster, found_year) = match found {
            Some(found) => (
                Some(&found.imdb_id),
                Some(&found.name),
                Some(&found.poster),
                found.year,
            ),
            None => (None, None, None, None),
        };
        let values = params![kind, key, year.unwrap_or(0), id, name, poster, found_year];
        self.conn.execute(sql, values)?;
        Ok(())
    }
}
