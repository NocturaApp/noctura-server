//! Cache-ul local al filmelor din S3 (`data/server/s3-cache/{id}/{nume}`). Un
//! client BitTorrent cere bucăți de oriunde din film, iar torrentul se face din
//! fișierul întreg, deci filmul vine o dată întreg din bucket și apoi se seed-ează
//! și se servește de pe disc. Limita e `[seed] s3_cache_gb`; 0 îl oprește.

use std::path::{Path, PathBuf};
use std::time::Duration;

use futures::StreamExt;
use tokio::io::AsyncWriteExt;

use crate::media_scan::Found;
use crate::s3::S3;

/// O descărcare mare poate ține ore; S3 verifică semnătura doar la început.
const SIGNED_FOR: Duration = Duration::from_secs(3600);

/// Unde stă filmul în cache; numele e cel din bucket, ca torrentul să-l păstreze.
pub fn place_of(cache: &Path, found: &Found) -> Option<PathBuf> {
    let name = Path::new(&found.path).file_name()?;
    Some(cache.join(&found.id).join(name))
}

/// Filmul e în cache doar întreg: o descărcare pe jumătate are alt nume (`.part`).
pub fn cached(cache: &Path, found: &Found) -> Option<PathBuf> {
    let path = place_of(cache, found)?;
    let meta = std::fs::metadata(&path).ok()?;
    match meta.len() == found.size {
        true => Some(path),
        false => None,
    }
}

/// Aduce filmul întreg din bucket; abia la sfârșit primește numele adevărat.
pub async fn bring(
    client: &reqwest::Client,
    s3: &S3,
    key: &str,
    path: &Path,
) -> anyhow::Result<()> {
    if let Some(folder) = path.parent() {
        tokio::fs::create_dir_all(folder).await?;
    }
    let part = path.with_extension("part");
    let answer = client.get(s3.read_url(key, SIGNED_FOR)).send().await?;
    let answer = answer.error_for_status()?;
    let mut file = tokio::fs::File::create(&part).await?;
    let mut body = answer.bytes_stream();
    while let Some(chunk) = body.next().await {
        file.write_all(&chunk?).await?;
    }
    file.flush().await?;
    tokio::fs::rename(&part, path).await?;
    Ok(())
}
