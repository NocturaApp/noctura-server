//! Ce e un fișier, după nume: „Sintel.2010.1080p.mp4” e filmul „Sintel” din 2010,
//! iar „Breaking.Bad.S01E04.720p.mkv” e episodul 4 din sezonul 1. Un nume fără
//! titlu („S01E04.mkv”) își ia titlul din folder, sărind peste „Season 1”.
//! Numărul episodului îl citește `noctura-torrent`, ca în aplicație.

use noctura_torrent::episode_in_name;

#[derive(Clone, Debug, PartialEq)]
pub struct Guess {
    pub title: String,
    pub year: Option<u16>,
    /// Sezonul și episodul; `None` la filme.
    pub episode: Option<(u32, u32)>,
}

/// Cuvintele de după titlu în numele de release, de unde nu mai e titlu.
const AFTER_TITLE: [&str; 22] = [
    "2160p", "1080p", "720p", "480p", "4k", "uhd", "bluray", "brrip", "bdrip", "webrip", "web",
    "web-dl", "hdtv", "dvdrip", "x264", "x265", "h264", "hevc", "hdr", "remux", "proper", "repack",
];

/// `path` e calea cu `/`, relativă la folderul sau la bucketul serverului.
pub fn guess(path: &str) -> Guess {
    let mut parts: Vec<&str> = path.split('/').filter(|part| !part.is_empty()).collect();
    let file = parts.pop().unwrap_or_default();
    let stem = match file.rsplit_once('.') {
        Some((stem, _)) => stem,
        None => file,
    };
    let episode = episode_in_name(file).and_then(|found| Some((found.season?, found.episode)));
    let (mut title, mut year) = title_and_year(stem);
    // Folderele, de la cel mai apropiat: „Breaking Bad/Season 1/S01E04.mkv”.
    for folder in parts.iter().rev() {
        if !title.is_empty() {
            break;
        }
        if is_season_folder(folder) {
            continue;
        }
        (title, year) = title_and_year(folder);
    }
    Guess {
        title,
        year,
        episode,
    }
}

/// Cuvintele până la an, la „S01E04” sau la calitate („1080p”).
fn title_and_year(name: &str) -> (String, Option<u16>) {
    let mut words = Vec::new();
    for word in name.split([' ', '.', '_']) {
        // „[YTS]” e grupul care a făcut release-ul, nu titlul.
        if word.starts_with('[') || word.is_empty() || word == "-" {
            continue;
        }
        words.push(word.trim_matches(['(', ')']));
    }
    let mut title = Vec::new();
    for (at, word) in words.iter().enumerate() {
        let lower = word.to_lowercase();
        // „Blade Runner 2049 2017”: anul e ultimul dintre numerele de an alăturate.
        let next_is_year = words
            .get(at + 1)
            .is_some_and(|next| year_in(next).is_some());
        if let Some(year) = year_in(&lower)
            && !title.is_empty()
            && !next_is_year
        {
            return (title.join(" "), Some(year));
        }
        if is_episode_word(&lower) || AFTER_TITLE.contains(&lower.as_str()) {
            break;
        }
        title.push(*word);
    }
    (title.join(" "), None)
}

fn year_in(word: &str) -> Option<u16> {
    let year: u16 = word.parse().ok()?;
    match word.len() == 4 && (1900..=2099).contains(&year) {
        true => Some(year),
        false => None,
    }
}

/// „s01e04”, „s1e4” sau „1x04”.
fn is_episode_word(word: &str) -> bool {
    episode_in_name(word).is_some_and(|found| found.season.is_some())
}

fn is_season_folder(name: &str) -> bool {
    let lower = name.to_lowercase();
    lower.starts_with("season") || lower.starts_with("sezon") || is_episode_word(&lower)
}
