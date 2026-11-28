//! Rolul fiecărui cont, în coloana `role` din `accounts.db`. Fișierele de dinainte
//! de roluri primesc coloana la prima deschidere: cel mai vechi cont devine
//! administrator (e cel care a pornit serverul), restul membri.

use rusqlite::{Connection, params};

use crate::accounts::Accounts;
use crate::roles::Role;

/// Într-o tranzacție, ca două deschideri deodată să nu adauge coloana de două ori.
pub fn add_role_column(conn: &Connection) -> anyhow::Result<()> {
    conn.execute_batch("BEGIN IMMEDIATE")?;
    let done = add_if_missing(conn);
    match done {
        Ok(()) => conn.execute_batch("COMMIT")?,
        Err(_) => conn.execute_batch("ROLLBACK")?,
    }
    done
}

fn add_if_missing(conn: &Connection) -> anyhow::Result<()> {
    let sql = "SELECT COUNT(*) FROM pragma_table_info('accounts') WHERE name = 'role'";
    let has: i64 = conn.query_row(sql, params![], |row| row.get(0))?;
    if has > 0 {
        return Ok(());
    }
    conn.execute_batch(
        "ALTER TABLE accounts ADD COLUMN role TEXT NOT NULL DEFAULT 'member';
         UPDATE accounts SET role = 'administrator' WHERE id = (SELECT MIN(id) FROM accounts);",
    )?;
    Ok(())
}

/// Un text necunoscut în fișier (de la o versiune mai nouă) contează ca membru:
/// mai bine prea puține drepturi decât prea multe.
pub fn role_of(text: &str) -> Role {
    Role::parse(text).unwrap_or(Role::Member)
}

impl Accounts {
    pub fn set_role(&self, id: i64, role: Role) -> anyhow::Result<()> {
        self.conn.execute(
            "UPDATE accounts SET role = ?1 WHERE id = ?2",
            params![role.as_str(), id],
        )?;
        Ok(())
    }

    /// Primul cont de pe un server gol e administrator, orice rol s-ar fi cerut:
    /// altfel nimeni n-ar putea face nimic.
    pub(crate) fn role_for_new(&self, asked: Role) -> anyhow::Result<Role> {
        let sql = "SELECT COUNT(*) FROM accounts";
        let count: i64 = self.conn.query_row(sql, params![], |row| row.get(0))?;
        match count {
            0 => Ok(Role::Administrator),
            _ => Ok(asked),
        }
    }
}
