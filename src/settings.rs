//! Fișierul de configurare al serverului, `server/noctura-server.toml` din folderul
//! de date: unde stau filmele și serialele (un folder, un bucket S3 sau amândouă)
//! și add-on-ul Stremio: public (fără cont) sau privat (doar cu autentificare).
//! Cheile S3 stau doar aici, pe server. Fără fișier, serverul e ca înainte.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

pub use crate::seed_settings::SeedSettings;

/// Portul add-on-ului Stremio, ascultat doar pe 127.0.0.1 (vezi `addon_listen.rs`).
pub const ADDON_PORT: u16 = 8788;
pub const CINEMETA: &str = "https://v3-cinemeta.strem.io";

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    /// Folderul cu filme și seriale, citit cu tot cu subfoldere.
    pub folder: Option<PathBuf>,
    pub s3: Option<S3Settings>,
    #[serde(default)]
    pub addon: AddonSettings,
    /// Seed-ul filmelor din folder în rețeaua BitTorrent; oprit dacă lipsește.
    #[serde(default)]
    pub seed: SeedSettings,
}

/// `Serialize` pentru asistentul de la prima pornire, care scrie fișierul (`setup_place.rs`).
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct S3Settings {
    /// De exemplu `https://s3.eu-west-1.amazonaws.com` sau adresa R2, B2, MinIO.
    pub endpoint: String,
    pub region: String,
    pub bucket: String,
    #[serde(default)]
    pub prefix: String,
    pub access_key: String,
    pub secret_key: String,
}

/// Cine vede filmele serverului.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    /// Oricine are linkul: `/addon/manifest.json`, pentru Stremio și Noctura.
    Public,
    /// Doar cu autentificare: contul din Noctura sau linkul personal de Stremio.
    #[default]
    Private,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AddonSettings {
    #[serde(default)]
    pub mode: Mode,
    /// În modul privat, Stremio intră doar cu linkul personal (`addon-link`);
    /// `false` îl oprește, iar filmele merg doar din Noctura, cu cont și parolă.
    #[serde(default = "yes")]
    pub stremio_links: bool,
    #[serde(default = "addon_port")]
    pub port: u16,
    /// Adresa HTTPS din fața add-on-ului (reverse proxy), pentru linkul de Stremio.
    pub public_url: Option<String>,
    /// De unde vin posterele și id-urile IMDb; gol înseamnă fără metadate.
    #[serde(default = "cinemeta")]
    pub cinemeta: String,
}

impl Default for AddonSettings {
    fn default() -> AddonSettings {
        AddonSettings {
            mode: Mode::Private,
            stremio_links: true,
            port: ADDON_PORT,
            public_url: None,
            cinemeta: CINEMETA.to_string(),
        }
    }
}

fn yes() -> bool {
    true
}

fn addon_port() -> u16 {
    ADDON_PORT
}

fn cinemeta() -> String {
    CINEMETA.to_string()
}

impl Settings {
    /// Fișierul lipsă înseamnă „fără bibliotecă proprie”; unul greșit e o eroare.
    pub fn read(path: &Path) -> anyhow::Result<Settings> {
        let text = match std::fs::read_to_string(path) {
            Ok(text) => text,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                return Ok(Settings::default());
            }
            Err(error) => return Err(error.into()),
        };
        warn_if_readable_by_others(path);
        let settings = toml::from_str(&text)
            .map_err(|error| anyhow::anyhow!("{}: {error}", path.display()))?;
        Ok(settings)
    }

    /// Serverul are filme proprii, deci și add-on Stremio.
    pub fn has_media(&self) -> bool {
        self.folder.is_some() || self.s3.is_some()
    }
}

/// În fișier stau cheile S3, deci n-ar trebui să-l poată citi alți utilizatori.
#[cfg(unix)]
fn warn_if_readable_by_others(path: &Path) {
    use std::os::unix::fs::PermissionsExt;
    if let Ok(meta) = std::fs::metadata(path)
        && meta.permissions().mode() & 0o077 != 0
    {
        eprintln!(
            "noctura-server: atenție, {} se poate citi și de alți utilizatori (chmod 600)",
            path.display()
        );
    }
}

#[cfg(not(unix))]
fn warn_if_readable_by_others(_path: &Path) {}
