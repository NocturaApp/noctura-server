//! Pozele unui album, în `accounts.db`: numele dat la încărcare, mărimea și ce
//! s-a citit din EXIF (data și camera). Fișierele stau pe disc (`album_files.rs`).

use rusqlite::{OptionalExtension, params};
use serde::Serialize;

use crate::accounts::Accounts;

#[derive(Clone, Debug, Serialize)]
pub struct Photo {
    pub id: i64,
    pub album_id: i64,
    pub name: String,
    #[serde(skip)]
    pub ext: String,
    pub size: i64,
    pub width: u32,
    pub height: u32,
    pub taken: Option<String>,
    pub camera: Option<String>,
}

const COLUMNS: &str =
    "SELECT id, album_id, name, ext, size, width, height, taken, camera FROM photos";

impl Accounts {
    /// Rândul pozei noi; `photo.id` se ignoră, id-ul vine din bază.
    pub fn add_photo(&self, photo: &Photo) -> anyhow::Result<i64> {
        let sql = "INSERT INTO photos (album_id, name, ext, size, width, height, taken, camera)
                   VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)";
        let p = photo;
        let values = params![
            p.album_id, p.name, p.ext, p.size, p.width, p.height, p.taken, p.camera
        ];
        self.conn.execute(sql, values)?;
        Ok(self.conn.last_insert_rowid())
    }

    /// Pozele albumului, în ordinea în care s-au făcut (cele fără dată la urmă).
    pub fn photos(&self, album_id: i64) -> anyhow::Result<Vec<Photo>> {
        let sql = format!("{COLUMNS} WHERE album_id = ?1 ORDER BY taken IS NULL, taken, id");
        let mut statement = self.conn.prepare(&sql)?;
        let rows = statement.query_map(params![album_id], photo_of)?;
        let mut list = Vec::new();
        for row in rows {
            list.push(row?);
        }
        Ok(list)
    }

    pub fn photo(&self, id: i64) -> anyhow::Result<Option<Photo>> {
        let sql = format!("{COLUMNS} WHERE id = ?1");
        Ok(self
            .conn
            .query_row(&sql, params![id], photo_of)
            .optional()?)
    }

    /// Mărimea și EXIF-ul, aflate după ce s-au făcut miniaturile.
    pub fn update_photo(&self, photo: &Photo) -> anyhow::Result<()> {
        let sql =
            "UPDATE photos SET width = ?2, height = ?3, taken = ?4, camera = ?5 WHERE id = ?1";
        let p = photo;
        self.conn
            .execute(sql, params![p.id, p.width, p.height, p.taken, p.camera])?;
        Ok(())
    }

    pub fn remove_photo(&self, id: i64) -> anyhow::Result<()> {
        self.conn
            .execute("DELETE FROM photos WHERE id = ?1", params![id])?;
        Ok(())
    }
}

fn photo_of(row: &rusqlite::Row) -> rusqlite::Result<Photo> {
    Ok(Photo {
        id: row.get(0)?,
        album_id: row.get(1)?,
        name: row.get(2)?,
        ext: row.get(3)?,
        size: row.get(4)?,
        width: row.get(5)?,
        height: row.get(6)?,
        taken: row.get(7)?,
        camera: row.get(8)?,
    })
}
