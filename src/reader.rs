//! O cerere care citește un film: cât trăiește `Reader`, filmul e în folosință
//! (vezi `live.rs`). Browserul poate ține o singură cerere deschisă o oră întreagă,
//! deci „ultima cerere” singură n-ar ajunge; `Reader` pleacă odată cu răspunsul,
//! fie că filmul s-a terminat, fie că omul a închis pagina.

use crate::live::Live;

pub struct Reader {
    live: Live,
    key: String,
}

impl Reader {
    pub fn new(live: &Live, key: &str) -> Reader {
        live.count_reader(key, true);
        Reader {
            live: live.clone(),
            key: key.to_string(),
        }
    }
}

impl Drop for Reader {
    fn drop(&mut self) {
        self.live.count_reader(&self.key, false);
    }
}
