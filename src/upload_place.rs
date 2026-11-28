//! Unde stau filmele cât timp se încarcă din pagina „Adaugă”: în folderul
//! serverului (sau al datelor, `upload_folder`), sub `.noctura-uploads/{id}/`. Folderul e ascuns, deci catalogul nu
//! le vede până la „Publică”, care le mută lângă celelalte (pe același disc, deci
//! imediat). Fiecare încărcare are `ticket.json` (calea și mărimea) și `file`.

use std::path::{Path, PathBuf};
use std::time::Duration;

use axum::http::StatusCode;
use serde::{Deserialize, Serialize};

use crate::state::State;

const STAGING: &str = ".noctura-uploads";

/// O încărcare lăsată neterminată atâta timp se șterge.
const FORGET_AFTER: Duration = Duration::from_secs(2 * 24 * 3600);

#[derive(Deserialize, Serialize)]
pub struct Ticket {
    /// Calea din browser, de pildă „Show/Season 1/Show.S01E02.mkv”: și folderele
    /// ajută la ghicit titlul.
    pub path: String,
    pub size: u64,
}

pub struct Upload {
    pub dir: PathBuf,
    pub ticket: Ticket,
}

impl Upload {
    pub fn file(&self) -> PathBuf {
        self.dir.join("file")
    }

    /// Cât a sosit până acum.
    pub fn received(&self) -> u64 {
        std::fs::metadata(self.file()).map_or(0, |meta| meta.len())
    }
}

/// Motivul refuzului e un cuvânt, tradus în pagină (`web/words.js`).
pub type Refusal = (StatusCode, &'static str);

/// Folderul serverului (`folder` din `noctura-server.toml`) sau, pe un server doar
/// cu S3, `server/uploads` din folderul de date (filmul urcă apoi în bucket,
/// `upload_send.rs`). Fără niciunul, 409.
pub fn upload_folder(state: &State) -> Result<PathBuf, Refusal> {
    if let Some(folder) = &state.media.settings.folder {
        return Ok(folder.clone());
    }
    match &state.media.s3 {
        Some(_) => Ok(state.config.data.join("server").join("uploads")),
        None => Err((StatusCode::CONFLICT, "no-folder")),
    }
}

pub fn upload_dir(folder: &Path, id: &str) -> PathBuf {
    folder.join(STAGING).join(id)
}

/// Id-ul vine din adresă: doar hex, ca să nu poată ieși din folder.
pub fn find_upload(folder: &Path, id: &str) -> Option<Upload> {
    if id.len() != 64 || !id.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    let dir = upload_dir(folder, id);
    let text = std::fs::read_to_string(dir.join("ticket.json")).ok()?;
    let ticket = serde_json::from_str(&text).ok()?;
    Some(Upload { dir, ticket })
}

/// Încărcările vechi, uitate (pagina închisă la jumătate), nu țin discul ocupat.
pub fn forget_old(folder: &Path) {
    let Ok(entries) = std::fs::read_dir(folder.join(STAGING)) else {
        return;
    };
    for entry in entries.flatten() {
        let changed = entry.metadata().and_then(|meta| meta.modified());
        let old = changed.is_ok_and(|at| at.elapsed().is_ok_and(|age| age > FORGET_AFTER));
        if old && let Err(error) = std::fs::remove_dir_all(entry.path()) {
            eprintln!("noctura-server: nu pot șterge o încărcare veche: {error}");
        }
    }
}
