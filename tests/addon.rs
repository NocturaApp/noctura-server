//! Add-on-ul Stremio, prin HTTP, ca Stremio: un folder cu un film și un episod,
//! un Cinemeta fals care recunoaște filmul, apoi manifestul, catalogul, pagina
//! serialului, variantele de redare și fișierul cu `Range`, pe portul add-on-ului.
//! Fără cheie, sau cu cheia revocată, nu se vede nimic.

use std::net::Ipv4Addr;
use std::path::Path;
use std::time::Duration;

use axum::Json;
use axum::Router;
use axum::extract::Path as UrlPath;
use axum::http::StatusCode;
use axum::http::header::RANGE;
use axum::routing::get;
use noctura_server::{Accounts, Config, start};
use serde_json::{Value, json};

#[test]
fn stremio_lists_and_plays_the_server_films() {
    let data = tempfile::tempdir().unwrap();
    let runtime = tokio::runtime::Runtime::new().unwrap();
    let cinemeta = runtime.block_on(fake_cinemeta());
    let config = prepare(data.path(), &cinemeta);
    let token = add_account(&config);
    let (running, _asks) = start(config.clone()).unwrap();
    let base = format!("http://127.0.0.1:{}/addon", running.addon_port.unwrap());
    runtime.block_on(async {
        use_like_stremio(&base, &token).await;
        let lan = format!("http://127.0.0.1:{}/api/films", running.addon_port.unwrap());
        let other = reqwest::get(lan).await.unwrap();
        assert_eq!(
            other.status(),
            StatusCode::NOT_FOUND,
            "pe portul add-on-ului e doar add-on-ul"
        );
        let accounts = Accounts::open(&config.accounts()).unwrap();
        accounts.revoke_addon_token(1).unwrap();
        let revoked = reqwest::get(format!("{base}/{token}/manifest.json"))
            .await
            .unwrap();
        assert_eq!(revoked.status(), StatusCode::UNAUTHORIZED);
    });
}

async fn use_like_stremio(base: &str, token: &str) {
    let wrong = reqwest::get(format!("{base}/nu-e-cheia/manifest.json"))
        .await
        .unwrap();
    assert_eq!(wrong.status(), StatusCode::UNAUTHORIZED);
    let manifest = json_of(&format!("{base}/{token}/manifest.json")).await;
    assert_eq!(manifest["id"], "app.noctura.server");

    let movies =
        wait_for_poster(&format!("{base}/{token}/catalog/movie/noctura-movies.json")).await;
    assert_eq!(movies["metas"][0]["name"], "Sintel");
    let series = json_of(&format!(
        "{base}/{token}/catalog/series/noctura-series.json"
    ))
    .await;
    let show = series["metas"][0]["id"].as_str().unwrap().to_string();
    assert_eq!(show, "noctura:series-show");
    let meta = json_of(&format!("{base}/{token}/meta/series/{show}.json")).await;
    assert_eq!(meta["meta"]["videos"][0]["id"], format!("{show}:1:2"));

    let movie = json_of(&format!("{base}/{token}/stream/movie/tt1727587.json")).await;
    assert_eq!(movie["streams"].as_array().unwrap().len(), 1);
    let episode = json_of(&format!("{base}/{token}/stream/series/{show}:1:2.json")).await;
    let url = episode["streams"][0]["url"].as_str().unwrap();
    assert!(url.starts_with(base));
    let part = reqwest::Client::new().get(url).header(RANGE, "bytes=2-5");
    let part = part.send().await.unwrap();
    assert_eq!(part.status(), StatusCode::PARTIAL_CONTENT);
    assert_eq!(part.text().await.unwrap(), "isod");

    let proxied = reqwest::Client::new()
        .get(format!("{base}/{token}/stream/movie/tt1727587.json"))
        .header("x-forwarded-proto", "https");
    let proxied: Value = proxied.send().await.unwrap().json().await.unwrap();
    let url = proxied["streams"][0]["url"].as_str().unwrap();
    assert!(
        url.starts_with("https://"),
        "în spatele proxy-ului adresa e HTTPS: {url}"
    );
}

/// Catalogul apare întâi cu numele din fișiere; posterul vine după Cinemeta.
async fn wait_for_poster(url: &str) -> Value {
    for _ in 0..50 {
        let movies = json_of(url).await;
        if movies["metas"][0]["id"] == "tt1727587" {
            return movies;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    panic!("filmul n-a primit id-ul IMDb");
}

async fn json_of(url: &str) -> Value {
    let answer = reqwest::get(url).await.unwrap();
    assert_eq!(answer.status(), StatusCode::OK, "{url}");
    answer.json().await.unwrap()
}

fn prepare(data: &Path, cinemeta: &str) -> Config {
    let films = data.join("films");
    std::fs::create_dir_all(films.join("Show")).unwrap();
    std::fs::write(films.join("Sintel.2010.1080p.mp4"), "un film").unwrap();
    std::fs::write(films.join("Show/Show.S01E02.mkv"), "episodul doi").unwrap();
    let settings = format!(
        "folder = {:?}\n[addon]\nport = 0\ncinemeta = {cinemeta:?}\n",
        films.display().to_string()
    );
    std::fs::create_dir_all(data.join("server")).unwrap();
    std::fs::write(data.join("server/noctura-server.toml"), settings).unwrap();
    Config {
        port: 0,
        data: data.to_path_buf(),
    }
}

fn add_account(config: &Config) -> String {
    let accounts = Accounts::open(&config.accounts()).unwrap();
    let ana = accounts.add("Ana", "parola-ana").unwrap();
    accounts.new_addon_token(ana.id).unwrap()
}

/// Cinemeta știe doar de „Sintel”; serialul rămâne cu id-ul `noctura:`.
async fn fake_cinemeta() -> String {
    let listener = tokio::net::TcpListener::bind((Ipv4Addr::LOCALHOST, 0))
        .await
        .unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let app = Router::new().route("/catalog/{kind}/top/{search}", get(search));
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    url
}

async fn search(UrlPath((kind, _search)): UrlPath<(String, String)>) -> Json<Value> {
    let sintel = json!({"id": "tt1727587", "name": "Sintel", "releaseInfo": "2010",
        "poster": "https://example.org/sintel.jpg"});
    match kind.as_str() {
        "movie" => Json(json!({ "metas": [sintel] })),
        _ => Json(json!({ "metas": [] })),
    }
}
