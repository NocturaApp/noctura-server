//! Setările seed-ului (secțiunea `[seed]` din `noctura-server.toml`). E oprit
//! implicit: când pornește, filmele din folder fără bibliotecă ajung în rețeaua
//! BitTorrent publică, unde oricine cu linkul le poate descărca și vede adresa
//! IP a serverului. Deci doar administratorul îl pornește, cu bună știință.

use serde::Deserialize;

/// Portul pe care primim conexiuni de la alți clienți BitTorrent.
pub const SEED_PORT: u16 = 51413;
pub const TRACKER: &str = "udp://tracker.opentrackr.org:1337/announce";

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SeedSettings {
    #[serde(default)]
    pub enabled: bool,
    /// Portul trebuie deschis de mână în router: fără UPnP, serverul nu umblă
    /// singur la router.
    #[serde(default = "seed_port")]
    pub port: u16,
    /// Trackere anunțate în torentele făcute de server, pe lângă DHT. Aplicația
    /// Noctura nu folosește DHT fără VPN, deci fără tracker nu și-ar găsi serverul;
    /// `trackers = []` le oprește.
    #[serde(default = "trackers")]
    pub trackers: Vec<String>,
    /// Cât loc (GB) au filmele din S3 aduse pe disc ca să fie seed-uite
    /// (`s3_cache.rs`); 0 înseamnă că din S3 nu se seed-ează nimic.
    #[serde(default)]
    pub s3_cache_gb: u64,
}

impl Default for SeedSettings {
    fn default() -> SeedSettings {
        SeedSettings {
            enabled: false,
            port: SEED_PORT,
            trackers: trackers(),
            s3_cache_gb: 0,
        }
    }
}

fn seed_port() -> u16 {
    SEED_PORT
}

/// Un tracker public, deschis și vechi, ales pentru că merge de ani de zile.
fn trackers() -> Vec<String> {
    vec![TRACKER.to_string()]
}
