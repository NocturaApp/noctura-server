//! Ce împart testele add-on-ului: un folder cu un film și un episod, setările
//! serverului, contul „Ana” (primul, deci administrator) și un Cinemeta fals
//! care știe doar de „Sintel”: la căutare și după id (plus un serial, doar după id).
//! Nu fiecare test le folosește pe toate.
#![allow(dead_code)]

use std::net::Ipv4Addr;
use std::path::Path;

use axum::Json;
use axum::Router;
use axum::extract::Path as UrlPath;
use axum::http::StatusCode;
use axum::routing::get;
use noctura_server::{Accounts, Config};
use serde_json::{Value, json};

pub async fn json_of(url: &str) -> Value {
    let answer = reqwest::get(url).await.unwrap();
    assert_eq!(answer.status(), StatusCode::OK, "{url}");
    answer.json().await.unwrap()
}

/// `addon` sunt rânduri în plus pentru `[addon]`, de pildă `mode = "public"`.
pub fn prepare(data: &Path, cinemeta: &str, addon: &str) -> Config {
    let films = data.join("films");
    std::fs::create_dir_all(films.join("Show")).unwrap();
    std::fs::write(films.join("Sintel.2010.1080p.mp4"), "un film").unwrap();
    std::fs::write(films.join("Show/Show.S01E02.mkv"), "episodul doi").unwrap();
    let settings = format!(
        "folder = {:?}\n[addon]\nport = 0\ncinemeta = {cinemeta:?}\n{addon}\n",
        films.display().to_string()
    );
    std::fs::create_dir_all(data.join("server")).unwrap();
    std::fs::write(data.join("server/noctura-server.toml"), settings).unwrap();
    Config {
        port: 0,
        data: data.to_path_buf(),
    }
}

pub fn add_account(config: &Config) -> String {
    let accounts = Accounts::open(&config.accounts()).unwrap();
    let ana = accounts.add("Ana", "parola-ana").unwrap();
    accounts.new_addon_token(ana.id).unwrap()
}

/// Cinemeta știe doar de „Sintel”; serialul rămâne cu id-ul `noctura:`.
pub async fn fake_cinemeta() -> String {
    let listener = tokio::net::TcpListener::bind((Ipv4Addr::LOCALHOST, 0))
        .await
        .unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let app = Router::new()
        .route("/catalog/{kind}/top/{search}", get(search))
        .route("/meta/{kind}/{file}", get(meta));
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    url
}

fn sintel() -> Value {
    json!({"id": "tt1727587", "name": "Sintel", "releaseInfo": "2010",
        "poster": "https://example.org/sintel.jpg"})
}

async fn search(UrlPath((kind, _search)): UrlPath<(String, String)>) -> Json<Value> {
    match kind.as_str() {
        "movie" => Json(json!({ "metas": [sintel()] })),
        _ => Json(json!({ "metas": [] })),
    }
}

async fn meta(UrlPath((kind, file)): UrlPath<(String, String)>) -> Result<Json<Value>, StatusCode> {
    match (kind.as_str(), file.as_str()) {
        ("movie", "tt1727587.json") => Ok(Json(json!({ "meta": sintel() }))),
        // Doar după id: un editor îl alege pentru „Show” (`tests/own_media.rs`).
        ("series", "tt0903747.json") => Ok(Json(json!({ "meta": {"id": "tt0903747",
            "name": "Breaking Bad", "releaseInfo": "2008-2013", "poster": ""} }))),
        _ => Err(StatusCode::NOT_FOUND),
    }
}
