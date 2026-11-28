//! Biblioteca fiecărui cont: aceeași bază de date ca a aplicației (`noctura-library`),
//! dar într-un fișier al contului, deci cu istoricul și „unde ai rămas” separate.

use noctura_library::Library;

use crate::accounts::Accounts;
use crate::album_files::remove_album;
use crate::config::Config;

pub fn open(config: &Config, account_id: i64) -> anyhow::Result<Library> {
    Library::open(&config.user_library(account_id))
}

/// Șterge contul cu tot cu biblioteca lui (și fișierele WAL ale SQLite).
pub fn remove_account(config: &Config, account_id: i64) -> anyhow::Result<()> {
    let accounts = Accounts::open(&config.accounts())?;
    // Albumele contului pleacă odată cu el, cu tot cu poze: nu le mai vede nimeni.
    for album_id in accounts.owned_albums(account_id)? {
        remove_album(config, &accounts, album_id)?;
    }
    accounts.remove(account_id)?;
    let path = config.user_library(account_id);
    for suffix in ["", "-wal", "-shm"] {
        let file = format!("{}{suffix}", path.display());
        match std::fs::remove_file(&file) {
            Ok(()) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => return Err(error.into()),
        }
    }
    Ok(())
}
