//! Albumele de poze, în `accounts.db`. Un album e al contului care l-a făcut;
//! îl mai văd doar conturile cu care l-a împărțit (`album_people.rs`) și cine are
//! un link al lui (`album_links.rs`). Nici administratorul nu vede albumele
//! private ale altora: sunt pozele lor de familie.

use rusqlite::{OptionalExtension, params};
use serde::Serialize;

use crate::accounts::Accounts;

/// Un album din listă: al cui e, câte poze are și care e prima (coperta).
#[derive(Clone, Debug, Serialize)]
pub struct Album {
    pub id: i64,
    pub name: String,
    pub owner_id: i64,
    pub owner: String,
    pub count: i64,
    pub cover: Option<i64>,
}

const COLUMNS: &str = "SELECT a.id, a.name, a.owner_id, coalesce(o.name, ''),
    (SELECT count(*) FROM photos p WHERE p.album_id = a.id),
    (SELECT min(p.id) FROM photos p WHERE p.album_id = a.id)
    FROM albums a LEFT JOIN accounts o ON o.id = a.owner_id";

impl Accounts {
    pub fn add_album(&self, owner_id: i64, name: &str) -> anyhow::Result<i64> {
        let sql = "INSERT INTO albums (owner_id, name) VALUES (?1, ?2)";
        self.conn.execute(sql, params![owner_id, name.trim()])?;
        Ok(self.conn.last_insert_rowid())
    }

    /// Albumele pe care le vede contul: ale lui și cele împărțite cu el.
    pub fn albums_for(&self, account_id: i64) -> anyhow::Result<Vec<Album>> {
        let sql = format!(
            "{COLUMNS} WHERE a.owner_id = ?1 OR a.id IN
             (SELECT album_id FROM album_people WHERE account_id = ?1) ORDER BY a.id DESC"
        );
        let mut statement = self.conn.prepare(&sql)?;
        let rows = statement.query_map(params![account_id], album_of)?;
        let mut list = Vec::new();
        for row in rows {
            list.push(row?);
        }
        Ok(list)
    }

    pub fn album(&self, id: i64) -> anyhow::Result<Option<Album>> {
        let sql = format!("{COLUMNS} WHERE a.id = ?1");
        Ok(self
            .conn
            .query_row(&sql, params![id], album_of)
            .optional()?)
    }
}

fn album_of(row: &rusqlite::Row) -> rusqlite::Result<Album> {
    Ok(Album {
        id: row.get(0)?,
        name: row.get(1)?,
        owner_id: row.get(2)?,
        owner: row.get(3)?,
        count: row.get(4)?,
        cover: row.get(5)?,
    })
}
