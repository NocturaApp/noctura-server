//! Filmele serverului în pagina web, prin HTTP, ca browserul: orice cont logat le
//! vede și le pornește (cu `Range`); doar editorul schimbă titlul ales și șterge
//! fișiere, iar jurnalul ține minte cine a făcut asta.

mod addon_setup;

use std::time::Duration;

use addon_setup::{add_account, fake_cinemeta, prepare};
use axum::http::StatusCode;
use axum::http::header::{COOKIE, RANGE, SET_COOKIE};
use noctura_server::{Accounts, Role, start};
use serde_json::{Value, json};

async fn cookie_of(web: &reqwest::Client, base: &str, name: &str) -> String {
    let login = json!({ "name": name, "password": format!("parola-{name}") });
    let answer = web.post(format!("{base}/api/login")).json(&login);
    let answer = answer.send().await.unwrap();
    let set = answer.headers()[SET_COOKIE].to_str().unwrap();
    set.split(';').next().unwrap().to_string()
}

/// Lista, de îndată ce titlul `name` are id-ul `id` (catalogul se citește în fundal).
async fn shelf_with(
    web: &reqwest::Client,
    base: &str,
    cookie: &str,
    name: &str,
    id: &str,
) -> Value {
    for _ in 0..50 {
        let answer = web.get(format!("{base}/api/shelf")).header(COOKIE, cookie);
        let shelf: Value = answer.send().await.unwrap().json().await.unwrap();
        let titles = shelf.as_array().unwrap();
        if titles
            .iter()
            .any(|title| title["name"] == name && title["id"] == id)
        {
            return shelf;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    panic!("„{name}” n-a apărut cu id-ul {id}");
}

fn file_id(shelf: &Value, name: &str) -> String {
    let title = shelf.as_array().unwrap().iter().find(|t| t["name"] == name);
    title.unwrap()["files"][0]["id"]
        .as_str()
        .unwrap()
        .to_string()
}

#[test]
fn everyone_plays_and_only_editors_change_or_delete() {
    let data = tempfile::tempdir().unwrap();
    let runtime = tokio::runtime::Runtime::new().unwrap();
    let cinemeta = runtime.block_on(fake_cinemeta());
    let config = prepare(data.path(), &cinemeta, "");
    add_account(&config);
    let accounts = Accounts::open(&config.accounts()).unwrap();
    accounts
        .add_with_role("ion", "parola-ion", Role::Member)
        .unwrap();
    accounts
        .add_with_role("eva", "parola-eva", Role::Editor)
        .unwrap();
    let (running, _asks) = start(config).unwrap();
    let base = format!("http://127.0.0.1:{}", running.port);
    runtime.block_on(async {
        let web = reqwest::Client::new();
        let nobody = web.get(format!("{base}/api/shelf")).send().await.unwrap();
        assert_eq!(nobody.status(), StatusCode::UNAUTHORIZED);
        let ion = cookie_of(&web, &base, "ion").await;
        let shelf = shelf_with(&web, &base, &ion, "Sintel", "tt1727587").await;
        let sintel = file_id(&shelf, "Sintel");
        let part = web
            .get(format!("{base}/api/media/{sintel}"))
            .header(COOKIE, &ion);
        let part = part.header(RANGE, "bytes=0-1").send().await.unwrap();
        assert_eq!(part.status(), StatusCode::PARTIAL_CONTENT);
        assert_eq!(part.text().await.unwrap(), "un");
        let spot = json!({ "id": sintel, "position": 30.0, "duration": 100.0 });
        let saved = web
            .post(format!("{base}/api/shelf/progress"))
            .header(COOKIE, &ion);
        let saved = saved.json(&spot).send().await.unwrap();
        assert_eq!(saved.status(), StatusCode::NO_CONTENT);
        let shelf = shelf_with(&web, &base, &ion, "Sintel", "tt1727587").await;
        let title = shelf
            .as_array()
            .unwrap()
            .iter()
            .find(|t| t["name"] == "Sintel");
        assert_eq!(title.unwrap()["files"][0]["position"], 30.0);

        let eva = cookie_of(&web, &base, "eva").await;
        let rematch = |cookie: &str| {
            let url = format!("{base}/api/titles/series/noctura:series-show/match");
            let body = json!({ "imdb_id": "tt0903747" });
            web.post(url).header(COOKIE, cookie).json(&body).send()
        };
        assert_eq!(rematch(&ion).await.unwrap().status(), StatusCode::FORBIDDEN);
        assert_eq!(rematch(&eva).await.unwrap().status(), StatusCode::OK);
        let shelf = shelf_with(&web, &base, &ion, "Breaking Bad", "tt0903747").await;
        let episode = file_id(&shelf, "Breaking Bad");
        // Anul vine din titlul ales, nu din numele fișierului.
        let show = shelf
            .as_array()
            .unwrap()
            .iter()
            .find(|t| t["name"] == "Breaking Bad");
        assert_eq!(show.unwrap()["year"], 2008);

        let delete = |cookie: &str, id: &str| {
            let url = format!("{base}/api/media/{id}");
            web.delete(url).header(COOKIE, cookie).send()
        };
        assert_eq!(
            delete(&ion, &sintel).await.unwrap().status(),
            StatusCode::FORBIDDEN
        );
        assert_eq!(
            delete(&eva, &sintel).await.unwrap().status(),
            StatusCode::NO_CONTENT
        );
        assert_eq!(
            delete(&eva, &episode).await.unwrap().status(),
            StatusCode::NO_CONTENT
        );
        let films = data.path().join("films");
        assert!(films.is_dir() && !films.join("Sintel.2010.1080p.mp4").exists());
        // Folderul serialului a rămas gol, deci a plecat și el.
        assert!(!films.join("Show").exists());
    });
    let journal = accounts.journal(10).unwrap();
    let done: Vec<(&str, &str)> = journal
        .iter()
        .map(|line| (line.account.as_str(), line.action.as_str()))
        .collect();
    assert_eq!(
        done,
        [("eva", "match"), ("eva", "delete"), ("eva", "delete")]
    );
    assert_eq!(journal[1].what, "Sintel.2010.1080p.mp4");
}
