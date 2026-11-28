//! Tabelele albumelor de poze, făcute la deschiderea `accounts.db`: albumele,
//! cu cine sunt împărțite, pozele, linkurile fără cont și cheile lor.

pub const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS albums (
    id       INTEGER PRIMARY KEY,
    owner_id INTEGER NOT NULL,
    name     TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS album_people (
    album_id   INTEGER NOT NULL,
    account_id INTEGER NOT NULL,
    PRIMARY KEY (album_id, account_id)
);
CREATE TABLE IF NOT EXISTS photos (
    id       INTEGER PRIMARY KEY,
    album_id INTEGER NOT NULL,
    name     TEXT NOT NULL,
    ext      TEXT NOT NULL,
    size     INTEGER NOT NULL,
    width    INTEGER NOT NULL,
    height   INTEGER NOT NULL,
    taken    TEXT,
    camera   TEXT
);
CREATE TABLE IF NOT EXISTS album_links (
    id            INTEGER PRIMARY KEY,
    code_hash     TEXT NOT NULL UNIQUE,
    album_id      INTEGER NOT NULL,
    password_hash TEXT,
    expires_at    INTEGER NOT NULL
);
CREATE TABLE IF NOT EXISTS album_keys (
    key_hash   TEXT PRIMARY KEY,
    link_id    INTEGER NOT NULL,
    expires_at INTEGER NOT NULL
);";
