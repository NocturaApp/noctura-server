//! Bucla seed-ului: la pornire, după fiecare catalog nou și măcar la 10 minute,
//! filmele noi din folder intră în seed, iar cele care nu mai sunt în catalog ies.
//! Doar ce vede add-on-ul public (titlurile fără bibliotecă): un film dintr-o
//! bibliotecă e doar pentru anumite conturi, deci nu-l dăm întregii lumi. Filmele din S3 se seed-ează doar
//! din cache-ul local, după cele de pe disc (`s3_cache_keep.rs`).

use std::sync::Arc;
use std::time::Duration;

use librqbit::Session;

use crate::catalog::Catalog;
use crate::media_scan::Place;
use crate::s3_cache_keep::seed_from_s3;
use crate::seed_add::remove;
use crate::seed_one::seed_one;
use crate::seed_session::open;
use crate::state::State;

const EVERY: Duration = Duration::from_secs(10 * 60);
/// Cât lăsăm catalogul să se citească prima dată.
const FIRST: Duration = Duration::from_secs(20);

pub async fn keep_seeding(state: State) {
    let settings = state.media.settings.seed.clone();
    let session = match open(state.config.seed_folder(), &settings).await {
        Ok(session) => session,
        Err(error) => {
            eprintln!("noctura-server: seed-ul nu pornește: {error:#}");
            return;
        }
    };
    println!(
        "noctura-server: seed pornit, portul {} (deschide-l în router)",
        settings.port
    );
    tokio::time::sleep(FIRST).await;
    loop {
        let catalog = state.catalog_for(None);
        stop_gone(&state, &session, &catalog).await;
        for found in &catalog.files {
            if state.seeds.get(&found.id).is_some() {
                continue;
            }
            if let Place::Disk(path) = &found.place {
                seed_one(&state, &session, found, path).await;
            }
        }
        seed_from_s3(&state, &session, &catalog).await;
        let _ = tokio::time::timeout(EVERY, state.media.shelf.changed()).await;
    }
}

/// Un film șters, mutat sau pus între timp într-o bibliotecă iese din seed.
async fn stop_gone(state: &State, session: &Arc<Session>, catalog: &Catalog) {
    for id in state.seeds.ids() {
        if catalog.file(&id).is_some() {
            continue;
        }
        if let Some(seeded) = state.seeds.remove(&id) {
            remove(session, &seeded.info_hash).await;
            println!("noctura-server: am oprit seed-ul pentru {}", seeded.name);
        }
    }
}
