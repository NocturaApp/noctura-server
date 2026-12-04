//! Teste pentru sincronizarea aplicațiilor (`sync_store.rs`, `sync_routes.rs`): câștigă
//! schimbarea cea mai nouă, paginile se continuă de unde au rămas, iar conturile nu
//! își văd schimbările unul altuia.

use serde_json::json;

use crate::accounts::Accounts;
use crate::sync_routes::acceptable;
use crate::sync_store::SyncItem;

const NOW: i64 = 1_000_000;

fn item(key: &str, position: i64, changed_at: i64) -> SyncItem {
    SyncItem {
        kind: "progress".into(),
        key: key.into(),
        body: json!({ "position": position }),
        changed_at,
    }
}

#[test]
fn the_newest_change_wins() {
    let accounts = Accounts::open_in_memory().unwrap();
    let ana = accounts.add("Ana", "parola-lunga").unwrap().id;
    accounts.sync_put(ana, &[item("aa:0", 30, 500)], NOW).unwrap();
    // Un telefon fără rețea trimite abia acum o poziție mai veche: nu o înlocuiește.
    accounts.sync_put(ana, &[item("aa:0", 10, 400)], NOW).unwrap();
    accounts.sync_put(ana, &[item("aa:0", 50, 600)], NOW).unwrap();
    let page = accounts.sync_since(ana, 0, 10).unwrap();
    assert_eq!(page.items.len(), 1);
    assert_eq!(page.items[0].body["position"], 50);
}

#[test]
fn a_clock_in_the_future_becomes_server_time() {
    let accounts = Accounts::open_in_memory().unwrap();
    let ana = accounts.add("Ana", "parola-lunga").unwrap().id;
    accounts.sync_put(ana, &[item("aa:0", 30, NOW * 50)], NOW).unwrap();
    let page = accounts.sync_since(ana, 0, 10).unwrap();
    assert_eq!(page.items[0].changed_at, NOW);
    // Altfel cheia ar rămâne blocată până în anul acela.
    accounts.sync_put(ana, &[item("aa:0", 40, NOW + 1)], NOW + 5).unwrap();
    assert_eq!(accounts.sync_since(ana, 0, 10).unwrap().items[0].body["position"], 40);
}

#[test]
fn pages_continue_where_they_stopped() {
    let accounts = Accounts::open_in_memory().unwrap();
    let ana = accounts.add("Ana", "parola-lunga").unwrap().id;
    let items = vec![item("a:0", 1, 1), item("b:0", 2, 2), item("c:0", 3, 3)];
    accounts.sync_put(ana, &items, NOW).unwrap();
    let first = accounts.sync_since(ana, 0, 2).unwrap();
    assert_eq!(first.items.len(), 2);
    assert!(first.more);
    let second = accounts.sync_since(ana, first.next, 2).unwrap();
    assert_eq!(second.items[0].key, "c:0");
    assert!(!second.more);
    let nothing = accounts.sync_since(ana, second.next, 2).unwrap();
    assert!(nothing.items.is_empty());
    assert_eq!(nothing.next, second.next);
}

#[test]
fn accounts_see_only_their_own_changes() {
    let accounts = Accounts::open_in_memory().unwrap();
    let ana = accounts.add("Ana", "parola-lunga").unwrap().id;
    let bob = accounts.add("Bob", "parola-lunga").unwrap().id;
    accounts.sync_put(ana, &[item("aa:0", 30, 5)], NOW).unwrap();
    assert!(accounts.sync_since(bob, 0, 10).unwrap().items.is_empty());
    accounts.remove(ana).unwrap();
    assert!(accounts.sync_since(ana, 0, 10).unwrap().items.is_empty());
}

#[test]
fn only_known_kinds_and_sane_sizes() {
    assert!(acceptable(&[item("aa:0", 1, 1)]));
    let mut odd = item("aa:0", 1, 1);
    odd.kind = "anything".into();
    assert!(!acceptable(&[odd]));
    assert!(!acceptable(&[item("", 1, 1)]));
    let too_many = vec![item("aa:0", 1, 1); 1001];
    assert!(!acceptable(&too_many));
}
