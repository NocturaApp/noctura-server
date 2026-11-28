//! Filmele deschise acum pentru browsere: pentru fiecare `infohash/index`, adresa
//! locală a motorului și câte cereri îl citesc. Cu o cerere de film deschisă,
//! filmul e în folosință; după `IDLE` fără nicio cerere și fără poziție salvată
//! (pauză lungă, fereastră închisă) îl eliberăm, ca motorul să-l pună pe pauză.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use noctura_torrent::Opened;

/// Cât așteptăm după ultima cerere până eliberăm torrentul.
pub const IDLE: Duration = Duration::from_secs(10 * 60);

struct Entry {
    url: String,
    info_hash: String,
    readers: usize,
    last: Instant,
}

#[derive(Clone, Default)]
pub struct Live {
    files: Arc<Mutex<HashMap<String, Entry>>>,
}

impl Live {
    /// Adresa locală a filmului, dacă e deschis; îl socotește și folosit acum.
    pub fn url(&self, key: &str) -> Option<String> {
        let mut files = self.lock();
        let entry = files.get_mut(key)?;
        entry.last = Instant::now();
        Some(entry.url.clone())
    }

    /// Ține minte filmul deschis. `false` dacă altă cerere l-a deschis între timp:
    /// atunci cel nou trebuie eliberat, ca motorul să nu-l socotească de două ori.
    pub fn insert(&self, key: &str, opened: &Opened) -> bool {
        let mut files = self.lock();
        if files.contains_key(key) {
            return false;
        }
        let entry = Entry {
            url: opened.url.clone(),
            info_hash: opened.info_hash.clone(),
            readers: 0,
            last: Instant::now(),
        };
        files.insert(key.to_string(), entry);
        true
    }

    /// Uită filmul (de exemplu motorul a fost repornit); dă infohash-ul de eliberat.
    pub fn forget(&self, key: &str) -> Option<String> {
        self.lock().remove(key).map(|entry| entry.info_hash)
    }

    /// Filmele necitite de mai mult de `idle`; le scoate și dă infohash-urile.
    pub fn idle(&self, idle: Duration) -> Vec<String> {
        let mut files = self.lock();
        let mut old = Vec::new();
        for (key, entry) in files.iter() {
            if entry.readers == 0 && entry.last.elapsed() > idle {
                old.push(key.clone());
            }
        }
        let mut hashes = Vec::new();
        for key in old {
            if let Some(entry) = files.remove(&key) {
                hashes.push(entry.info_hash);
            }
        }
        hashes
    }

    /// O cerere începe sau termină de citit filmul (vezi `reader.rs`).
    pub fn count_reader(&self, key: &str, started: bool) {
        let mut files = self.lock();
        let Some(entry) = files.get_mut(key) else {
            return;
        };
        match started {
            true => entry.readers += 1,
            false => entry.readers = entry.readers.saturating_sub(1),
        }
        entry.last = Instant::now();
    }

    fn lock(&self) -> MutexGuard<'_, HashMap<String, Entry>> {
        self.files
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::reader::Reader;

    fn opened() -> Opened {
        Opened {
            url: "http://127.0.0.1:1/stream/aa/0".into(),
            info_hash: "aa".into(),
            file_index: 0,
            file_name: "film.mp4".into(),
            len: 10,
            webseed: None,
        }
    }

    #[test]
    fn a_film_being_read_is_not_released() {
        let live = Live::default();
        assert!(live.insert("aa/0", &opened()));
        assert!(!live.insert("aa/0", &opened()));
        let reader = Reader::new(&live, "aa/0");
        assert!(live.idle(Duration::ZERO).is_empty());
        drop(reader);
        std::thread::sleep(Duration::from_millis(2));
        assert_eq!(live.idle(Duration::ZERO), ["aa"]);
        assert!(live.url("aa/0").is_none());
    }
}
