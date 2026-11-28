//! Varianta BitTorrent din răspunsul `stream` al add-on-ului.

use std::path::PathBuf;

use crate::addon_stream::one_stream;
use crate::addon_torrent::torrent_stream;
use crate::media_scan::{Found, Place};
use crate::seeds::Seeded;

#[test]
fn a_seeded_film_gets_an_info_hash_stream() {
    let path = "Sintel (2010)/Sintel (2010).mp4".to_string();
    let found = Found::new(
        path,
        2_000_000_000,
        Place::Disk(PathBuf::from("/nu/exista")),
    );
    let seeded = Seeded {
        info_hash: "ab12".to_string(),
        name: "Sintel (2010).mp4".to_string(),
        torrent: Vec::new(),
        magnet: String::new(),
    };
    let trackers = vec!["udp://tracker.example:1337".to_string()];
    let http = one_stream(&found, "http://casa:8788/addon");
    let stream = torrent_stream(http, &seeded, &trackers);
    let json = serde_json::to_value(&stream).unwrap();
    assert_eq!(json["infoHash"], "ab12");
    assert_eq!(json["fileIdx"], 0);
    assert!(json.get("url").is_none());
    let sources = serde_json::json!(["tracker:udp://tracker.example:1337", "dht:ab12"]);
    assert_eq!(json["sources"], sources);
    assert_eq!(json["behaviorHints"]["filename"], "Sintel (2010).mp4");
}
