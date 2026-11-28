//! Filmul încărcat, mutat în folderul serverului sub numele lui nou. Titlul ales
//! în pagină se ține minte în `matches.db` sub cheia pe care catalogul o va
//! ghici din noul nume, deci catalogul îl găsește fără să mai caute în Cinemeta.

use std::path::Path;

use crate::cinemeta::Meta;
use crate::matches::Matches;
use crate::media_name::guess;
use crate::upload_place::Upload;

pub enum Moved {
    Done,
    /// Există deja un fișier cu numele ăsta; nu-l suprascriem.
    Taken,
    /// Din numele nou nu se poate citi un titlu (de pildă un titlu gol).
    Unreadable,
}

pub fn move_in(
    matches: &Path,
    folder: &Path,
    upload: &Upload,
    relative: &str,
    kind: &str,
    found: Option<&Meta>,
) -> anyhow::Result<Moved> {
    let guessed = guess(relative);
    if guessed.title.is_empty() {
        return Ok(Moved::Unreadable);
    }
    let target = folder.join(relative);
    if target.exists() {
        return Ok(Moved::Taken);
    }
    // Întâi potrivirea, apoi mutarea: o citire a catalogului chiar între ele
    // găsește deja titlul ales.
    if let Some(meta) = found {
        let matches = Matches::open(matches)?;
        matches.save(kind, &guessed.title, guessed.year, Some(&meta.to_match()))?;
    }
    if let Some(parent) = target.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::rename(upload.file(), &target)?;
    std::fs::remove_dir_all(&upload.dir)?;
    Ok(Moved::Done)
}
