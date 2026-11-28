//! Coloana `found_year` din `matches.db`, pentru fișierele de dinainte de ea. Un
//! titlu ținut minte fără an își păstrează anul din numele fișierului.

use rusqlite::{Connection, params};

/// Într-o tranzacție, ca două deschideri deodată să nu adauge coloana de două ori.
pub fn add_year_column(conn: &Connection) -> anyhow::Result<()> {
    conn.execute_batch("BEGIN IMMEDIATE")?;
    let done = add_if_missing(conn);
    match done {
        Ok(()) => conn.execute_batch("COMMIT")?,
        Err(_) => conn.execute_batch("ROLLBACK")?,
    }
    done
}

fn add_if_missing(conn: &Connection) -> anyhow::Result<()> {
    let sql = "SELECT COUNT(*) FROM pragma_table_info('matches') WHERE name = 'found_year'";
    let has: i64 = conn.query_row(sql, params![], |row| row.get(0))?;
    if has == 0 {
        conn.execute_batch("ALTER TABLE matches ADD COLUMN found_year INTEGER")?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use rusqlite::Connection;

    use crate::cinemeta::Match;
    use crate::matches::{Known, Matches};

    #[test]
    fn old_files_get_the_year_column() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("matches.db");
        let old = Connection::open(&path).unwrap();
        old.execute_batch(
            "CREATE TABLE matches (kind TEXT NOT NULL, title TEXT NOT NULL, year INTEGER NOT NULL,
                 imdb_id TEXT, name TEXT, poster TEXT, checked_at INTEGER NOT NULL DEFAULT (unixepoch()),
                 PRIMARY KEY (kind, title, year));
             INSERT INTO matches (kind, title, year, imdb_id, name, poster)
                 VALUES ('movie', 'sintel', 2010, 'tt1727587', 'Sintel', '');",
        )
        .unwrap();
        drop(old);
        let matches = Matches::open(&path).unwrap();
        let Known::Found(sintel) = matches.get("movie", "Sintel", Some(2010)).unwrap() else {
            panic!("Sintel s-a pierdut");
        };
        assert_eq!(sintel.year, None);
        let birds = Match {
            imdb_id: "tt1985949".into(),
            name: "Birds".into(),
            poster: String::new(),
            year: Some(2016),
        };
        matches
            .save("movie", "Sintel", Some(2010), Some(&birds))
            .unwrap();
        let again = Matches::open(&path).unwrap();
        let Known::Found(found) = again.get("movie", "sintel", Some(2010)).unwrap() else {
            panic!("alegerea s-a pierdut");
        };
        assert_eq!(found, birds);
    }
}
