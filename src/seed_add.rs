//! Pune un film de pe disc în sesiunea de seed. Torrentul intră pe pauză, librqbit
//! verifică fișierul și abia dacă îl are întreg pornește. Altfel ar descărca de la
//! alții bucățile lipsă, scriind peste filmul din bibliotecă; mai bine îl scoatem.

use std::path::Path;
use std::sync::Arc;

use librqbit::api::TorrentIdOrHash;
use librqbit::{AddTorrent, AddTorrentOptions, AddTorrentResponse, Session};

/// Dă infohash-ul torrentului pornit.
pub async fn add(
    session: &Arc<Session>,
    torrent: Vec<u8>,
    folder: &Path,
) -> anyhow::Result<String> {
    let options = AddTorrentOptions {
        paused: true,
        // Fișierul există deja: librqbit îl folosește, nu-l refuză.
        overwrite: true,
        output_folder: Some(folder.to_string_lossy().into_owned()),
        ..Default::default()
    };
    let added = session
        .add_torrent(AddTorrent::from_bytes(torrent), Some(options))
        .await?;
    let handle = match added {
        AddTorrentResponse::Added(_, handle) => handle,
        AddTorrentResponse::AlreadyManaged(_, handle) => handle,
        AddTorrentResponse::ListOnly(_) => anyhow::bail!("librqbit a dat doar lista de fișiere"),
    };
    handle.wait_until_initialized().await?;
    let info_hash = handle.info_hash();
    if !handle.stats().finished {
        session
            .delete(TorrentIdOrHash::Hash(info_hash), false)
            .await?;
        anyhow::bail!("fișierul de pe disc nu e întreg sau s-a schimbat");
    }
    if handle.is_paused() {
        session.unpause(&handle).await?;
    }
    Ok(info_hash.as_string())
}

/// Scoate torrentul din sesiune, fără să atingă fișierul.
pub async fn remove(session: &Arc<Session>, info_hash: &str) {
    let Ok(hash) = info_hash.parse() else {
        return;
    };
    if let Err(error) = session.delete(TorrentIdOrHash::Hash(hash), false).await {
        eprintln!("noctura-server: nu pot opri seed-ul {info_hash}: {error:#}");
    }
}
