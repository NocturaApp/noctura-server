//! Fișierul `.torrent` al unui film de pe disc. Pentru asta se citește tot
//! fișierul (bucată cu bucată, cu SHA-1), ceea ce durează minute la un film mare,
//! deci rezultatul se ține minte în `server/torrents/`. Numele lui vine din cale,
//! mărime, data ultimei schimbări și trackere: un fișier schimbat sau alte trackere
//! dau torrent nou (cu același infohash, dacă fișierul e același).

use std::path::{Path, PathBuf};

use librqbit::spawn_utils::BlockingSpawner;
use librqbit::{CreateTorrentOptions, create_torrent};
use sha2::{Digest, Sha256};

pub fn torrent_for(cache: &Path, file: &Path, trackers: &[String]) -> anyhow::Result<Vec<u8>> {
    let saved = cache.join(format!("{}.torrent", key(file, trackers)?));
    if let Ok(bytes) = std::fs::read(&saved) {
        return Ok(bytes);
    }
    let bytes = make(file, trackers)?;
    std::fs::create_dir_all(cache)?;
    std::fs::write(&saved, &bytes)?;
    Ok(bytes)
}

fn key(file: &Path, trackers: &[String]) -> anyhow::Result<String> {
    let meta = std::fs::metadata(file)?;
    let changed = meta.modified()?.duration_since(std::time::UNIX_EPOCH)?;
    let (path, len, secs) = (file.display(), meta.len(), changed.as_secs());
    let whole = format!("{path}|{len}|{secs}|{}", trackers.join(" "));
    let mut key = String::new();
    for byte in &Sha256::digest(whole.as_bytes())[..12] {
        key.push_str(&format!("{byte:02x}"));
    }
    Ok(key)
}

/// Rulează pe un fir de blocare, cu un runtime mic al lui: citirea filmului nu
/// ține ocupat niciun fir al serverului.
fn make(file: &Path, trackers: &[String]) -> anyhow::Result<Vec<u8>> {
    let runtime = tokio::runtime::Builder::new_current_thread().build()?;
    let file: PathBuf = file.to_path_buf();
    runtime.block_on(async {
        let options = CreateTorrentOptions {
            name: None,
            trackers: trackers.to_vec(),
            piece_length: None,
        };
        let made = create_torrent(&file, options, &BlockingSpawner::new(1)).await?;
        Ok(made.as_bytes()?.to_vec())
    })
}

/// Adaugă sursa web (BEP 19, `url-list`) la sfârșitul dicționarului. Cheile unui
/// `.torrent` stau în ordine alfabetică, iar „url-list” vine după „info”, deci
/// locul ei e chiar la capăt. Nu schimbă infohash-ul, care vine doar din „info”.
pub fn with_webseed(torrent: &[u8], url: &str) -> Vec<u8> {
    let Some((last, start)) = torrent.split_last() else {
        return torrent.to_vec();
    };
    if *last != b'e' {
        return torrent.to_vec();
    }
    let mut bytes = start.to_vec();
    bytes.extend_from_slice(format!("8:url-listl{}:{url}ee", url.len()).as_bytes());
    bytes
}
