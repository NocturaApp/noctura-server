//! Setările seed-ului (secțiunea `[seed]` din `noctura-server.toml`). E oprit
//! implicit: când pornește, filmele din folder fără bibliotecă ajung în rețeaua
//! BitTorrent publică, unde oricine cu linkul le poate descărca și vede adresa
//! IP a serverului. Deci doar administratorul îl pornește, cu bună știință.

use serde::Deserialize;

/// Portul pe care primim conexiuni de la alți clienți BitTorrent.
pub const SEED_PORT: u16 = 51413;

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SeedSettings {
    #[serde(default)]
    pub enabled: bool,
    /// Portul trebuie deschis de mână în router: fără UPnP, serverul nu umblă
    /// singur la router.
    #[serde(default = "seed_port")]
    pub port: u16,
    /// Trackere anunțate în torentele făcute de server, pe lângă DHT.
    #[serde(default)]
    pub trackers: Vec<String>,
}

impl Default for SeedSettings {
    fn default() -> SeedSettings {
        SeedSettings {
            enabled: false,
            port: SEED_PORT,
            trackers: Vec::new(),
        }
    }
}

fn seed_port() -> u16 {
    SEED_PORT
}
