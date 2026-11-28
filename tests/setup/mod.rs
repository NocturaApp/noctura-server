//! Pregătirea testului HTTP: un folder de date cu o bibliotecă și un cont, serverul
//! pornit pe un port liber și un „motor” fals, care răspunde la `Ask::Open` cu
//! adresa unui server mic ce întoarce antetul `Range` primit.

use std::net::Ipv4Addr;

use axum::Router;
use axum::http::header::{CONTENT_RANGE, RANGE};
use axum::http::{HeaderMap, StatusCode};
use axum::routing::get;
use futures::StreamExt;
use futures::channel::mpsc::UnboundedReceiver;
use noctura_library::{Library, MediaFile, Title};
use noctura_server::{Accounts, Ask, Config, Running, start};
use noctura_torrent::Opened;

pub fn prepare(data: &std::path::Path) -> Config {
    let config = Config {
        port: 0,
        data: data.to_path_buf(),
    };
    let library = Library::open(&config.library()).unwrap();
    let title = Title {
        kind: "movie".into(),
        name: "Sintel".into(),
        poster: String::new(),
        source: "archive-org".into(),
        source_id: "sintel".into(),
    };
    let file = MediaFile {
        infohash: "aa".into(),
        file_index: 0,
        file_name: "sintel.mp4".into(),
        magnet: "https://example.org/sintel.torrent".into(),
        season: None,
        episode: None,
    };
    library.watch(&title, &file).unwrap();
    Accounts::open(&config.accounts())
        .unwrap()
        .add("Ana", "parola-ana")
        .unwrap();
    config
}

/// Serverul are runtime-ul lui, deci pornește (și se oprește) în afara celui al testului.
pub fn start_server(config: Config) -> (Running, UnboundedReceiver<Ask>) {
    start(config).unwrap()
}

/// Pe runtime-ul testului: serverul cu filmul și motorul fals.
pub async fn fake_engine_for(asks: UnboundedReceiver<Ask>) {
    let film = tokio::net::TcpListener::bind((Ipv4Addr::LOCALHOST, 0))
        .await
        .unwrap();
    let url = format!("http://{}/film", film.local_addr().unwrap());
    let echo = Router::new().route("/film", get(echo_range));
    tokio::spawn(async move { axum::serve(film, echo).await.unwrap() });
    tokio::spawn(fake_engine(asks, url));
}

async fn fake_engine(mut asks: UnboundedReceiver<Ask>, url: String) {
    while let Some(ask) = asks.next().await {
        if let Ask::Open { answer, .. } = ask {
            let opened = Opened {
                url: url.clone(),
                info_hash: "aa".into(),
                file_index: 0,
                file_name: "sintel.mp4".into(),
                len: 1000,
                webseed: None,
            };
            let _ = answer.send(Ok(opened));
        }
    }
}

async fn echo_range(
    headers: HeaderMap,
) -> (StatusCode, [(axum::http::HeaderName, String); 1], String) {
    let range = headers.get(RANGE).unwrap().to_str().unwrap().to_string();
    let content_range = (CONTENT_RANGE, "bytes 10-19/1000".to_string());
    (StatusCode::PARTIAL_CONTENT, [content_range], range)
}
