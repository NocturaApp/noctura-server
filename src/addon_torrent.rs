//! Varianta BitTorrent a unui film seed-uit, pentru Stremio: `infoHash` și
//! `fileIdx` în loc de adresă, plus trackerele serverului și DHT în `sources`.
//! Așa Stremio poate lua filmul și de la alți clienți, nu doar de la server. O
//! dăm doar pentru filmele seed-uite, care sunt oricum publice în rețea.

use crate::addon_json::Stream;
use crate::seeds::Seeded;

/// Pornește de la varianta HTTP, ca numele, subtitrările și indiciile să fie aceleași.
pub fn torrent_stream(http: Stream, seeded: &Seeded, trackers: &[String]) -> Stream {
    let mut sources = Vec::new();
    for tracker in trackers {
        sources.push(format!("tracker:{tracker}"));
    }
    sources.push(format!("dht:{}", seeded.info_hash));
    Stream {
        title: format!("{} · BitTorrent", http.title),
        url: None,
        info_hash: Some(seeded.info_hash.clone()),
        // Torentele serverului au un singur fișier (`seed_make.rs`).
        file_idx: Some(0),
        sources,
        ..http
    }
}
