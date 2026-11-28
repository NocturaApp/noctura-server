//! Pagina „Adaugă”, prin HTTP, ca browserul: un membru și cineva nelogat nu pot
//! încărca nimic; editorul încarcă un film în două bucăți, vede ce a recunoscut
//! serverul, caută altul și publică. Filmul ajunge în folder și în catalogul
//! add-on-ului cu id-ul IMDb ales.

mod addon_setup;

use std::time::Duration;

use addon_setup::{add_account, fake_cinemeta, json_of, prepare};
use axum::http::StatusCode;
use axum::http::header::{COOKIE, SET_COOKIE};
use noctura_server::{Accounts, Role, start};
use serde_json::{Value, json};

const FILM: &[u8] = b"un film pus din pagina";

async fn cookie_of(web: &reqwest::Client, base: &str, name: &str, password: &str) -> String {
    let login = json!({ "name": name, "password": password });
    let answer = web
        .post(format!("{base}/api/login"))
        .json(&login)
        .send()
        .await
        .unwrap();
    let set = answer.headers()[SET_COOKIE].to_str().unwrap();
    set.split(';').next().unwrap().to_string()
}

#[test]
fn editors_publish_movies_and_members_cannot() {
    let data = tempfile::tempdir().unwrap();
    let runtime = tokio::runtime::Runtime::new().unwrap();
    let cinemeta = runtime.block_on(fake_cinemeta());
    let config = prepare(data.path(), &cinemeta, "mode = \"public\"");
    add_account(&config);
    let accounts = Accounts::open(&config.accounts()).unwrap();
    accounts
        .add_with_role("Ion", "parola-ion", Role::Member)
        .unwrap();
    accounts
        .add_with_role("Eva", "parola-eva", Role::Editor)
        .unwrap();
    let (running, _asks) = start(config).unwrap();
    let base = format!("http://127.0.0.1:{}", running.port);
    let addon = format!("http://127.0.0.1:{}/addon", running.addon_port.unwrap());
    runtime.block_on(async {
        let web = reqwest::Client::new();
        let wanted = json!({ "path": "Filme/Sintel.mkv", "size": FILM.len() });
        let start = |cookie: Option<String>| {
            let mut request = web.post(format!("{base}/api/uploads")).json(&wanted);
            if let Some(cookie) = cookie {
                request = request.header(COOKIE, cookie);
            }
            async move { request.send().await.unwrap() }
        };
        assert_eq!(start(None).await.status(), StatusCode::UNAUTHORIZED);
        let ion = cookie_of(&web, &base, "Ion", "parola-ion").await;
        assert_eq!(
            start(Some(ion.clone())).await.status(),
            StatusCode::FORBIDDEN
        );
        let list = web.get(format!("{base}/api/films")).header(COOKIE, &ion);
        let list: Value = list.send().await.unwrap().json().await.unwrap();
        assert_eq!(list["role"], "member");

        let eva = cookie_of(&web, &base, "Eva", "parola-eva").await;
        let id = start(Some(eva.clone()))
            .await
            .json::<Value>()
            .await
            .unwrap()["id"]
            .as_str()
            .unwrap()
            .to_string();
        upload_in_two_pieces(&web, &base, &eva, &id).await;
        let preview = web
            .get(format!("{base}/api/uploads/{id}"))
            .header(COOKIE, &eva);
        let preview: Value = preview.send().await.unwrap().json().await.unwrap();
        assert_eq!(preview["title"], "Sintel");
        assert_eq!(preview["found"]["id"], "tt1727587");
        let search = web.get(format!("{base}/api/search?kind=movie&q=Sintel"));
        let found: Value = search
            .header(COOKIE, &eva)
            .send()
            .await
            .unwrap()
            .json()
            .await
            .unwrap();
        assert_eq!(found[0]["releaseInfo"], "2010");

        let chosen = json!({ "kind": "movie", "imdb_id": "tt1727587", "title": "Sintel" });
        let publish = web.post(format!("{base}/api/uploads/{id}/publish"));
        let published = publish
            .header(COOKIE, &eva)
            .json(&chosen)
            .send()
            .await
            .unwrap();
        assert_eq!(published.status(), StatusCode::OK);
        let placed = data.path().join("films/Sintel (2010)/Sintel (2010).mkv");
        assert_eq!(std::fs::read(placed).unwrap(), FILM);
        in_the_catalog(&addon).await;
    });
    let journal = accounts.journal(5).unwrap();
    assert_eq!(journal.len(), 1);
    assert_eq!(
        (journal[0].account.as_str(), journal[0].action.as_str()),
        ("Eva", "publish")
    );
    assert_eq!(journal[0].what, "Sintel (2010)/Sintel (2010).mkv");
}

async fn upload_in_two_pieces(web: &reqwest::Client, base: &str, cookie: &str, id: &str) {
    let (first, second) = FILM.split_at(10);
    let put = |offset: usize, piece: &'static [u8]| {
        let url = format!("{base}/api/uploads/{id}?offset={offset}");
        web.put(url).header(COOKIE, cookie).body(piece).send()
    };
    // O bucată de după o gaură: serverul spune de unde să reia.
    let gap = put(10, second).await.unwrap();
    assert_eq!(gap.status(), StatusCode::CONFLICT);
    assert_eq!(gap.json::<Value>().await.unwrap()["received"], 0);
    put(0, first).await.unwrap();
    let last: Value = put(10, second).await.unwrap().json().await.unwrap();
    assert_eq!(last["received"], FILM.len());
}

/// După „Publică” catalogul se citește din nou imediat, nu peste o jumătate de oră.
async fn in_the_catalog(addon: &str) {
    for _ in 0..50 {
        let movies = json_of(&format!("{addon}/catalog/movie/noctura-movies.json")).await;
        let streams = json_of(&format!("{addon}/stream/movie/tt1727587.json")).await;
        let count = streams["streams"].as_array().map_or(0, |list| list.len());
        // Sintel-ul din `prepare` plus cel publicat acum, sub același titlu.
        if movies["metas"][0]["id"] == "tt1727587" && count == 2 {
            return;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    panic!("filmul publicat n-a apărut în catalog");
}
