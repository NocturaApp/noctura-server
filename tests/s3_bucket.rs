//! Un server doar cu S3, fără folder: un editor publică un film din pagina
//! „Adaugă”, iar filmul urcă în bucket (în bucăți) sub numele lui nou, apare în
//! pagină și se poate șterge de acolo, din bucket.

mod addon_setup;
mod s3_fake;

use std::time::Duration;

use addon_setup::fake_cinemeta;
use axum::http::StatusCode;
use axum::http::header::{COOKIE, SET_COOKIE};
use noctura_server::{Accounts, Config, start};
use s3_fake::fake_s3;
use serde_json::{Value, json};

const FILM: &[u8] = b"un film care urca in bucket";
const KEY: &str = "Sintel (2010)/Sintel (2010).mp4";

fn settings(data: &std::path::Path, cinemeta: &str, s3: &str) -> Config {
    let text = format!(
        "[s3]\nendpoint = {s3:?}\nregion = \"auto\"\nbucket = \"filme\"\naccess_key = \"a\"\nsecret_key = \"b\"\n[addon]\nport = 0\ncinemeta = {cinemeta:?}\n"
    );
    std::fs::create_dir_all(data.join("server")).unwrap();
    std::fs::write(data.join("server/noctura-server.toml"), text).unwrap();
    Config {
        port: 0,
        data: data.to_path_buf(),
    }
}

#[test]
fn an_s3_only_server_publishes_into_the_bucket() {
    let data = tempfile::tempdir().unwrap();
    let runtime = tokio::runtime::Runtime::new().unwrap();
    let cinemeta = runtime.block_on(fake_cinemeta());
    let (s3, objects) = runtime.block_on(fake_s3());
    let config = settings(data.path(), &cinemeta, &s3);
    Accounts::open(&config.accounts())
        .unwrap()
        .add("Ana", "parola-ana")
        .unwrap();
    let (running, _asks) = start(config).unwrap();
    let base = format!("http://127.0.0.1:{}", running.port);
    runtime.block_on(async {
        let web = reqwest::Client::new();
        let login = json!({ "name": "Ana", "password": "parola-ana" });
        let answer = web
            .post(format!("{base}/api/login"))
            .json(&login)
            .send()
            .await
            .unwrap();
        let ana = answer.headers()[SET_COOKIE]
            .to_str()
            .unwrap()
            .split(';')
            .next()
            .unwrap()
            .to_string();
        let wanted = json!({ "path": "Sintel.2010.mp4", "size": FILM.len() });
        let started = web
            .post(format!("{base}/api/uploads"))
            .header(COOKIE, &ana)
            .json(&wanted);
        let started: Value = started.send().await.unwrap().json().await.unwrap();
        let id = started["id"].as_str().unwrap();
        let piece = web
            .put(format!("{base}/api/uploads/{id}?offset=0"))
            .header(COOKIE, &ana);
        piece.body(FILM).send().await.unwrap();
        let chosen = json!({ "kind": "movie", "imdb_id": "tt1727587" });
        let publish = web
            .post(format!("{base}/api/uploads/{id}/publish"))
            .header(COOKIE, &ana);
        assert_eq!(
            publish.json(&chosen).send().await.unwrap().status(),
            StatusCode::OK
        );
        assert_eq!(objects.lock().unwrap()[KEY], FILM);

        let file = file_in_shelf(&web, &base, &ana).await;
        let gone = web
            .delete(format!("{base}/api/media/{file}"))
            .header(COOKIE, &ana);
        assert_eq!(gone.send().await.unwrap().status(), StatusCode::NO_CONTENT);
        assert!(objects.lock().unwrap().is_empty());
    });
}

async fn file_in_shelf(web: &reqwest::Client, base: &str, cookie: &str) -> String {
    for _ in 0..50 {
        let shelf = web.get(format!("{base}/api/shelf")).header(COOKIE, cookie);
        let shelf: Value = shelf.send().await.unwrap().json().await.unwrap();
        if let Some(title) = shelf.as_array().unwrap().first() {
            return title["files"][0]["id"].as_str().unwrap().to_string();
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    panic!("filmul din bucket n-a apărut");
}
