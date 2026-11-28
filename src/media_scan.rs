//! Fișierele video ale serverului: din folderul local (cu subfoldere) și din
//! bucketul S3 (vezi `s3.rs`). Restul fișierelor (subtitrări, poze, mostre) nu
//! intră în catalog.

use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};

#[derive(Clone, Debug)]
pub struct Found {
    /// Id-ul din adresa filmului: rămâne același după o nouă citire a bibliotecii,
    /// ca un film pornit să meargă mai departe.
    pub id: String,
    /// Calea relativă la folder sau la bucket, cu `/`; după ea se ghicește titlul.
    pub path: String,
    pub size: u64,
    pub place: Place,
}

#[derive(Clone, Debug)]
pub enum Place {
    Disk(PathBuf),
    /// Cheia obiectului din bucket.
    S3(String),
}

impl Found {
    pub fn new(path: String, size: u64, place: Place) -> Found {
        let whole = match &place {
            Place::Disk(file) => format!("disk:{}", file.display()),
            Place::S3(key) => format!("s3:{key}"),
        };
        let mut id = String::new();
        for byte in &Sha256::digest(whole.as_bytes())[..8] {
            id.push_str(&format!("{byte:02x}"));
        }
        Found {
            id,
            path,
            size,
            place,
        }
    }
}

const VIDEO: [&str; 7] = ["mp4", "mkv", "avi", "mov", "m4v", "webm", "ts"];

/// Un film, nu o mostră de 30 de secunde din release.
pub fn is_video(path: &str) -> bool {
    let lower = path.to_lowercase();
    let Some((stem, extension)) = lower.rsplit_once('.') else {
        return false;
    };
    VIDEO.contains(&extension) && !stem.ends_with("sample")
}

/// Toate filmele din `root`; un subfolder care nu se poate citi se sare.
pub fn scan_folder(root: &Path) -> Vec<Found> {
    let mut found = Vec::new();
    let mut folders = vec![root.to_path_buf()];
    while let Some(folder) = folders.pop() {
        let entries = match std::fs::read_dir(&folder) {
            Ok(entries) => entries,
            Err(error) => {
                eprintln!("noctura-server: nu pot citi {}: {error}", folder.display());
                continue;
            }
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let hidden = entry.file_name().to_string_lossy().starts_with('.');
            let Ok(meta) = entry.metadata() else { continue };
            if hidden {
                continue;
            }
            if meta.is_dir() {
                folders.push(path);
            } else if let Some(relative) = relative(root, &path)
                && is_video(&relative)
            {
                found.push(Found::new(relative, meta.len(), Place::Disk(path)));
            }
        }
    }
    found
}

fn relative(root: &Path, path: &Path) -> Option<String> {
    let inside = path.strip_prefix(root).ok()?;
    Some(inside.to_string_lossy().replace('\\', "/"))
}
