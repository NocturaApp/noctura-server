//! O parolă nouă pentru un cont (cineva și-a uitat parola). Sesiunile vechi ale
//! contului se închid, ca cine știa parola veche să nu rămână logat.

use rusqlite::params;

use crate::accounts::Accounts;
use crate::password::hash;
use crate::rules::{MIN_PASSWORD, Refused};

impl Accounts {
    pub fn set_password(&self, id: i64, password: &str) -> anyhow::Result<()> {
        if password.chars().count() < MIN_PASSWORD {
            return Err(Refused::ShortPassword.into());
        }
        let sql = "UPDATE accounts SET password_hash = ?1 WHERE id = ?2";
        self.conn.execute(sql, params![hash(password)?, id])?;
        self.conn
            .execute("DELETE FROM sessions WHERE account_id = ?1", params![id])?;
        Ok(())
    }
}
