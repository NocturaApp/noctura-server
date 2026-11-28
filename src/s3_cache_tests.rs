//! Cache-ul S3 și recunoașterea torentelor din „adaugă după link”.

use crate::fetch_source::is_torrent;
use crate::media_scan::{Found, Place};
use crate::s3_cache::{cached, place_of};

#[test]
fn only_a_whole_film_counts_as_cached() {
    let cache = tempfile::tempdir().unwrap();
    let found = Found::new(
        "Filme/Sintel.mkv".to_string(),
        5,
        Place::S3("k".to_string()),
    );
    let path = place_of(cache.path(), &found).unwrap();
    assert!(path.ends_with(format!("{}/Sintel.mkv", found.id)));
    assert_eq!(cached(cache.path(), &found), None);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, b"abc").unwrap();
    assert_eq!(cached(cache.path(), &found), None);
    std::fs::write(&path, b"abcde").unwrap();
    assert_eq!(cached(cache.path(), &found), Some(path));
}

#[test]
fn torrents_are_magnets_or_torrent_files() {
    assert!(is_torrent("magnet:?xt=urn:btih:ab"));
    assert!(is_torrent("https://a.example/Film.torrent?x=1"));
    assert!(!is_torrent("https://a.example/Film.mkv"));
    assert!(!is_torrent("https://a.example/torrent"));
}
