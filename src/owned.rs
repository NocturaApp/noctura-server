//! Cine a pus fiecare fișier și cât de mare e, pentru cota de spațiu a contului
//! (`limits.rs`). Se scrie la „Publică” și se șterge odată cu fișierul.

use axum::http::StatusCode;
use rusqlite::params;

use crate::accounts::Accounts;
use crate::upload_place::Refusal;

impl Accounts {
    pub fn own(&self, path: &str, account_id: i64, size: u64) -> anyhow::Result<()> {
        self.conn.execute(
            "INSERT OR REPLACE INTO owned (path, account_id, size) VALUES (?1, ?2, ?3)",
            params![path, account_id, size as i64],
        )?;
        Ok(())
    }

    pub fn disown(&self, path: &str) -> anyhow::Result<()> {
        self.conn
            .execute("DELETE FROM owned WHERE path = ?1", params![path])?;
        Ok(())
    }

    /// Octeții puși de cont până acum.
    pub fn used_by(&self, account_id: i64) -> anyhow::Result<u64> {
        let sql = "SELECT COALESCE(SUM(size), 0) FROM owned WHERE account_id = ?1";
        let used: i64 = self
            .conn
            .query_row(sql, params![account_id], |row| row.get(0))?;
        Ok(used.max(0) as u64)
    }

    /// 413 „quota” dacă încă `adding` octeți ar trece peste cota contului.
    pub fn check_quota(&self, account_id: i64, adding: u64) -> Result<(), Refusal> {
        let over = || -> anyhow::Result<bool> {
            let Some(quota_mb) = self.limits(account_id)?.quota_mb else {
                return Ok(false);
            };
            Ok(self.used_by(account_id)? + adding > u64::from(quota_mb) * 1024 * 1024)
        };
        match over() {
            Ok(false) => Ok(()),
            Ok(true) => Err((StatusCode::PAYLOAD_TOO_LARGE, "quota")),
            Err(error) => {
                eprintln!("noctura-server: nu pot citi cota: {error:#}");
                Err((StatusCode::INTERNAL_SERVER_ERROR, "notDone"))
            }
        }
    }
}
