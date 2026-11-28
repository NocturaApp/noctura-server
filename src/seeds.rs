//! Filmele pe care serverul le seed-ează acum, după id-ul fișierului din catalog.
//! Le scrie bucla de seed (`seed_keep.rs`) și le citesc pagina web și adresele
//! `.torrent`, magnet și sursa web (`seed_routes.rs`). Fără seed, lista e goală.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard};

#[derive(Clone, Debug)]
pub struct Seeded {
    pub info_hash: String,
    /// Numele fișierului, care e și numele torrentului.
    pub name: String,
    /// Fișierul `.torrent`, cu sursa web în el dacă există adresă publică.
    pub torrent: Vec<u8>,
    pub magnet: String,
}

#[derive(Clone, Default)]
pub struct Seeds {
    all: Arc<Mutex<HashMap<String, Seeded>>>,
}

impl Seeds {
    /// Un task căzut ținând lacătul nu strică o listă; mergem mai departe cu ea.
    fn lock(&self) -> MutexGuard<'_, HashMap<String, Seeded>> {
        self.all
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    pub fn get(&self, file_id: &str) -> Option<Seeded> {
        self.lock().get(file_id).cloned()
    }

    pub fn put(&self, file_id: &str, seeded: Seeded) {
        self.lock().insert(file_id.to_string(), seeded);
    }

    pub fn remove(&self, file_id: &str) -> Option<Seeded> {
        self.lock().remove(file_id)
    }

    pub fn ids(&self) -> Vec<String> {
        let mut ids = Vec::new();
        for id in self.lock().keys() {
            ids.push(id.clone());
        }
        ids
    }
}
