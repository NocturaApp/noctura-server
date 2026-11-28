//! Testele conturilor: parola nu stă în clar, numele se compară fără majuscule,
//! iar un cont șters nu se mai poate folosi.

use crate::accounts::Accounts;
use crate::rules::Refused;

#[test]
fn an_account_logs_in_only_with_its_password() {
    let accounts = Accounts::open_in_memory().unwrap();
    let ana = accounts.add("Ana", "parola-ana").unwrap();
    assert_eq!(
        accounts.check("ana", "parola-ana").unwrap(),
        Some(ana.clone())
    );
    assert_eq!(accounts.check("Ana", "alta-parola").unwrap(), None);
    assert_eq!(accounts.check("Ion", "parola-ana").unwrap(), None);
    assert_eq!(accounts.find(ana.id).unwrap(), Some(ana));
}

#[test]
fn the_password_is_not_stored_in_clear() {
    let accounts = Accounts::open_in_memory().unwrap();
    accounts.add("Ana", "parola-ana").unwrap();
    let stored = accounts.stored_hash("Ana").unwrap();
    assert!(stored.starts_with("$argon2id$"));
    assert!(!stored.contains("parola-ana"));
}

#[test]
fn names_are_unique_and_removed_accounts_are_gone() {
    let accounts = Accounts::open_in_memory().unwrap();
    let ana = accounts.add("Ana", "parola-ana").unwrap();
    let again = accounts.add("ANA", "alta-parola").unwrap_err();
    assert_eq!(again.downcast_ref::<Refused>(), Some(&Refused::Taken));
    accounts.remove(ana.id).unwrap();
    assert!(accounts.list().unwrap().is_empty());
    assert_eq!(accounts.check("Ana", "parola-ana").unwrap(), None);
}
