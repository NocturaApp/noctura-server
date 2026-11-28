//! Subtitrările de lângă filme: pagina web le listează și le dă ca WebVTT, un
//! editor pune una nouă (un membru nu poate), iar Stremio le primește în varianta
//! de redare, cu o adresă care cere aceeași cheie ca filmul.

mod addon_setup;

use std::time::Duration;

use addon_setup::{add_account, fake_cinemeta, json_of, prepare};
use axum::http::StatusCode;
use axum::http::header::{COOKIE, SET_COOKIE};
use noctura_server::{Accounts, Role, start};
use serde_json::{Value, json};

const SRT: &str = "1\r\n00:00:01,000 --> 00:00:02,000\r\nSalut\r\n";

async fn cookie_of(web: &reqwest::Client, base: &str, name: &str) -> String {
    let password = format!("parola-{name}");
    let login = json!({ "name": name, "password": password });
    let answer = web.post(format!("{base}/api/login")).json(&login);
    let answer = answer.send().await.unwrap();
    let set = answer.headers()[SET_COOKIE].to_str().unwrap();
    set.split(';').next().unwrap().to_string()
}

/// Id-ul fișierului lui „Sintel”, de îndată ce catalogul l-a citit.
async fn sintel_id(web: &reqwest::Client, base: &str, cookie: &str) -> String {
    for _ in 0..50 {
        let answer = web.get(format!("{base}/api/shelf")).header(COOKIE, cookie);
        let shelf: Value = answer.send().await.unwrap().json().await.unwrap();
        for title in shelf.as_array().unwrap() {
            if title["id"] == "tt1727587" {
                return title["files"][0]["id"].as_str().unwrap().to_string();
            }
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    panic!("„Sintel” n-a apărut");
}

#[test]
fn subtitles_reach_the_page_and_stremio() {
    let data = tempfile::tempdir().unwrap();
    let films = data.path().join("films");
    let runtime = tokio::runtime::Runtime::new().unwrap();
    let cinemeta = runtime.block_on(fake_cinemeta());
    let config = prepare(data.path(), &cinemeta, "");
    std::fs::write(films.join("Sintel.2010.1080p.en.srt"), SRT).unwrap();
    let token = add_account(&config);
    let accounts = Accounts::open(&config.accounts()).unwrap();
    let member = Role::Member;
    accounts.add_with_role("ion", "parola-ion", member).unwrap();
    let (running, _asks) = start(config).unwrap();
    let base = format!("http://127.0.0.1:{}", running.port);
    let addon = format!(
        "http://127.0.0.1:{}/addon/{token}",
        running.addon_port.unwrap()
    );
    runtime.block_on(async {
        let web = reqwest::Client::new();
        let ana = cookie_of(&web, &base, "ana").await;
        let ion = cookie_of(&web, &base, "ion").await;
        let id = sintel_id(&web, &base, &ion).await;
        let list_url = format!("{base}/api/media/{id}/subtitles");
        let add = |cookie: &str| {
            let url = format!("{list_url}?lang=ro");
            web.post(url).header(COOKIE, cookie).body(SRT).send()
        };
        assert_eq!(add(&ion).await.unwrap().status(), StatusCode::FORBIDDEN);
        assert_eq!(add(&ana).await.unwrap().status(), StatusCode::NO_CONTENT);
        assert!(films.join("Sintel.2010.1080p.ro.vtt").is_file());

        let listed = web
            .get(&list_url)
            .header(COOKIE, &ion)
            .send()
            .await
            .unwrap();
        let listed: Value = listed.json().await.unwrap();
        let langs: Vec<&str> = listed
            .as_array()
            .unwrap()
            .iter()
            .map(|s| s["lang"].as_str().unwrap())
            .collect();
        assert_eq!(langs, ["en", "ro"]);
        let first = format!("{base}{}", listed[0]["url"].as_str().unwrap());
        let vtt = web.get(first).header(COOKIE, &ion).send().await.unwrap();
        assert_eq!(vtt.headers()["content-type"], "text/vtt; charset=utf-8");
        let vtt = vtt.text().await.unwrap();
        assert!(vtt.starts_with("WEBVTT\n\n") && vtt.contains("00:00:01.000 --> "));

        let movie = json_of(&format!("{addon}/stream/movie/tt1727587.json")).await;
        let subtitles = &movie["streams"][0]["subtitles"];
        assert_eq!(subtitles[1]["lang"], "ro");
        let url = subtitles[1]["url"].as_str().unwrap();
        assert!(url.starts_with(&addon), "{url}");
        let vtt = reqwest::get(url).await.unwrap().text().await.unwrap();
        assert!(vtt.contains("Salut"));
        let stranger = url.replace(&token, "nu-e-cheia");
        let refused = reqwest::get(stranger).await.unwrap();
        assert_eq!(refused.status(), StatusCode::UNAUTHORIZED);
    });
}
