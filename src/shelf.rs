//! Catalogul de acum, împărțit de toate cererile add-on-ului. Se citește la
//! pornire și apoi la fiecare jumătate de oră, ca un film pus între timp în folder
//! sau în bucket să apară singur, și imediat după un „Publică” din pagina
//! „Adaugă” (`wake`). O citire nouă înlocuiește catalogul întreg.

use std::path::PathBuf;
use std::sync::{Arc, RwLock};
use std::time::Duration;

use crate::catalog::Catalog;
use crate::media_scan::scan_folder;
use crate::s3::S3;
use crate::settings::Settings;
use crate::shelf_match::match_titles;

const EVERY: Duration = Duration::from_secs(30 * 60);

#[derive(Clone, Default)]
pub struct Shelf {
    now: Arc<RwLock<Arc<Catalog>>>,
    /// Un film publicat cere o citire nouă acum, nu peste o jumătate de oră.
    soon: Arc<tokio::sync::Notify>,
    /// Un catalog nou trezește bucla seed-ului, ca un film publicat să intre în
    /// seed acum, nu peste zece minute.
    changed: Arc<tokio::sync::Notify>,
}

impl Shelf {
    pub fn get(&self) -> Arc<Catalog> {
        let now = self
            .now
            .read()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        now.clone()
    }

    /// Dacă o citire e chiar în curs, mai urmează una după ea.
    pub fn wake(&self) {
        self.soon.notify_one();
    }

    /// Așteaptă următorul catalog; unul pus între timp nu se pierde.
    pub async fn changed(&self) {
        self.changed.notified().await;
    }

    fn put(&self, catalog: Catalog) {
        let mut now = self
            .now
            .write()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        *now = Arc::new(catalog);
        self.changed.notify_one();
    }
}

/// Ce are serverul pentru add-on: setările, bucketul și catalogul.
#[derive(Clone)]
pub struct Media {
    pub settings: Settings,
    pub s3: Option<S3>,
    pub shelf: Shelf,
    /// Unde țin minte răspunsurile Cinemeta (vezi `matches.rs`).
    pub matches: PathBuf,
    /// Pentru Cinemeta și S3.
    pub client: reqwest::Client,
}

pub async fn keep_fresh(media: Media) {
    let client = media.client.clone();
    loop {
        let files = read_files(&media, &client).await;
        let mut catalog = Catalog::group(files);
        // Prima dată catalogul apare imediat, cu numele din fișiere; posterele vin după.
        if media.shelf.get().titles.is_empty() {
            media.shelf.put(Catalog::group(catalog.files.clone()));
        }
        let base = &media.settings.addon.cinemeta;
        if let Err(error) = match_titles(&mut catalog, &client, base, &media.matches).await {
            eprintln!("noctura-server: nu pot ține minte metadatele: {error:#}");
        }
        println!(
            "noctura-server: catalogul are {} titluri",
            catalog.titles.len()
        );
        media.shelf.put(catalog);
        let _ = tokio::time::timeout(EVERY, media.shelf.soon.notified()).await;
    }
}

/// Un bucket care nu răspunde nu ascunde filmele din folder, și invers.
async fn read_files(media: &Media, client: &reqwest::Client) -> Vec<crate::media_scan::Found> {
    let mut files = Vec::new();
    if let Some(folder) = media.settings.folder.clone() {
        match tokio::task::spawn_blocking(move || scan_folder(&folder)).await {
            Ok(found) => files.extend(found),
            Err(error) => eprintln!("noctura-server: nu pot citi folderul: {error}"),
        }
    }
    if let Some(s3) = &media.s3 {
        match s3.list(client).await {
            Ok(found) => files.extend(found),
            Err(error) => eprintln!("noctura-server: nu pot citi bucketul S3: {error:#}"),
        }
    }
    files
}
