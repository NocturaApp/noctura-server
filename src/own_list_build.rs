//! Lista din `GET /api/shelf` (`own_list.rs`), construită din catalog: titlurile
//! cu același id la un loc, fișierele în ordine, cu „unde ai rămas”, regula
//! titlului, părțile (`parts.rs`) și linkul magnet al celor seed-uite.

use std::collections::HashMap;

use serde::Serialize;

use crate::catalog::{Catalog, Shown};
use crate::own_progress::Spot;
use crate::parts::{part_of, piece_of};
use crate::state::State;
use crate::title_rules::{Rule, top_folder};

type Rules = HashMap<String, Rule>;

#[derive(Serialize)]
pub struct Title {
    pub id: String,
    pub kind: &'static str,
    pub name: String,
    pub year: Option<u16>,
    pub poster: String,
    pub library: Option<i64>,
    pub age: Option<u8>,
    /// „Kill Bill” pentru „Kill Bill: Vol. 2”, cu numărul părții (`parts.rs`).
    pub collection: Option<String>,
    pub part: Option<u32>,
    pub files: Vec<File>,
}

#[derive(Serialize)]
pub struct File {
    pub id: String,
    pub name: String,
    pub season: Option<u32>,
    pub episode: Option<u32>,
    pub size: u64,
    /// Secunde; 0 dacă contul nu l-a pornit.
    pub position: f64,
    pub duration: f64,
    pub finished: bool,
    /// Linkul magnet, doar dacă serverul seed-ează filmul (`seed_keep.rs`).
    pub magnet: Option<String>,
    /// Bucata unui film împărțit în fișiere („CD2” dă 2), redate una după alta.
    pub piece: Option<u32>,
}

pub fn titles(catalog: &Catalog, spots: &HashMap<String, Spot>, rules: &Rules) -> Vec<Title> {
    let mut titles: Vec<Title> = Vec::new();
    for shown in &catalog.titles {
        let files = files_of(catalog, shown, spots);
        match titles
            .iter_mut()
            .find(|t| t.kind == shown.kind && t.id == shown.id)
        {
            Some(title) => title.files.extend(files),
            None => titles.push(title_of(catalog, shown, files, rules)),
        }
    }
    for title in &mut titles {
        title
            .files
            .sort_by_key(|f| (f.season, f.episode, f.name.to_lowercase()));
    }
    titles.sort_by_key(|title| title.name.to_lowercase());
    titles
}

/// Regula titlului e a folderului primului lui fișier.
fn title_of(catalog: &Catalog, shown: &Shown, files: Vec<File>, rules: &Rules) -> Title {
    let path = &catalog.files[shown.entries[0].file].path;
    let rule = rules.get(top_folder(path)).copied().unwrap_or_default();
    // Doar la filme: la seriale „Part” e de obicei în numele episodului.
    let (collection, part) = match (shown.kind, part_of(&shown.name)) {
        ("movie", Some((collection, part))) => (Some(collection), Some(part)),
        _ => (None, None),
    };
    Title {
        id: shown.id.clone(),
        kind: shown.kind,
        name: shown.name.clone(),
        year: shown.year,
        poster: shown.poster.clone(),
        library: rule.library,
        age: rule.age,
        collection,
        part,
        files,
    }
}

fn files_of(catalog: &Catalog, shown: &Shown, spots: &HashMap<String, Spot>) -> Vec<File> {
    let mut files = Vec::new();
    for entry in &shown.entries {
        let found = &catalog.files[entry.file];
        let name = match found.path.rsplit_once('/') {
            Some((_, name)) => name,
            None => &found.path,
        };
        let spot = spots.get(&found.id).copied().unwrap_or(Spot {
            position: 0.,
            duration: 0.,
        });
        files.push(File {
            id: found.id.clone(),
            name: name.to_string(),
            season: entry.episode.map(|(season, _)| season),
            episode: entry.episode.map(|(_, episode)| episode),
            size: found.size,
            position: spot.position,
            duration: spot.duration,
            finished: spot.finished(),
            magnet: None,
            piece: piece_of(name),
        });
    }
    files
}

pub fn add_magnets(state: &State, titles: &mut [Title]) {
    for title in titles {
        for file in &mut title.files {
            file.magnet = state.seeds.get(&file.id).map(|seeded| seeded.magnet);
        }
    }
}
