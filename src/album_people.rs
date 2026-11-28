//! Cu cine e împărțit un album și cine îl poate vedea. Proprietarul îl vede
//! mereu; ceilalți doar dacă sunt în `album_people`. Ștergerea unui album sau a
//! unui cont curăță rândurile lui.

use rusqlite::params;

use crate::accounts::Accounts;

impl Accounts {
    pub fn album_people(&self, album_id: i64) -> anyhow::Result<Vec<i64>> {
        let sql = "SELECT account_id FROM album_people WHERE album_id = ?1 ORDER BY account_id";
        let mut statement = self.conn.prepare(sql)?;
        let rows = statement.query_map(params![album_id], |row| row.get(0))?;
        let mut ids = Vec::new();
        for row in rows {
            ids.push(row?);
        }
        Ok(ids)
    }

    pub fn set_album_people(&self, album_id: i64, ids: &[i64]) -> anyhow::Result<()> {
        let sql = "DELETE FROM album_people WHERE album_id = ?1";
        self.conn.execute(sql, params![album_id])?;
        for id in ids {
            let sql = "INSERT OR IGNORE INTO album_people (album_id, account_id) VALUES (?1, ?2)";
            self.conn.execute(sql, params![album_id, id])?;
        }
        Ok(())
    }

    /// Rândurile albumului, cu pozele și linkurile lui; fișierele le șterge `album_files.rs`.
    pub fn remove_album(&self, album_id: i64) -> anyhow::Result<()> {
        let sql = "DELETE FROM album_keys WHERE link_id IN (SELECT id FROM album_links WHERE album_id = ?1)";
        self.conn.execute(sql, params![album_id])?;
        for table in ["album_links", "album_people", "photos"] {
            let sql = format!("DELETE FROM {table} WHERE album_id = ?1");
            self.conn.execute(&sql, params![album_id])?;
        }
        self.conn
            .execute("DELETE FROM albums WHERE id = ?1", params![album_id])?;
        Ok(())
    }

    /// Albumele unui cont, de șters odată cu el.
    pub fn owned_albums(&self, account_id: i64) -> anyhow::Result<Vec<i64>> {
        let sql = "SELECT id FROM albums WHERE owner_id = ?1";
        let mut statement = self.conn.prepare(sql)?;
        let rows = statement.query_map(params![account_id], |row| row.get(0))?;
        let mut ids = Vec::new();
        for row in rows {
            ids.push(row?);
        }
        Ok(ids)
    }
}
