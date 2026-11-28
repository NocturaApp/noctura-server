//! Căutările add-on-ului în catalog: titlurile unui fel (`movie`, `series`),
//! un titlu după id, fișierele unui id Stremio și numele unui fișier. La seriale id-ul de stream are
//! și sezonul și episodul: `tt0903747:1:4`.

use crate::catalog::{Catalog, Shown};
use crate::media_scan::Found;

impl Catalog {
    /// Titlurile unui fel, după nume. Două titluri cu același id IMDb (de pildă
    /// „Sintel” și „Sintel 2010”) apar o singură dată.
    pub fn of_kind(&self, kind: &str) -> Vec<&Shown> {
        let mut list: Vec<&Shown> = Vec::new();
        for shown in &self.titles {
            if shown.kind == kind && !list.iter().any(|seen| seen.id == shown.id) {
                list.push(shown);
            }
        }
        list.sort_by_key(|shown| shown.name.to_lowercase());
        list
    }

    pub fn title(&self, kind: &str, id: &str) -> Option<&Shown> {
        self.titles
            .iter()
            .find(|shown| shown.kind == kind && shown.id == id)
    }

    /// Fișierele pentru un id de stream, din toate titlurile cu acel id.
    pub fn files_for(&self, kind: &str, stream_id: &str) -> Vec<&Found> {
        let (id, episode) = match kind {
            "series" => match split_episode(stream_id) {
                Some((id, episode)) => (id, Some(episode)),
                None => return Vec::new(),
            },
            _ => (stream_id, None),
        };
        let mut files = Vec::new();
        for shown in &self.titles {
            if shown.kind != kind || shown.id != id {
                continue;
            }
            for entry in &shown.entries {
                if entry.episode == episode {
                    files.push(&self.files[entry.file]);
                }
            }
        }
        files
    }

    pub fn file(&self, id: &str) -> Option<&Found> {
        self.files.iter().find(|found| found.id == id)
    }

    /// Numele de arătat pentru un fișier: „Sintel”, sau „Breaking Bad S01E04”.
    pub fn file_name(&self, id: &str) -> Option<String> {
        for shown in &self.titles {
            for entry in &shown.entries {
                if self.files[entry.file].id != id {
                    continue;
                }
                return match entry.episode {
                    Some((season, episode)) => {
                        Some(format!("{} S{season:02}E{episode:02}", shown.name))
                    }
                    None => Some(shown.name.clone()),
                };
            }
        }
        None
    }
}

/// `tt0903747:1:4` dă `tt0903747` și (1, 4).
fn split_episode(stream_id: &str) -> Option<(&str, (u32, u32))> {
    let (rest, episode) = stream_id.rsplit_once(':')?;
    let (id, season) = rest.rsplit_once(':')?;
    Some((id, (season.parse().ok()?, episode.parse().ok()?)))
}
