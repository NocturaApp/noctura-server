//! Partea din bucla seed-ului (`seed_keep.rs`) pentru filmele din S3: le aduce în
//! cache cât încap în limită, apoi le seed-ează de acolo ca pe cele de pe disc.
//! Un film care nu mai e în catalog iese și din cache, ca să nu țină loc degeaba.

use std::path::Path;
use std::sync::Arc;

use librqbit::Session;

use crate::admin_space::size_of;
use crate::catalog::Catalog;
use crate::media_scan::Place;
use crate::s3_cache::{bring, cached, place_of};
use crate::seed_one::seed_one;
use crate::state::State;

const GB: u64 = 1_000_000_000;

pub async fn seed_from_s3(state: &State, session: &Arc<Session>, catalog: &Catalog) {
    let limit = state.media.settings.seed.s3_cache_gb * GB;
    let Some(s3) = &state.media.s3 else {
        return;
    };
    if limit == 0 {
        return;
    }
    let cache = state.config.s3_cache();
    drop_gone(&cache, catalog);
    for found in &catalog.files {
        let Place::S3(key) = &found.place else {
            continue;
        };
        if state.seeds.get(&found.id).is_some() {
            continue;
        }
        let Some(path) = place_of(&cache, found) else {
            continue;
        };
        if cached(&cache, found).is_none() {
            if size_of(&cache) + found.size > limit {
                continue;
            }
            println!("noctura-server: aduc din S3 în cache {}", found.path);
            if let Err(error) = bring(&state.media.client, s3, key, &path).await {
                eprintln!("noctura-server: nu pot aduce {}: {error:#}", found.path);
                continue;
            }
        }
        seed_one(state, session, found, &path).await;
    }
}

/// Fără niciun film din S3 în catalog, poate doar bucketul nu răspunde acum;
/// atunci nu ștergem nimic, ca să nu aducem totul din nou.
fn drop_gone(cache: &Path, catalog: &Catalog) {
    let from_s3 = catalog
        .files
        .iter()
        .any(|found| matches!(found.place, Place::S3(_)));
    let Ok(entries) = std::fs::read_dir(cache) else {
        return;
    };
    if !from_s3 {
        return;
    }
    for entry in entries.flatten() {
        let id = entry.file_name().to_string_lossy().into_owned();
        if catalog.file(&id).is_none() {
            let _ = std::fs::remove_dir_all(entry.path());
        }
    }
}
