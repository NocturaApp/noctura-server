//! Oamenii fără cont: un administrator face o invitație cu rolul ales, iar cine
//! o primește își face singur contul (o singură dată). Un editor dă unui invitat
//! un link spre un film, care merge fără cont până e retras.

mod addon_setup;

use std::time::Duration;

use addon_setup::{add_account, fake_cinemeta, prepare};
use axum::http::StatusCode;
use axum::http::header::{COOKIE, RANGE, SET_COOKIE};
use noctura_server::start;
use serde_json::{Value, json};

fn cookie_in(answer: &reqwest::Response) -> String {
    let set = answer.headers()[SET_COOKIE].to_str().unwrap();
    set.split(';').next().unwrap().to_string()
}

async fn login(web: &reqwest::Client, base: &str, name: &str, password: &str) -> String {
    let body = json!({ "name": name, "password": password });
    let answer = web
        .post(format!("{base}/api/login"))
        .json(&body)
        .send()
        .await
        .unwrap();
    cookie_in(&answer)
}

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
fn invites_make_accounts_and_shares_play_without_one() {
    let data = tempfile::tempdir().unwrap();
    let runtime = tokio::runtime::Runtime::new().unwrap();
    let cinemeta = runtime.block_on(fake_cinemeta());
    let config = prepare(data.path(), &cinemeta, "");
    add_account(&config);
    let (running, _asks) = start(config).unwrap();
    let base = format!("http://127.0.0.1:{}", running.port);
    runtime.block_on(async {
        let web = reqwest::Client::new();
        let ana = login(&web, &base, "Ana", "parola-ana").await;
        let invite = web.post(format!("{base}/api/invites")).header(COOKIE, &ana);
        let invite = invite
            .json(&json!({ "role": "editor" }))
            .send()
            .await
            .unwrap();
        assert_eq!(invite.status(), StatusCode::CREATED);
        let code: Value = invite.json().await.unwrap();
        let join_url = format!("{base}/api/join/{}", code["code"].as_str().unwrap());
        let role: Value = web
            .get(&join_url)
            .send()
            .await
            .unwrap()
            .json()
            .await
            .unwrap();
        assert_eq!(role["role"], "editor");
        let eva = json!({ "name": "Eva", "password": "parola-eva" });
        let joined = web.post(&join_url).json(&eva).send().await.unwrap();
        assert_eq!(joined.status(), StatusCode::CREATED);
        let eva_cookie = cookie_in(&joined);
        let again = web
            .post(&join_url)
            .json(&json!({ "name": "Ion", "password": "parola-ion" }));
        assert_eq!(again.send().await.unwrap().status(), StatusCode::NOT_FOUND);
        // Eva e editor, nu administrator: nu face invitații.
        let hers = web
            .post(format!("{base}/api/invites"))
            .header(COOKIE, &eva_cookie);
        let hers = hers
            .json(&json!({ "role": "administrator" }))
            .send()
            .await
            .unwrap();
        assert_eq!(hers.status(), StatusCode::FORBIDDEN);

        let sintel = sintel_id(&web, &base, &eva_cookie).await;
        let share = web
            .post(format!("{base}/api/shares"))
            .header(COOKIE, &eva_cookie);
        let share = share
            .json(&json!({ "id": sintel, "days": 2 }))
            .send()
            .await
            .unwrap();
        assert_eq!(share.status(), StatusCode::CREATED);
        let share: Value = share.json().await.unwrap();
        let watch = format!("{base}/api/watch/{}", share["code"].as_str().unwrap());
        let info: Value = web.get(&watch).send().await.unwrap().json().await.unwrap();
        assert_eq!(info["name"], "Sintel");
        let video = || {
            web.get(format!("{watch}/video"))
                .header(RANGE, "bytes=0-1")
                .send()
        };
        let part = video().await.unwrap();
        assert_eq!(part.status(), StatusCode::PARTIAL_CONTENT);
        assert_eq!(part.text().await.unwrap(), "un");

        let list = web.get(format!("{base}/api/shares")).header(COOKIE, &ana);
        let list: Value = list.send().await.unwrap().json().await.unwrap();
        assert_eq!(list[0]["made_by"], "Eva");
        let id = list[0]["id"].as_i64().unwrap();
        let gone = web
            .delete(format!("{base}/api/shares/{id}"))
            .header(COOKIE, &ana);
        assert_eq!(gone.send().await.unwrap().status(), StatusCode::NO_CONTENT);
        assert_eq!(video().await.unwrap().status(), StatusCode::NOT_FOUND);
    });
}
