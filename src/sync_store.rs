//! Ce sincronizează între ele dispozitivele Noctura legate de server (PLAN.md al
//! aplicației, secțiunea 14), în `accounts.db`. E al casei întregi, nu al unui cont:
//! profilurile sunt ale aplicației, iar fiecare dispozitiv legat le vede pe toate
//! (`devices.rs`). Serverul nu înțelege ce e înăuntru: fiecare rând e o bucată de
//! JSON a aplicației, cu felul ei („profile”, „progress”, „list”, „taste”) și o
//! cheie (de pildă `profil/infohash:fișier`). Așa o dată nouă de sincronizat cere
//! o schimbare doar în aplicație.
//!
//! Pentru fiecare cheie rămâne doar schimbarea cea mai nouă, după ora dispozitivului
//! (`changed_at`). Ora o dă dispozitivul, nu serverul, ca o schimbare făcută fără
//! rețea și trimisă mai târziu să nu treacă înaintea uneia mai noi. O oră din viitor
//! (ceas greșit) devine ora serverului, ca să nu blocheze cheia. `seq` e ordinea în
//! care serverul a primit rândurile: aplicația cere „ce e după pasul N”.

use rusqlite::{OptionalExtension, params};
use serde::{Deserialize, Serialize};

use crate::accounts::Accounts;

/// `sync_items` era tabelul de dinainte, pe conturi, doar din versiunile de test.
pub const SCHEMA: &str = "DROP TABLE IF EXISTS sync_items;
CREATE TABLE IF NOT EXISTS shared_sync (
    kind        TEXT NOT NULL,
    key         TEXT NOT NULL,
    body        TEXT NOT NULL,
    changed_at  INTEGER NOT NULL,
    seq         INTEGER NOT NULL,
    PRIMARY KEY (kind, key)
);
CREATE INDEX IF NOT EXISTS shared_sync_by_seq ON shared_sync (seq)";

/// O schimbare de pe un dispozitiv. `changed_at` e în milisecunde de la 1970.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SyncItem {
    pub kind: String,
    pub key: String,
    pub body: serde_json::Value,
    pub changed_at: i64,
}

/// O pagină de schimbări; `next` e pasul de cerut data viitoare.
#[derive(Debug, Serialize)]
pub struct SyncPage {
    pub items: Vec<SyncItem>,
    pub next: i64,
    pub more: bool,
}

impl Accounts {
    /// Păstrează schimbările mai noi decât ce știe deja serverul; întoarce câte au intrat.
    /// Totul într-o tranzacție, ca două aplicații care trimit deodată să nu ia același `seq`.
    pub fn sync_put(&self, items: &[SyncItem], now: i64) -> anyhow::Result<usize> {
        let transaction = self.conn.unchecked_transaction()?;
        let mut seq: i64 =
            transaction.query_row("SELECT COALESCE(MAX(seq), 0) FROM shared_sync", [], |row| {
                row.get(0)
            })?;
        let mut stored = 0;
        for item in items {
            let changed_at = item.changed_at.min(now);
            let known: Option<i64> = transaction
                .query_row(
                    "SELECT changed_at FROM shared_sync WHERE kind = ?1 AND key = ?2",
                    params![item.kind, item.key],
                    |row| row.get(0),
                )
                .optional()?;
            if known.is_some_and(|known| known >= changed_at) {
                continue;
            }
            seq += 1;
            transaction.execute(
                "INSERT OR REPLACE INTO shared_sync VALUES (?1, ?2, ?3, ?4, ?5)",
                params![item.kind, item.key, item.body.to_string(), changed_at, seq],
            )?;
            stored += 1;
        }
        transaction.commit()?;
        Ok(stored)
    }

    /// Schimbările primite după pasul `since`, cel mult `limit`, în ordine.
    pub fn sync_since(&self, since: i64, limit: usize) -> anyhow::Result<SyncPage> {
        let mut statement = self.conn.prepare(
            "SELECT kind, key, body, changed_at, seq FROM shared_sync
             WHERE seq > ?1 ORDER BY seq LIMIT ?2",
        )?;
        // Unul în plus, doar ca să știm dacă mai urmează o pagină.
        let wanted = limit as i64 + 1;
        let mut rows = statement.query(params![since, wanted])?;
        let mut page = SyncPage {
            items: Vec::new(),
            next: since,
            more: false,
        };
        while let Some(row) = rows.next()? {
            if page.items.len() == limit {
                page.more = true;
                break;
            }
            let body: String = row.get(2)?;
            page.items.push(SyncItem {
                kind: row.get(0)?,
                key: row.get(1)?,
                body: serde_json::from_str(&body)?,
                changed_at: row.get(3)?,
            });
            page.next = row.get(4)?;
        }
        Ok(page)
    }
}
