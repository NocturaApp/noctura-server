//! Catalogul așa cum îl vede un cont (`sight.rs`): fără fișierele pe care nu le
//! poate vedea și fără titlurile rămase goale. Celelalte locuri (lista, redarea,
//! add-on-ul) folosesc apoi catalogul ăsta ca pe cel întreg, deci nu pot uita
//! verificarea.

use std::sync::Arc;

use crate::accounts::Account;
use crate::catalog::{Catalog, Entry};
use crate::roles::Role;
use crate::sight::Sight;
use crate::state::State;

impl Sight {
    pub fn catalog(&self, all: &Catalog) -> Catalog {
        let mut files = Vec::new();
        // Locul fiecărui fișier în catalogul nou, ca intrările să arate tot spre el.
        let mut moved: Vec<Option<usize>> = Vec::new();
        for found in &all.files {
            match self.sees(&found.path) {
                true => {
                    moved.push(Some(files.len()));
                    files.push(found.clone());
                }
                false => moved.push(None),
            }
        }
        let mut titles = Vec::new();
        for shown in &all.titles {
            let mut title = shown.clone();
            title.entries = Vec::new();
            for entry in &shown.entries {
                if let Some(file) = moved[entry.file] {
                    title.entries.push(Entry {
                        episode: entry.episode,
                        file,
                    });
                }
            }
            if !title.entries.is_empty() {
                titles.push(title);
            }
        }
        Catalog { titles, files }
    }
}

impl State {
    /// Catalogul contului; `None` = fără cont (add-on public).
    pub fn catalog_for(&self, account: Option<&Account>) -> Arc<Catalog> {
        let all = self.media.shelf.get();
        if account.is_some_and(|account| account.role == Role::Administrator) {
            return all;
        }
        // Dacă `accounts.db` nu se poate citi, mai bine nimic decât prea mult.
        match self
            .accounts()
            .map(|accounts| Sight::of(&accounts, account))
        {
            Some(Ok(sight)) => Arc::new(sight.catalog(&all)),
            _ => Arc::new(Catalog {
                titles: Vec::new(),
                files: Vec::new(),
            }),
        }
    }
}
