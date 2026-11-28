//! Unde stau filmele, ales în asistentul de la prima pornire (`setup.rs`): un
//! folder (făcut dacă lipsește) sau un bucket S3, încercat înainte, ca o cheie
//! greșită să se vadă acum, nu după repornire. Se scriu în `noctura-server.toml`
//! peste ce era acolo (comentariile se pierd), iar serverul le citește la
//! următoarea pornire, ca orice schimbare a fișierului.

use std::path::Path;

use axum::http::StatusCode;

use crate::s3::S3;
use crate::settings::S3Settings;
use crate::state::State;
use crate::upload_place::Refusal;

pub async fn save_place(
    state: &State,
    folder: Option<&str>,
    s3: Option<&S3Settings>,
) -> Result<(), Refusal> {
    let refused = |code| (StatusCode::UNPROCESSABLE_ENTITY, code);
    let mut table = toml::Table::new();
    if let Some(folder) = folder {
        let folder = folder.trim();
        if !Path::new(folder).is_absolute() || std::fs::create_dir_all(folder).is_err() {
            return Err(refused("bad-folder"));
        }
        table.insert("folder".to_string(), folder.into());
    }
    if let Some(s3) = s3 {
        let answers = match S3::new(s3) {
            Ok(bucket) => bucket.list(&state.media.client).await.is_ok(),
            Err(_) => false,
        };
        let Ok(value) = toml::Value::try_from(s3) else {
            return Err(refused("bad-s3"));
        };
        match answers {
            true => table.insert("s3".to_string(), value),
            false => return Err(refused("bad-s3")),
        };
    }
    match write(&state.config.settings(), table) {
        Ok(()) => Ok(()),
        Err(error) => {
            eprintln!("noctura-server: nu pot scrie setările: {error:#}");
            Err((StatusCode::INTERNAL_SERVER_ERROR, "settings"))
        }
    }
}

/// Cheile noi peste fișierul de acum; cheile S3 cer ca fișierul să fie doar al nostru.
pub fn write(path: &Path, new: toml::Table) -> anyhow::Result<()> {
    let mut table: toml::Table = match std::fs::read_to_string(path) {
        Ok(text) => toml::from_str(&text)?,
        Err(_) => toml::Table::new(),
    };
    table.extend(new);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(path, toml::to_string(&table)?)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600))?;
    }
    Ok(())
}
