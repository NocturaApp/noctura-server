//! Testele albumelor: data și camera din EXIF, cine vede un album și linkurile
//! cu parolă, a căror cheie nu mai merge după ce linkul e retras.

use crate::accounts::Accounts;
use crate::album_link_keys::Opened;
use crate::exif::{Exif, read};

/// Un bloc EXIF mic, ca al unui telefon: marca și modelul în IFD0, data în subdirector.
fn blob() -> Vec<u8> {
    let mut tiff = b"II*\0".to_vec();
    tiff.extend(8u32.to_le_bytes());
    let entry = |tag: u16, kind: u16, count: u32, value: u32| {
        let mut bytes = tag.to_le_bytes().to_vec();
        bytes.extend(kind.to_le_bytes());
        bytes.extend(count.to_le_bytes());
        bytes.extend(value.to_le_bytes());
        bytes
    };
    // IFD0 la 8: 3 câmpuri (12 octeți fiecare) + 2 + 4 = 42, deci textele încep la 50.
    tiff.extend(3u16.to_le_bytes());
    tiff.extend(entry(0x010f, 2, 6, 50)); // „Apple”
    tiff.extend(entry(0x0110, 2, 10, 56)); // „iPhone 13”
    tiff.extend(entry(0x8769, 4, 1, 66)); // subdirectorul EXIF
    tiff.extend(0u32.to_le_bytes());
    tiff.extend(b"Apple\0iPhone 13\0");
    tiff.extend(1u16.to_le_bytes());
    tiff.extend(entry(0x9003, 2, 20, 84));
    tiff.extend(0u32.to_le_bytes());
    tiff.extend(b"2023:12:24 20:01:00\0");
    tiff
}

#[test]
fn exif_gives_the_date_and_the_camera() {
    let found = read(&blob());
    assert_eq!(found.taken.as_deref(), Some("2023-12-24 20:01:00"));
    assert_eq!(found.camera.as_deref(), Some("Apple iPhone 13"));
    assert_eq!(read(b"nimic"), Exif::default());
    assert_eq!(
        read(&blob()[..40]),
        Exif {
            taken: None,
            camera: None
        }
    );
}

#[test]
fn albums_are_seen_by_their_people_and_their_links() {
    let accounts = Accounts::open_in_memory().unwrap();
    let ana = accounts.add("Ana", "parola-ana").unwrap();
    let ion = accounts.add("Ion", "parola-ion").unwrap();
    let album = accounts.add_album(ana.id, "Vacanța").unwrap();
    assert_eq!(accounts.albums_for(ion.id).unwrap().len(), 0);
    accounts.set_album_people(album, &[ion.id]).unwrap();
    assert_eq!(accounts.albums_for(ion.id).unwrap()[0].owner, "Ana");
    let code = accounts
        .new_album_link(album, 7, Some("parola-link"))
        .unwrap();
    assert!(matches!(
        accounts.open_album_link(&code, "").unwrap(),
        Opened::NeedsPassword
    ));
    assert!(matches!(
        accounts.open_album_link("inventat", "").unwrap(),
        Opened::Unknown
    ));
    let Opened::Album { key, .. } = accounts.open_album_link(&code, "parola-link").unwrap() else {
        panic!("parola bună deschide albumul");
    };
    assert_eq!(accounts.album_of_key(&key).unwrap(), Some(album));
    let link = accounts.album_links(album).unwrap()[0].id;
    accounts.remove_album_link(album, link).unwrap();
    assert_eq!(accounts.album_of_key(&key).unwrap(), None);
}
