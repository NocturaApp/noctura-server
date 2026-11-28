//! Care rezultat Cinemeta e filmul nostru. Căutarea Cinemeta e aproximativă: dă
//! și filme care doar seamănă („Sintel” aduce „SinÉl” și „Single Street”). Deci
//! numele trebuie să semene (cel puțin jumătate din cuvinte), iar anul să fie
//! același sau cu unul alături; câștigă întâi numele la fel, apoi anul la fel.
//! Mai bine niciun poster decât posterul altui film.

use crate::cinemeta::Meta;

pub fn pick(metas: &[Meta], title: &str, year: Option<u16>) -> Option<Meta> {
    let mut best: Option<(u16, &Meta)> = None;
    for meta in metas {
        let Some(score) = score(meta, title, year) else {
            continue;
        };
        // La egalitate rămâne primul, în ordinea lui Cinemeta.
        if best.is_none_or(|(old, _)| score < old) {
            best = Some((score, meta));
        }
    }
    best.map(|(_, meta)| meta.clone())
}

/// Mai mic e mai bine; `None` dacă nu e filmul nostru. Anul poate fi cu unul
/// alături (un film ieșit în decembrie).
fn score(meta: &Meta, title: &str, year: Option<u16>) -> Option<u16> {
    let distance = match (year, meta.year()) {
        (None, _) => 0,
        (Some(year), Some(found)) if found.abs_diff(year) <= 1 => found.abs_diff(year),
        _ => return None,
    };
    let ours = words(title);
    let theirs = words(&meta.name);
    if ours == theirs {
        return Some(distance);
    }
    let mut shared = 0;
    for word in &ours {
        if theirs.contains(word) {
            shared += 1;
        }
    }
    match !ours.is_empty() && 2 * shared >= ours.len() {
        true => Some(2 + distance),
        false => None,
    }
}

/// Cuvintele, mici și fără semne: „Mission: Impossible” e „mission impossible”.
fn words(text: &str) -> Vec<String> {
    let mut words = Vec::new();
    for word in text.split(|letter: char| !letter.is_alphanumeric()) {
        if !word.is_empty() {
            words.push(word.to_lowercase());
        }
    }
    words
}

#[cfg(test)]
mod tests {
    use super::pick;
    use crate::cinemeta::Meta;

    fn meta(name: &str, year: &str) -> Meta {
        Meta {
            id: format!("tt{}", name.len()),
            name: name.to_string(),
            poster: String::new(),
            release_info: year.to_string(),
        }
    }

    fn name(found: Option<Meta>) -> Option<String> {
        found.map(|meta| meta.name)
    }

    #[test]
    fn the_same_name_and_a_near_year_win() {
        let found = [meta("Felix Krull", "2010"), meta("Sintel", "2010")];
        assert_eq!(name(pick(&found, "sintel", Some(2010))).unwrap(), "Sintel");
        assert_eq!(name(pick(&found, "Sintel", None)).unwrap(), "Sintel");
        assert_eq!(name(pick(&found[..1], "Sintel", Some(2010))), None);
        let far = [meta("Big Buck Massacre", "2026")];
        assert_eq!(name(pick(&far, "Big Buck Bunny", Some(2008))), None);
        let potter = [meta("Harry Potter and the Sorcerer's Stone", "2001")];
        let british = "Harry Potter and the Philosopher's Stone";
        assert!(pick(&potter, british, Some(2001)).is_some());
        let series = [
            meta("Mission: Impossible", "1996"),
            meta("The Office", "2005-2013"),
        ];
        let office = pick(&series, "The Office", Some(2005));
        assert_eq!(name(office).unwrap(), "The Office");
        let mission = pick(&series, "Mission Impossible", Some(1997));
        assert_eq!(name(mission).unwrap(), "Mission: Impossible");
    }
}
