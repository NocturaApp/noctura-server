//! Cheile add-on-ului Stremio, câte una pe cont. Stremio nu are conturi în
//! protocol, deci cheia stă în adresa manifestului. Ca la sesiuni, în
//! `accounts.db` păstrăm doar hash-ul ei. O cheie nouă o înlocuiește pe cea
//! veche, iar revocarea o șterge: un link copiat nu mai merge din acel moment.

use rusqlite::{OptionalExtension, params};

use crate::accounts::Accounts;
use crate::password::new_token;
use crate::sessions::hash_of;

pub const SCHEMA: &str = "CREATE TABLE IF NOT EXISTS addon_tokens (
    account_id  INTEGER PRIMARY KEY,
    token_hash  TEXT NOT NULL UNIQUE,
    created_at  INTEGER NOT NULL DEFAULT (unixepoch())
)";

impl Accounts {
    /// O cheie nouă pentru cont; cea veche nu mai merge.
    pub fn new_addon_token(&self, account_id: i64) -> anyhow::Result<String> {
        let token = new_token();
        self.conn.execute(
            "INSERT OR REPLACE INTO addon_tokens (account_id, token_hash) VALUES (?1, ?2)",
            params![account_id, hash_of(&token)],
        )?;
        Ok(token)
    }

    /// Contul cheii; o cheie revocată sau a unui cont șters nu mai trece.
    pub fn addon_account(&self, token: &str) -> anyhow::Result<Option<i64>> {
        let sql = "SELECT account_id FROM addon_tokens WHERE token_hash = ?1";
        let found = self
            .conn
            .query_row(sql, params![hash_of(token)], |row| row.get(0))
            .optional()?;
        Ok(found)
    }

    /// `true` dacă contul avea o cheie.
    pub fn revoke_addon_token(&self, account_id: i64) -> anyhow::Result<bool> {
        let sql = "DELETE FROM addon_tokens WHERE account_id = ?1";
        Ok(self.conn.execute(sql, params![account_id])? > 0)
    }
}

#[cfg(test)]
mod tests {
    use crate::accounts::Accounts;

    #[test]
    fn a_new_key_replaces_the_old_one_and_revoking_ends_it() {
        let accounts = Accounts::open_in_memory().unwrap();
        let ana = accounts.add("Ana", "parola-ana").unwrap();
        let old = accounts.new_addon_token(ana.id).unwrap();
        let new = accounts.new_addon_token(ana.id).unwrap();
        assert_eq!(accounts.addon_account(&old).unwrap(), None);
        assert_eq!(accounts.addon_account(&new).unwrap(), Some(ana.id));
        assert!(accounts.revoke_addon_token(ana.id).unwrap());
        assert_eq!(accounts.addon_account(&new).unwrap(), None);

        let again = accounts.new_addon_token(ana.id).unwrap();
        accounts.remove(ana.id).unwrap();
        assert_eq!(accounts.addon_account(&again).unwrap(), None);
    }
}
