//! Seed-ul: setările, torrentul ținut minte, sursa web care nu schimbă infohash-ul
//! și refuzul unui fișier care nu mai e cel din torrent.

use librqbit::{Session, SessionOptions, torrent_from_bytes};

use crate::seed_add::add;
use crate::seed_make::{torrent_for, with_webseed};
use crate::settings::Settings;

fn film(folder: &std::path::Path) -> std::path::PathBuf {
    let path = folder.join("Sintel (2010).mp4");
    let mut bytes = Vec::new();
    for index in 0..3_000_000u32 {
        bytes.push((index * 7 % 251) as u8);
    }
    std::fs::write(&path, bytes).unwrap();
    path
}

/// Fără DHT, port sau descoperire locală: testul nu iese în rețea.
fn quiet() -> SessionOptions {
    SessionOptions {
        disable_local_service_discovery: true,
        ..Default::default()
    }
}

#[test]
fn seed_is_off_unless_asked() {
    let settings: Settings = toml::from_str("folder = \"/films\"").unwrap();
    assert!(!settings.seed.enabled);
    assert_eq!(settings.seed.trackers, [crate::seed_settings::TRACKER]);
    let on: Settings = toml::from_str("[seed]\nenabled = true\nport = 7000").unwrap();
    assert!(on.seed.enabled);
    assert_eq!(on.seed.port, 7000);
    let none: Settings = toml::from_str("[seed]\ntrackers = []").unwrap();
    assert!(none.seed.trackers.is_empty());
}

#[test]
fn torrents_are_made_once_and_keep_their_hash_with_a_webseed() {
    let folder = tempfile::tempdir().unwrap();
    let cache = folder.path().join("torrents");
    let path = film(folder.path());
    let made = torrent_for(&cache, &path, &[]).unwrap();
    assert_eq!(std::fs::read_dir(&cache).unwrap().count(), 1);
    assert_eq!(torrent_for(&cache, &path, &[]).unwrap(), made);
    let web = with_webseed(&made, "https://films.example/addon/seed/ab/");
    let plain = torrent_from_bytes(&made).unwrap().info_hash;
    let with_web = torrent_from_bytes(&web).unwrap().info_hash;
    assert_eq!(plain, with_web);
    let text = String::from_utf8_lossy(&web);
    assert!(text.ends_with("8:url-listl36:https://films.example/addon/seed/ab/ee"));
}

#[tokio::test]
async fn a_changed_file_is_not_seeded() {
    let folder = tempfile::tempdir().unwrap();
    let path = film(folder.path());
    // Ca în `seed_one.rs`: torrentul se face pe un fir de blocare.
    let (cache, file) = (folder.path().join("torrents"), path.clone());
    let made = tokio::task::spawn_blocking(move || torrent_for(&cache, &file, &[]));
    let torrent = made.await.unwrap().unwrap();
    let session = Session::new_with_opts(folder.path().join("seed"), quiet());
    let session = session.await.unwrap();
    let info_hash = add(&session, torrent.clone(), folder.path()).await.unwrap();
    assert_eq!(info_hash.len(), 40);
    session.stop().await;
    std::fs::write(&path, b"alt film").unwrap();
    let other = tempfile::tempdir().unwrap();
    let session = Session::new_with_opts(other.path().to_path_buf(), quiet());
    let session = session.await.unwrap();
    assert!(add(&session, torrent, folder.path()).await.is_err());
}
