//! Testele numelor: o cale din browser nu iese din folder, iar numele dat la
//! „Publică” e citit înapoi cu același titlu, an și episod.

use crate::media_name::guess;
use crate::upload_names::{clean_path, destination};

#[test]
fn browser_paths_stay_inside_the_folder() {
    let clean = clean_path("../../etc/.ssh/Show/Season 1/Show.S01E02.mkv");
    assert_eq!(clean.as_deref(), Some("etc/Show/Season 1/Show.S01E02.mkv"));
    let windows = clean_path("Filme\\Mission: Impossible.mkv");
    assert_eq!(windows.as_deref(), Some("Filme/Mission - Impossible.mkv"));
    assert_eq!(clean_path("poza.jpg"), None);
    assert_eq!(clean_path("Sintel-sample.mkv"), None);
}

#[test]
fn published_names_read_back_the_same() {
    let movie = destination("Mission: Impossible", Some(1996), None, "mkv");
    assert_eq!(
        movie,
        "Mission - Impossible (1996)/Mission - Impossible (1996).mkv"
    );
    let read = guess(&movie);
    // „-” nu intră în titlul citit; potrivirea se ține minte tot după el.
    assert_eq!(
        (read.title.as_str(), read.year),
        ("Mission Impossible", Some(1996))
    );

    let space = guess(&destination(
        "2001: A Space Odyssey",
        Some(1968),
        None,
        "mp4",
    ));
    assert_eq!(
        (space.title.as_str(), space.year),
        ("2001 A Space Odyssey", Some(1968))
    );

    let episode = destination("The Office", Some(2005), Some((2, 10)), "mkv");
    assert_eq!(episode, "The Office/Season 02/The Office S02E10.mkv");
    let read = guess(&episode);
    assert_eq!(
        (read.title.as_str(), read.episode),
        ("The Office", Some((2, 10)))
    );
}
