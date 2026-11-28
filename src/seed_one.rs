//! Un film intră în seed: torrentul lui (făcut sau ținut minte, `seed_make.rs`),
//! pornit în sesiune (`seed_add.rs`), apoi linkurile lui. Cu o adresă publică HTTPS
//! (`[addon] public_url`), torrentul și magnetul au și sursa web a serverului, ca
//! filmul să se poată descărca și când nimeni altcineva nu-l are.

use std::path::Path;
use std::sync::Arc;

use librqbit::Session;
use percent_encoding::{NON_ALPHANUMERIC, utf8_percent_encode};

use crate::media_scan::Found;
use crate::seed_add::add;
use crate::seed_make::{torrent_for, with_webseed};
use crate::seeds::Seeded;
use crate::state::State;

pub async fn seed_one(state: &State, session: &Arc<Session>, found: &Found, path: &Path) {
    let (Some(folder), Some(name)) = (path.parent(), path.file_name()) else {
        return;
    };
    let name = name.to_string_lossy().into_owned();
    let cache = state.config.torrents();
    let trackers = state.media.settings.seed.trackers.clone();
    let file = path.to_path_buf();
    let made = tokio::task::spawn_blocking(move || torrent_for(&cache, &file, &trackers)).await;
    let torrent = match made {
        Ok(Ok(torrent)) => torrent,
        Ok(Err(error)) => return eprintln!("noctura-server: nu fac torrentul {name}: {error:#}"),
        Err(error) => return eprintln!("noctura-server: nu fac torrentul {name}: {error}"),
    };
    let info_hash = match add(session, torrent.clone(), folder).await {
        Ok(info_hash) => info_hash,
        Err(error) => return eprintln!("noctura-server: nu pot seed-a {name}: {error:#}"),
    };
    let web = web_folder(state, &found.id);
    let mut magnet = format!("magnet:?xt=urn:btih:{info_hash}&dn={}", encode(&name));
    for tracker in &state.media.settings.seed.trackers {
        magnet.push_str(&format!("&tr={}", encode(tracker)));
    }
    let torrent = match &web {
        Some(folder) => {
            // În magnet, sursa web e chiar fișierul; în `.torrent`, folderul lui.
            let file = format!("{folder}{}", encode(&name));
            magnet.push_str(&format!("&ws={}", encode(&file)));
            with_webseed(&torrent, folder)
        }
        None => torrent,
    };
    println!("noctura-server: seed pentru {name} ({info_hash})");
    let seeded = Seeded {
        info_hash,
        name,
        torrent,
        magnet,
    };
    state.seeds.put(&found.id, seeded);
}

/// `https://…/addon/seed/{id}/`; doar HTTPS, altfel oricine de pe drum ar putea
/// schimba filmul (clientul Noctura nici nu folosește altfel o sursă web).
fn web_folder(state: &State, id: &str) -> Option<String> {
    let public = state.media.settings.addon.public_url.as_deref()?;
    if !public.starts_with("https://") {
        return None;
    }
    Some(format!("{}/addon/seed/{id}/", public.trim_end_matches('/')))
}

fn encode(text: &str) -> String {
    utf8_percent_encode(text, NON_ALPHANUMERIC).to_string()
}
