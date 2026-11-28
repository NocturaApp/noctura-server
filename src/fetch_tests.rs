//! Testele aducerii: adresele din casă sunt oprite, iar descărcarea scrie tot
//! filmul în folderul încărcării, de la un server HTTP mic pornit în test.

use axum::Router;
use axum::routing::get;
use futures::channel::mpsc;

use crate::fetch_copy::copy;
use crate::fetch_link::is_home;
use crate::fetch_source::Fetched;

#[test]
fn home_addresses_are_refused() {
    for home in [
        "127.0.0.1",
        "192.168.1.20",
        "10.0.0.5",
        "::1",
        "::ffff:127.0.0.1",
    ] {
        assert!(is_home(home.parse().unwrap()), "{home}");
    }
    assert!(!is_home("93.184.215.14".parse().unwrap()));
}

#[tokio::test]
async fn the_whole_movie_lands_in_the_upload() {
    let movie = vec![7u8; 300_000];
    let served = movie.clone();
    let app = Router::new().route("/Film.mp4", get(move || async move { served }));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, app).await });
    let url = format!("http://{address}/Film.mp4");
    let response = reqwest::get(url).await.unwrap();
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("file"), b"").unwrap();
    let fetched = Fetched {
        name: "Film.mp4".to_string(),
        size: movie.len() as u64,
        response,
        torrent: None,
    };
    let (asks, _answers) = mpsc::unbounded();
    copy(fetched, dir.path().to_path_buf(), asks).await;
    assert_eq!(std::fs::read(dir.path().join("file")).unwrap(), movie);
    assert!(!dir.path().join("failed").exists());
}
