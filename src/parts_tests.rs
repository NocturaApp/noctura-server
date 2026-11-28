//! Părțile din numele titlurilor și bucățile CD1/CD2 din numele fișierelor.

use crate::parts::{part_of, piece_of};

fn part(name: &str) -> Option<(String, u32)> {
    part_of(name)
}

#[test]
fn parts_come_from_the_title() {
    assert_eq!(
        part("Kill Bill: Vol. 2"),
        Some(("Kill Bill".to_string(), 2))
    );
    assert_eq!(part("Dune: Part Two"), Some(("Dune".to_string(), 2)));
    let potter = "Harry Potter and the Deathly Hallows: Part 1";
    let collection = "Harry Potter and the Deathly Hallows".to_string();
    assert_eq!(part(potter), Some((collection, 1)));
    assert_eq!(
        part("Mission: Impossible - Dead Reckoning Part One")
            .unwrap()
            .1,
        1
    );
    assert_eq!(part("Part 2"), None);
    assert_eq!(part("The Departed"), None);
    assert_eq!(part("Toy Story 2"), None);
}

#[test]
fn pieces_come_from_the_file_name() {
    assert_eq!(piece_of("Film (1999) CD1.avi"), Some(1));
    assert_eq!(piece_of("film.cd 2.avi"), Some(2));
    assert_eq!(piece_of("Film-disc-3.mkv"), Some(3));
    assert_eq!(piece_of("Abcd1.mkv"), None);
    assert_eq!(piece_of("Film.mkv"), None);
}
