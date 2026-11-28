//! Testele catalogului: filmele și episoadele se grupează pe titluri, iar după
//! potrivirea Cinemeta se găsesc după id-ul IMDb, cu episodul în id la seriale.

use std::path::PathBuf;

use crate::catalog::Catalog;
use crate::cinemeta::Match;
use crate::media_scan::{Found, Place};

fn file(path: &str) -> Found {
    Found::new(path.to_string(), 100, Place::Disk(PathBuf::from(path)))
}

fn catalog() -> Catalog {
    Catalog::group(vec![
        file("Sintel.2010.1080p.mp4"),
        file("Sintel (2010) 4K.mkv"),
        file("Show/Show.S01E01.mkv"),
        file("Show (2019)/Season 1/S01E02.mkv"),
        file("readme-without-title/1080p.mkv"),
    ])
}

#[test]
fn files_group_into_titles() {
    let catalog = catalog();
    let movies = catalog.of_kind("movie");
    assert_eq!(movies.len(), 2, "Sintel și folderul „readme-without-title”");
    let sintel = catalog.title("movie", "noctura:movie-sintel-2010").unwrap();
    assert_eq!(sintel.entries.len(), 2);
    let show = &catalog.of_kind("series")[0];
    assert_eq!(show.entries.len(), 2);
}

#[test]
fn matched_titles_are_found_by_imdb_id() {
    let mut catalog = catalog();
    for shown in &mut catalog.titles {
        if shown.kind == "series" {
            shown.matched(Match {
                imdb_id: "tt0000002".into(),
                name: "The Show".into(),
                poster: "https://example.org/show.jpg".into(),
                year: None,
            });
        }
    }
    let second = catalog.files_for("series", "tt0000002:1:2");
    assert_eq!(second.len(), 1);
    assert_eq!(second[0].path, "Show (2019)/Season 1/S01E02.mkv");
    assert!(catalog.files_for("series", "tt0000002:1:3").is_empty());
    assert!(catalog.files_for("series", "tt0000002").is_empty());
    let file = catalog.file(&second[0].id).unwrap();
    assert_eq!(file.path, second[0].path);
}
