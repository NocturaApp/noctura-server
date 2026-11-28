//! Catalogul serverului: fișierele grupate pe titluri. Un film are unul sau mai
//! multe fișiere (de pildă 1080p și 4K), un serial are episoadele lui. La început
//! fiecare titlu are un id `noctura:…`; după Cinemeta (vezi `shelf.rs`) primește
//! id-ul IMDb, numele corect și posterul.

use crate::cinemeta::Match;
use crate::media_name::guess;
use crate::media_scan::Found;

#[derive(Debug, Default)]
pub struct Catalog {
    pub titles: Vec<Shown>,
    pub files: Vec<Found>,
}

#[derive(Clone, Debug)]
pub struct Shown {
    /// `tt…` după Cinemeta, `noctura:…` până atunci sau fără potrivire.
    pub id: String,
    /// `movie` sau `series`, ca în Stremio.
    pub kind: &'static str,
    pub name: String,
    pub year: Option<u16>,
    pub poster: String,
    pub entries: Vec<Entry>,
}

#[derive(Clone, Debug)]
pub struct Entry {
    /// Sezonul și episodul, la seriale.
    pub episode: Option<(u32, u32)>,
    /// Locul fișierului în `Catalog::files`.
    pub file: usize,
}

impl Catalog {
    /// Fișierele cu același titlu (și, la filme, același an) ajung la un singur titlu.
    pub fn group(files: Vec<Found>) -> Catalog {
        let mut titles: Vec<Shown> = Vec::new();
        for (file, found) in files.iter().enumerate() {
            let guessed = guess(&found.path);
            if guessed.title.is_empty() {
                continue;
            }
            let kind = match guessed.episode {
                Some(_) => "series",
                None => "movie",
            };
            let id = noctura_id(kind, &guessed.title, guessed.year);
            // La seriale anul apare doar în unele nume, deci nu desparte titlurile.
            let same = |shown: &&mut Shown| match kind {
                "series" => shown.kind == kind && shown.name.eq_ignore_ascii_case(&guessed.title),
                _ => shown.id == id,
            };
            let entry = Entry {
                episode: guessed.episode,
                file,
            };
            match titles.iter_mut().find(same) {
                Some(shown) => shown.entries.push(entry),
                None => titles.push(Shown {
                    id,
                    kind,
                    name: guessed.title,
                    year: guessed.year,
                    poster: String::new(),
                    entries: vec![entry],
                }),
            }
        }
        Catalog { titles, files }
    }
}

impl Shown {
    pub fn matched(&mut self, found: Match) {
        self.id = found.imdb_id;
        self.name = found.name;
        self.poster = found.poster;
        // Rămâne anul din numele fișierului dacă Cinemeta nu-l spune.
        self.year = found.year.or(self.year);
    }
}

/// `noctura:movie-sintel-2010`: din litere și cifre, ca să meargă în adrese.
fn noctura_id(kind: &str, title: &str, year: Option<u16>) -> String {
    let mut slug = String::new();
    for word in title.split(|c: char| !c.is_alphanumeric()) {
        if !word.is_empty() {
            slug.push('-');
            slug.push_str(&word.to_lowercase());
        }
    }
    match year {
        Some(year) => format!("noctura:{kind}{slug}-{year}"),
        None => format!("noctura:{kind}{slug}"),
    }
}
