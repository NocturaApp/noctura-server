//! Ce face serverul cu o poză nouă (`photo_add.rs`), pe un fir de fundal: rândul
//! din bază, fișierul original, miniaturile și locul din cota proprietarului.
//! Un fișier care nu se poate citi ca poză se șterge la loc, cu tot cu rândul lui.

use crate::accounts::Accounts;
use crate::album_files::{Size, album_dir, photo_path, quota_path, remove_photo};
use crate::config::Config;
use crate::photo_sizes::make_sizes;
use crate::photos::Photo;

/// Rândul, fișierul și miniaturile; `None` dacă fișierul nu se poate citi ca poză.
pub fn store(
    config: &Config,
    mut photo: Photo,
    body: &[u8],
    owner: i64,
) -> anyhow::Result<Option<Photo>> {
    let accounts = Accounts::open(&config.accounts())?;
    photo.id = accounts.add_photo(&photo)?;
    std::fs::create_dir_all(album_dir(config, photo.album_id))?;
    let full = photo_path(config, &photo, Size::Full);
    std::fs::write(&full, body)?;
    let thumb = photo_path(config, &photo, Size::Thumb);
    let Ok(made) = make_sizes(&full, &thumb, &photo_path(config, &photo, Size::Medium)) else {
        remove_photo(config, &accounts, &photo)?;
        return Ok(None);
    };
    photo.width = made.width;
    photo.height = made.height;
    photo.taken = made.exif.taken;
    photo.camera = made.exif.camera;
    accounts.update_photo(&photo)?;
    accounts.own(&quota_path(&photo), owner, photo.size as u64)?;
    Ok(Some(photo))
}
