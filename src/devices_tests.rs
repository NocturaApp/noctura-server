//! Teste pentru legarea cu cod (`devices.rs`): un cod merge o singură dată și
//! doar cât e valabil, se poate scrie oricum, iar un dispozitiv scos nu mai trece.

use crate::accounts::Accounts;
use crate::devices::CODE_LIFE;

const NOW: i64 = 1_000_000;

#[test]
fn a_code_links_one_device_once() {
    let accounts = Accounts::open_in_memory().unwrap();
    let code = accounts.new_pair_code(NOW).unwrap();
    assert_eq!(code.len(), 9);
    assert_eq!(&code[4..5], "-");
    // Scris cu litere mici și fără liniuță, tot merge.
    let typed = code.replace('-', " ").to_lowercase();
    let token = accounts
        .pair_device(&typed, "Laptopul Anei", NOW + 5)
        .unwrap()
        .unwrap();
    assert!(accounts.device_of(&token).unwrap().is_some());
    assert!(
        accounts
            .pair_device(&code, "Altul", NOW + 6)
            .unwrap()
            .is_none()
    );
    let devices = accounts.devices().unwrap();
    assert_eq!(devices.len(), 1);
    assert_eq!(devices[0].name, "Laptopul Anei");
}

#[test]
fn an_old_or_wrong_code_links_nothing() {
    let accounts = Accounts::open_in_memory().unwrap();
    let code = accounts.new_pair_code(NOW).unwrap();
    assert!(
        accounts
            .pair_device("ABCD-2345", "Ghicit", NOW)
            .unwrap()
            .is_none()
    );
    assert!(
        accounts
            .pair_device(&code, "Târziu", NOW + CODE_LIFE)
            .unwrap()
            .is_none()
    );
    assert!(accounts.devices().unwrap().is_empty());
}

#[test]
fn a_removed_device_is_shut_out() {
    let accounts = Accounts::open_in_memory().unwrap();
    let code = accounts.new_pair_code(NOW).unwrap();
    let token = accounts.pair_device(&code, "TV", NOW).unwrap().unwrap();
    let id = accounts.device_of(&token).unwrap().unwrap();
    assert!(accounts.remove_device(id).unwrap());
    assert!(accounts.device_of(&token).unwrap().is_none());
    assert!(!accounts.remove_device(id).unwrap());
}
