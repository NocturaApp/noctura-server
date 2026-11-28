//! Testele pentru `media_name.rs`: titlul, anul și episodul din nume de fișiere
//! cum apar de obicei într-o bibliotecă.

use crate::media_name::{Guess, guess};

fn movie(title: &str, year: Option<u16>) -> Guess {
    Guess {
        title: title.to_string(),
        year,
        episode: None,
    }
}

#[test]
fn movies_keep_the_title_and_the_year() {
    assert_eq!(guess("Sintel.2010.1080p.mp4"), movie("Sintel", Some(2010)));
    assert_eq!(
        guess("Filme/Big Buck Bunny (2008).mkv"),
        movie("Big Buck Bunny", Some(2008))
    );
    assert_eq!(
        guess("Blade.Runner.2049.2017.mkv"),
        movie("Blade Runner 2049", Some(2017))
    );
    assert_eq!(
        guess("[YTS] Tears of Steel 720p.mp4"),
        movie("Tears of Steel", None)
    );
}

#[test]
fn episodes_take_the_title_from_the_name_or_the_folder() {
    let found = guess("Breaking.Bad.S01E04.720p.mkv");
    assert_eq!(found.title, "Breaking Bad");
    assert_eq!(found.episode, Some((1, 4)));

    let found = guess("Seriale/The Office (2005)/Season 2/S02E10.mkv");
    assert_eq!(found.title, "The Office");
    assert_eq!(found.year, Some(2005));
    assert_eq!(found.episode, Some((2, 10)));

    let found = guess("Show/show 3x07.mp4");
    assert_eq!(found.title, "show");
    assert_eq!(found.episode, Some((3, 7)));
}
