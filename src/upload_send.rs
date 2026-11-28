//! Publicarea într-un server fără folder, doar cu S3: filmul încărcat urcă în
//! bucket sub numele lui nou, apoi copia de pe disc se șterge. Ca la mutarea în
//! folder (`upload_move.rs`), titlul ales se ține minte înainte, în `matches.db`.

use crate::cinemeta::Meta;
use crate::matches::Matches;
use crate::media_name::guess;
use crate::s3::S3;
use crate::state::State;
use crate::upload_move::Moved;
use crate::upload_place::Upload;

pub async fn send_in(
    state: &State,
    s3: &S3,
    upload: &Upload,
    relative: &str,
    kind: &str,
    found: Option<&Meta>,
) -> anyhow::Result<Moved> {
    let guessed = guess(relative);
    if guessed.title.is_empty() {
        return Ok(Moved::Unreadable);
    }
    // În bucket un obiect nou l-ar înlocui pe cel vechi fără să întrebe.
    let catalog = state.media.shelf.get();
    if catalog.files.iter().any(|file| file.path == relative) {
        return Ok(Moved::Taken);
    }
    if let Some(meta) = found {
        let matches = Matches::open(&state.media.matches)?;
        matches.save(kind, &guessed.title, guessed.year, Some(&meta.to_match()))?;
    }
    let key = s3.key_for(relative);
    s3.upload(&state.media.client, &key, &upload.file()).await?;
    std::fs::remove_dir_all(&upload.dir)?;
    Ok(Moved::Done)
}
