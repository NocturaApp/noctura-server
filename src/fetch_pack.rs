//! Un pachet de sezon adus din pagina „Adaugă”: un torrent cu mai multe episoade
//! (`S01E04`, `1x04`…) devine câte o încărcare pe episod, cu previzualizarea și
//! „Publică” ale lui. Episoadele se aduc pe rând, în fundal, fiecare cerând doar
//! fișierul lui (`Pick::Index`), ca discul și rețeaua să nu ia tot deodată.

use std::path::{Path, PathBuf};

use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use noctura_torrent::{Pick, Video, episode_in_name};
use serde_json::{Value, json};

use crate::accounts::Account;
use crate::ask_videos::videos;
use crate::fetch_copy::copy;
use crate::fetch_source::open_torrent;
use crate::state::State;
use crate::upload_names::clean_path;
use crate::upload_place::upload_dir;
use crate::upload_start::new_upload;

/// Episoadele din torrent, dacă sunt cel puțin două; altfel e un film obișnuit.
pub async fn episodes(state: &State, source: &str) -> Option<Vec<Video>> {
    let listed = videos(&state.asks, source).await.ok()?;
    let mut episodes = Vec::new();
    for video in listed {
        if episode_in_name(&video.name).is_some() {
            episodes.push(video);
        }
    }
    (episodes.len() >= 2).then_some(episodes)
}

pub fn start_pack(
    state: &State,
    account: &Account,
    folder: &Path,
    source: &str,
    episodes: Vec<Video>,
) -> Response {
    let mut total = 0;
    for episode in &episodes {
        total += episode.len;
    }
    if let Some(Err(refused)) = state.accounts().map(|a| a.check_quota(account.id, total)) {
        return refused.into_response();
    }
    let mut started: Vec<Value> = Vec::new();
    let mut queue: Vec<(usize, PathBuf)> = Vec::new();
    for episode in episodes {
        // Numele poate avea foldere din torrent; contează ultimul.
        let name = episode.name.rsplit(['/', '\\']).next().unwrap_or("");
        let Some(path) = clean_path(name) else {
            continue;
        };
        let Ok(id) = new_upload(folder, path.clone(), episode.len) else {
            return StatusCode::INTERNAL_SERVER_ERROR.into_response();
        };
        queue.push((episode.index, upload_dir(folder, &id)));
        started.push(json!({ "id": id, "path": path, "size": episode.len }));
    }
    tokio::spawn(bring_all(state.clone(), source.to_string(), queue));
    Json(json!({ "uploads": started })).into_response()
}

async fn bring_all(state: State, source: String, queue: Vec<(usize, PathBuf)>) {
    for (index, dir) in queue {
        match open_torrent(&state, &source, Pick::Index(index)).await {
            Ok(fetched) => copy(fetched, dir, state.asks.clone()).await,
            Err(_) => {
                let _ = std::fs::write(dir.join("failed"), b"");
            }
        }
    }
}
