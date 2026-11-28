//! Testele sesiunilor: rămân după o repornire, cheia nu stă în clar, o sesiune
//! veche sau a unui cont șters nu mai trece, iar cheia pentru VLC deschide doar filme.

use rusqlite::params;

use crate::accounts::Accounts;

#[test]
fn a_session_survives_a_restart() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("accounts.db");
    let accounts = Accounts::open(&path).unwrap();
    let ana = accounts.add("Ana", "parola-ana").unwrap();
    let token = accounts.create_session(ana.id).unwrap();
    drop(accounts);

    let again = Accounts::open(&path).unwrap();
    assert_eq!(again.session_account(&token).unwrap(), Some(ana.id));
    again.end_session(&token).unwrap();
    assert_eq!(again.session_account(&token).unwrap(), None);
}

#[test]
fn the_key_is_not_stored_in_clear() {
    let accounts = Accounts::open_in_memory().unwrap();
    let ana = accounts.add("Ana", "parola-ana").unwrap();
    let token = accounts.create_session(ana.id).unwrap();
    let stored: String = accounts
        .conn
        .query_row("SELECT token_hash FROM sessions", params![], |row| {
            row.get(0)
        })
        .unwrap();
    assert_ne!(stored, token);
}

#[test]
fn play_keys_open_only_films() {
    let accounts = Accounts::open_in_memory().unwrap();
    let ana = accounts.add("Ana", "parola-ana").unwrap();
    let play = accounts.create_play_key(ana.id).unwrap();
    assert_eq!(accounts.session_account(&play).unwrap(), None);
    assert_eq!(accounts.player_account(&play).unwrap(), Some(ana.id));
}

#[test]
fn old_sessions_and_removed_accounts_do_not_pass() {
    let accounts = Accounts::open_in_memory().unwrap();
    let ana = accounts.add("Ana", "parola-ana").unwrap();
    let old = accounts.create_session(ana.id).unwrap();
    let back = "UPDATE sessions SET created_at = unixepoch() - 31 * 24 * 3600";
    accounts.conn.execute(back, params![]).unwrap();
    assert_eq!(accounts.session_account(&old).unwrap(), None);

    let fresh = accounts.create_session(ana.id).unwrap();
    accounts.remove(ana.id).unwrap();
    assert_eq!(accounts.player_account(&fresh).unwrap(), None);
}
