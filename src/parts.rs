//! Filmele în mai multe părți (PLAN.md, secțiunea 9b), după nume, fără TMDB:
//! - „Kill Bill: Vol. 2”, „Dune: Part Two” sunt părți dintr-o colecție, cu
//!   numele colecției înainte de cuvântul „Part”/„Vol.”;
//! - „Film CD1.avi”, „Film CD2.avi” sunt bucăți din același film, redate una
//!   după alta.

const PART_WORDS: [&str; 7] = [
    "part",
    "partea",
    "vol",
    "volume",
    "volumul",
    "chapter",
    "capitolul",
];
const NUMBER_WORDS: [&str; 6] = ["one", "two", "three", "four", "five", "six"];
const ROMAN: [&str; 6] = ["i", "ii", "iii", "iv", "v", "vi"];

/// Colecția și numărul părții, din numele titlului.
pub fn part_of(name: &str) -> Option<(String, u32)> {
    let words: Vec<&str> = name.split_whitespace().collect();
    for index in 1..words.len().saturating_sub(1) {
        let word = clean(words[index]);
        if !PART_WORDS.contains(&word.as_str()) {
            continue;
        }
        let Some(number) = number(&clean(words[index + 1])) else {
            continue;
        };
        let before = words[..index].join(" ");
        let collection = before.trim_end_matches([':', '-', '–', ',', ' ']);
        if !collection.is_empty() {
            return Some((collection.to_string(), number));
        }
    }
    None
}

/// Numărul bucății din numele fișierului: „cd1”, „CD 2”, „disc-2”, „disk.3”.
pub fn piece_of(file_name: &str) -> Option<u32> {
    let lower = file_name.to_lowercase();
    for word in ["cd", "disc", "disk"] {
        for (start, _) in lower.match_indices(word) {
            // Doar la început de cuvânt: „abcd1” nu e un CD.
            let before = lower[..start].chars().next_back();
            if before.is_some_and(|letter| letter.is_alphanumeric()) {
                continue;
            }
            let rest = lower[start + word.len()..].trim_start_matches([' ', '.', '-', '_']);
            let digits: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
            if let Ok(number) = digits.parse() {
                return Some(number);
            }
        }
    }
    None
}

fn clean(word: &str) -> String {
    word.trim_matches(|c: char| !c.is_alphanumeric())
        .to_lowercase()
}

fn number(word: &str) -> Option<u32> {
    if let Ok(number) = word.parse() {
        return Some(number);
    }
    for (index, name) in NUMBER_WORDS.iter().enumerate() {
        if word == *name || word == ROMAN[index] {
            return Some(index as u32 + 1);
        }
    }
    None
}
