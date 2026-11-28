//! Testele bibliotecilor și limitelor: cine ce titluri vede (administratorul,
//! un copil cu limită de vârstă, add-on-ul fără cont) și cota care oprește o
//! încărcare prea mare.

use crate::accounts::Accounts;
use crate::limits::Limits;
use crate::roles::Role;
use crate::sight::Sight;
use crate::title_rules::Rule;

fn rule(library: Option<i64>, age: Option<u8>) -> Rule {
    Rule { library, age }
}

#[test]
fn each_account_sees_only_its_titles() {
    let accounts = Accounts::open_in_memory().unwrap();
    let ana = accounts.add("Ana", "parola-ana").unwrap();
    let ion = accounts.add("Ion", "parola-ion").unwrap();
    let kid = accounts
        .add_with_role("Mia", "parola-mia", Role::Member)
        .unwrap();
    let kids = accounts.add_library("Copii").unwrap().unwrap();
    let mine = accounts.add_library("Ale lui Ion").unwrap().unwrap();
    accounts
        .set_title_rule("Sintel (2010)", rule(Some(kids.id), Some(7)))
        .unwrap();
    accounts
        .set_title_rule("Ion", rule(Some(mine.id), None))
        .unwrap();
    accounts
        .set_title_rule("The Matrix (1999)", rule(None, Some(15)))
        .unwrap();
    accounts.set_account_libraries(ion.id, &[mine.id]).unwrap();
    accounts.set_account_libraries(kid.id, &[kids.id]).unwrap();
    let young = Limits {
        max_age: Some(12),
        ..Limits::default()
    };
    accounts.set_limits(kid.id, &young).unwrap();
    let paths = [
        "Sintel (2010)/Sintel.mp4",
        "Ion/vacanta.mp4",
        "The Matrix (1999)/m.mkv",
        "Dune.mkv",
    ];
    let seen = |account| {
        let sight = Sight::of(&accounts, account).unwrap();
        paths.iter().filter(|path| sight.sees(path)).count()
    };
    assert_eq!(seen(Some(&ana)), 4);
    // Ion: biblioteca lui și tot ce n-are bibliotecă; nu și „Copii”.
    assert_eq!(seen(Some(&ion)), 3);
    // Mia: doar Sintel; Matrix e 15+, iar „Dune” n-are vârstă, deci nu e sigur.
    assert_eq!(seen(Some(&kid)), 1);
    // Add-on-ul fără cont: doar ce n-are bibliotecă.
    assert_eq!(seen(None), 2);
}

#[test]
fn the_quota_stops_a_big_upload() {
    let accounts = Accounts::open_in_memory().unwrap();
    let ana = accounts.add("Ana", "parola-ana").unwrap();
    let ion = accounts.add("Ion", "parola-ion").unwrap();
    let small = Limits {
        quota_mb: Some(100),
        ..Limits::default()
    };
    accounts.set_limits(ion.id, &small).unwrap();
    accounts.own("Ion/a.mp4", ion.id, 60 * 1024 * 1024).unwrap();
    assert!(accounts.check_quota(ion.id, 30 * 1024 * 1024).is_ok());
    let refused = accounts.check_quota(ion.id, 50 * 1024 * 1024).unwrap_err();
    assert_eq!(refused.1, "quota");
    // Un fișier șters nu mai ține loc.
    accounts.disown("Ion/a.mp4").unwrap();
    assert!(accounts.check_quota(ion.id, 50 * 1024 * 1024).is_ok());
    assert!(accounts.check_quota(ana.id, u64::MAX / 2).is_ok());
}
