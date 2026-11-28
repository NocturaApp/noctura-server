//! Numele filmelor încărcate. Calea din browser se curăță (fără „..” și fără
//! nume ascunse), iar la „Publică” filmul primește un nume pe care `media_name.rs`
//! îl citește înapoi la fel: „Sintel (2010)/Sintel (2010).mkv” sau
//! „Show/Season 01/Show S01E04.mkv”.

use crate::media_scan::is_video;

/// Calea cu `/`, doar din bucăți obișnuite; `None` dacă nu e un film.
pub fn clean_path(path: &str) -> Option<String> {
    let mut parts = Vec::new();
    for part in path.split(['/', '\\']) {
        let part = part.trim();
        if part.is_empty() || part.starts_with('.') {
            continue;
        }
        parts.push(safe(part));
    }
    let path = parts.join("/");
    match is_video(&path) {
        true => Some(path),
        false => None,
    }
}

/// `episode` e sezonul și episodul, la seriale. Anul nu intră în numele
/// serialelor: catalogul le grupează după nume.
pub fn destination(
    title: &str,
    year: Option<u16>,
    episode: Option<(u32, u32)>,
    ext: &str,
) -> String {
    let title = safe(title);
    match (episode, year) {
        (Some((season, number)), _) => {
            format!("{title}/Season {season:02}/{title} S{season:02}E{number:02}.{ext}")
        }
        (None, Some(year)) => format!("{title} ({year})/{title} ({year}).{ext}"),
        (None, None) => format!("{title}/{title}.{ext}"),
    }
}

/// Extensia fișierului încărcat, cu litere mici („mkv”).
pub fn extension(path: &str) -> String {
    match path.rsplit_once('.') {
        Some((_, ext)) => ext.to_lowercase(),
        None => String::new(),
    }
}

/// Fără semnele pe care nu le primesc Windows sau macOS în nume („Mission:
/// Impossible” devine „Mission - Impossible”).
fn safe(name: &str) -> String {
    let mut clean = String::new();
    for letter in name.chars() {
        match letter {
            ':' => clean.push_str(" -"),
            '/' | '\\' | '*' | '?' | '"' | '<' | '>' | '|' => clean.push(' '),
            letter if letter.is_control() => {}
            letter => clean.push(letter),
        }
    }
    clean.trim().trim_start_matches('.').to_string()
}
