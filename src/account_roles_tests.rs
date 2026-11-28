//! Testele rolurilor: primul cont e administrator, rolul se schimbă și se citește
//! înapoi, iar un `accounts.db` de dinainte de roluri primește coloana fără să
//! piardă conturi.

use rusqlite::Connection;

use crate::accounts::Accounts;
use crate::roles::Role;

#[test]
fn the_first_account_is_the_administrator() {
    let accounts = Accounts::open_in_memory().unwrap();
    let ana = accounts.add("Ana", "parola-ana").unwrap();
    let ion = accounts.add("Ion", "parola-ion").unwrap();
    let dan = accounts
        .add_with_role("Dan", "parola-dan", Role::Editor)
        .unwrap();
    assert_eq!(ana.role, Role::Administrator);
    assert_eq!(ion.role, Role::Member);
    assert_eq!(dan.role, Role::Editor);
    accounts.set_role(ion.id, Role::Editor).unwrap();
    assert_eq!(accounts.find(ion.id).unwrap().unwrap().role, Role::Editor);
    let checked = accounts.check("ion", "parola-ion").unwrap().unwrap();
    assert_eq!(checked.role, Role::Editor);
}

#[test]
fn old_files_get_roles_and_keep_their_accounts() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("accounts.db");
    let old = Connection::open(&path).unwrap();
    old.execute_batch(
        "CREATE TABLE accounts (id INTEGER PRIMARY KEY, name TEXT NOT NULL UNIQUE COLLATE NOCASE,
             password_hash TEXT NOT NULL, created_at TEXT);
         INSERT INTO accounts (id, name, password_hash) VALUES (1, 'Ana', 'x'), (2, 'Ion', 'y');",
    )
    .unwrap();
    drop(old);
    let accounts = Accounts::open(&path).unwrap();
    let list = accounts.list().unwrap();
    let roles: Vec<(&str, Role)> = list.iter().map(|a| (a.name.as_str(), a.role)).collect();
    assert_eq!(roles, [("Ana", Role::Administrator), ("Ion", Role::Member)]);
    // A doua deschidere nu mai schimbă nimic.
    accounts.set_role(2, Role::Editor).unwrap();
    let again = Accounts::open(&path).unwrap();
    assert_eq!(again.find(2).unwrap().unwrap().role, Role::Editor);
    assert_eq!(again.find(1).unwrap().unwrap().role, Role::Administrator);
}
