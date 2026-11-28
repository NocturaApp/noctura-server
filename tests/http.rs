//! Serverul de acasă, prin HTTP, ca un browser: fără login nu se vede nimic, cu
//! parola greșită nu intri, iar după login lista, filmul cu `Range` și poziția
//! salvată merg. Cheia pentru VLC deschide doar filmul.

mod setup;

use axum::http::StatusCode;
use axum::http::header::{COOKIE, RANGE, SET_COOKIE};
use serde_json::{Value, json};

#[test]
fn a_browser_logs_in_lists_and_streams() {
    let data = tempfile::tempdir().unwrap();
    let (running, asks) = setup::start_server(setup::prepare(data.path()));
    let base = format!("http://127.0.0.1:{}", running.port);
    let runtime = tokio::runtime::Runtime::new().unwrap();
    runtime.block_on(async move {
        setup::fake_engine_for(asks).await;
        browse(&base).await;
    });
}

async fn browse(base: &str) {
    let web = reqwest::Client::new();

    let films = web.get(format!("{base}/api/films")).send().await.unwrap();
    assert_eq!(films.status(), StatusCode::UNAUTHORIZED);
    let wrong = login(&web, base, "alta-parola").await;
    assert_eq!(wrong.status(), StatusCode::UNAUTHORIZED);
    let right = login(&web, base, "parola-ana").await;
    let set = right.headers()[SET_COOKIE].to_str().unwrap().to_string();
    assert!(set.contains("HttpOnly"));
    let cookie = set.split(';').next().unwrap().to_string();

    let list: Value = get(&web, &format!("{base}/api/films"), &cookie)
        .await
        .json()
        .await
        .unwrap();
    assert_eq!(list["user"], "Ana");
    assert_eq!(list["films"][0]["name"], "Sintel");

    let film = web
        .get(format!("{base}/stream/aa/0"))
        .header(COOKIE, &cookie);
    let film = film.header(RANGE, "bytes=10-19").send().await.unwrap();
    assert_eq!(film.status(), StatusCode::PARTIAL_CONTENT);
    assert_eq!(film.text().await.unwrap(), "bytes=10-19");
    let unknown = get(&web, &format!("{base}/stream/zz/0"), &cookie).await;
    assert_eq!(unknown.status(), StatusCode::NOT_FOUND);

    let position = json!({"hash": "aa", "index": 0, "position": 30.0, "duration": 600.0});
    let saved = web
        .post(format!("{base}/api/progress"))
        .header(COOKIE, &cookie);
    let saved = saved.json(&position).send().await.unwrap();
    assert_eq!(saved.status(), StatusCode::NO_CONTENT);
    let list: Value = get(&web, &format!("{base}/api/films"), &cookie)
        .await
        .json()
        .await
        .unwrap();
    assert_eq!(list["films"][0]["files"][0]["position"], 30.0);

    play_key_opens_only_films(&web, base, &cookie).await;
}

async fn play_key_opens_only_films(web: &reqwest::Client, base: &str, cookie: &str) {
    let key = web
        .post(format!("{base}/api/play-key"))
        .header(COOKIE, cookie);
    let key = key.send().await.unwrap().text().await.unwrap();
    let film = web
        .get(format!("{base}/stream/aa/0?t={key}"))
        .header(RANGE, "bytes=0-");
    assert_eq!(
        film.send().await.unwrap().status(),
        StatusCode::PARTIAL_CONTENT
    );
    let films = web
        .get(format!("{base}/api/films?t={key}"))
        .send()
        .await
        .unwrap();
    assert_eq!(films.status(), StatusCode::UNAUTHORIZED);
}

async fn login(web: &reqwest::Client, base: &str, password: &str) -> reqwest::Response {
    let body = json!({"name": "ana", "password": password});
    web.post(format!("{base}/api/login"))
        .json(&body)
        .send()
        .await
        .unwrap()
}

async fn get(web: &reqwest::Client, url: &str, cookie: &str) -> reqwest::Response {
    web.get(url).header(COOKIE, cookie).send().await.unwrap()
}
