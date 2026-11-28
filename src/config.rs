//! Unde stă fiecare lucru al serverului: biblioteca Mac-ului (de unde vin filmele),
//! conturile, biblioteca fiecărui cont și fișierul de configurare (vezi
//! `settings.rs`), toate în folderul de date al lui Noctura.

use std::path::PathBuf;

/// Portul ales dacă omul nu spune altul.
pub const PORT: u16 = 8787;

#[derive(Clone, Debug)]
pub struct Config {
    pub port: u16,
    /// Folderul `Noctura` din datele aplicației (pe macOS, ~/Library/Application Support/Noctura).
    pub data: PathBuf,
}

impl Config {
    pub fn new(port: u16) -> Config {
        let data = dirs::data_dir().unwrap_or_else(std::env::temp_dir);
        Config {
            port,
            data: data.join("Noctura"),
        }
    }

    /// Biblioteca aplicației: titlurile văzute pe acest calculator sunt lista de filme.
    pub fn library(&self) -> PathBuf {
        self.data.join("library.db")
    }

    /// Filmele și serialele proprii ale serverului, S3 și add-on-ul Stremio.
    pub fn settings(&self) -> PathBuf {
        self.data.join("server").join("noctura-server.toml")
    }

    /// Răspunsurile Cinemeta ținute minte (vezi `matches.rs`).
    pub fn matches(&self) -> PathBuf {
        self.data.join("server").join("matches.db")
    }

    /// Pozele albumelor, câte un folder pe album, cu miniaturile lângă (`album_files.rs`).
    pub fn photos(&self) -> PathBuf {
        self.data.join("server").join("photos")
    }

    /// Fișierele `.torrent` ale filmelor seed-uite, ținute minte (`seed_make.rs`).
    pub fn torrents(&self) -> PathBuf {
        self.data.join("server").join("torrents")
    }

    /// Folderul implicit al sesiunii de seed; filmele rămân unde sunt.
    pub fn seed_folder(&self) -> PathBuf {
        self.data.join("server").join("seed")
    }

    /// Filmele din S3 aduse întregi pe disc, pentru seed (`s3_cache.rs`).
    pub fn s3_cache(&self) -> PathBuf {
        self.data.join("server").join("s3-cache")
    }

    pub fn accounts(&self) -> PathBuf {
        self.data.join("server").join("accounts.db")
    }

    /// Biblioteca unui cont: istoricul și „unde ai rămas” doar ale lui. După id,
    /// nu după nume, ca un nume cu diacritice să nu încurce numele fișierului.
    pub fn user_library(&self, account_id: i64) -> PathBuf {
        let name = format!("{account_id}.db");
        self.data.join("server").join("users").join(name)
    }
}
