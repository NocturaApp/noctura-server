//! Unde stau pozele pe disc: `server/photos/{album}/{id}.{ext}` în folderul de
//! date, cu `{id}.thumb.jpg` (miniatura) și `{id}.medium.jpg` (pentru ecran) lângă.
//! Tot aici se șterg, împreună cu rândurile lor și cu locul lor din cotă.

use std::path::PathBuf;

use crate::accounts::Accounts;
use crate::config::Config;
use crate::photos::Photo;

#[derive(Clone, Copy)]
pub enum Size {
    Thumb,
    Medium,
    Full,
}

impl Size {
    pub fn named(name: &str) -> Option<Size> {
        match name {
            "thumb" => Some(Size::Thumb),
            "medium" => Some(Size::Medium),
            "full" => Some(Size::Full),
            _ => None,
        }
    }
}

pub fn album_dir(config: &Config, album_id: i64) -> PathBuf {
    config.photos().join(album_id.to_string())
}

pub fn photo_path(config: &Config, photo: &Photo, size: Size) -> PathBuf {
    let name = match size {
        Size::Thumb => format!("{}.thumb.jpg", photo.id),
        Size::Medium => format!("{}.medium.jpg", photo.id),
        Size::Full => format!("{}.{}", photo.id, photo.ext),
    };
    album_dir(config, photo.album_id).join(name)
}

/// Locul pozei în cota proprietarului (`owned.rs`).
pub fn quota_path(photo: &Photo) -> String {
    format!("photos/{}/{}", photo.album_id, photo.id)
}

pub fn remove_photo(config: &Config, accounts: &Accounts, photo: &Photo) -> anyhow::Result<()> {
    for size in [Size::Thumb, Size::Medium, Size::Full] {
        let _ = std::fs::remove_file(photo_path(config, photo, size));
    }
    accounts.disown(&quota_path(photo))?;
    accounts.remove_photo(photo.id)
}

pub fn remove_album(config: &Config, accounts: &Accounts, album_id: i64) -> anyhow::Result<()> {
    for photo in accounts.photos(album_id)? {
        accounts.disown(&quota_path(&photo))?;
    }
    match std::fs::remove_dir_all(album_dir(config, album_id)) {
        Ok(()) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => return Err(error.into()),
    }
    accounts.remove_album(album_id)
}
