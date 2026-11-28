//! Descărcarea propriu-zisă, în fundal: octeții merg în `file` din folderul
//! încărcării, ca la o încărcare din pagină, deci previzualizarea și „Publică”
//! sunt aceleași. O eroare lasă un fișier `failed` lângă, citit de pagină.

use std::path::{Path, PathBuf};

use tokio::io::AsyncWriteExt;

use crate::ask::{self, Asks};
use crate::fetch_source::Fetched;

pub async fn copy(fetched: Fetched, dir: PathBuf, asks: Asks) {
    let Fetched {
        mut response,
        torrent,
        ..
    } = fetched;
    if let Err(error) = write_all(&mut response, &dir).await {
        eprintln!("noctura-server: descărcarea s-a oprit: {error:#}");
        // Încărcarea renunțată între timp nu mai are folder: atunci nimic de scris.
        let _ = std::fs::write(dir.join("failed"), b"");
    }
    if let Some(info_hash) = torrent {
        ask::release(&asks, info_hash);
    }
}

async fn write_all(response: &mut reqwest::Response, dir: &Path) -> anyhow::Result<()> {
    let mut file = tokio::fs::OpenOptions::new()
        .append(true)
        .open(dir.join("file"))
        .await?;
    while let Some(chunk) = response.chunk().await? {
        file.write_all(&chunk).await?;
    }
    file.flush().await?;
    Ok(())
}
