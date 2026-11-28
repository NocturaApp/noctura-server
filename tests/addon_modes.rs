//! Modurile add-on-ului, prin HTTP. Privat: fără login nu se vede nimic, nici
//! fișierul filmului; aplicația Noctura intră cu `POST /addon/login` și
//! `Authorization: Bearer`; cu `stremio_links = false` linkul personal nu merge.
//! Public: același link, fără cont, pentru oricine.

mod addon_setup;

use std::time::Duration;

use addon_setup::{add_account, json_of, prepare};
use axum::http::StatusCode;
use axum::http::header::AUTHORIZATION;
use noctura_server::{Running, start};
use serde_json::{Value, json};

/// Episodul din folderul de test; fără Cinemeta, id-ul rămâne `noctura:`.
const EPISODE: &str = "stream/series/noctura:series-show:1:2.json";

fn server(addon: &str) -> (tempfile::TempDir, Running, String, String) {
    let data = tempfile::tempdir().unwrap();
    let config = prepare(data.path(), "", addon);
    let token = add_account(&config);
    let (running, _asks) = start(config).unwrap();
    let base = format!("http://127.0.0.1:{}/addon", running.addon_port.unwrap());
    (data, running, base, token)
}

/// Adresa primului fișier al episodului. Catalogul se citește în fundal după
/// pornire, deci primele cereri pot găsi încă un catalog gol.
async fn first_url(base: &str, session: Option<&str>) -> String {
    let web = reqwest::Client::new();
    for _ in 0..50 {
        let mut request = web.get(format!("{base}/{EPISODE}"));
        if let Some(session) = session {
            request = request.header(AUTHORIZATION, format!("Bearer {session}"));
        }
        let streams: Value = request.send().await.unwrap().json().await.unwrap();
        if let Some(url) = streams["streams"][0]["url"].as_str() {
            return url.to_string();
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    panic!("catalogul n-a apărut");
}

#[test]
fn the_private_mode_needs_a_login() {
    let (_data, _running, base, token) = server("stremio_links = false");
    let runtime = tokio::runtime::Runtime::new().unwrap();
    runtime.block_on(async {
        let web = reqwest::Client::new();
        let status = |url: String, session: Option<String>| {
            let mut request = web.get(url);
            if let Some(session) = session {
                request = request.header(AUTHORIZATION, format!("Bearer {session}"));
            }
            async move { request.send().await.unwrap().status() }
        };
        assert_eq!(
            status(format!("{base}/manifest.json"), None).await,
            StatusCode::UNAUTHORIZED
        );
        let link = format!("{base}/{token}/manifest.json");
        assert_eq!(
            status(link, None).await,
            StatusCode::UNAUTHORIZED,
            "linkurile sunt oprite"
        );

        let wrong = json!({"name": "Ana", "password": "alta"});
        let wrong = web
            .post(format!("{base}/login"))
            .json(&wrong)
            .send()
            .await
            .unwrap();
        assert_eq!(wrong.status(), StatusCode::UNAUTHORIZED);
        let right = json!({"name": "Ana", "password": "parola-ana"});
        let right = web
            .post(format!("{base}/login"))
            .json(&right)
            .send()
            .await
            .unwrap();
        let session = right.json::<Value>().await.unwrap()["session"]
            .as_str()
            .unwrap()
            .to_string();

        let url = first_url(&base, Some(&session)).await;
        assert!(url.starts_with(&format!("{base}/file/")), "{url}");
        assert_eq!(status(url.clone(), None).await, StatusCode::UNAUTHORIZED);
        assert_eq!(status(url, Some(session.clone())).await, StatusCode::OK);

        let out = web.post(format!("{base}/logout"));
        out.header(AUTHORIZATION, format!("Bearer {session}"))
            .send()
            .await
            .unwrap();
        let after = status(format!("{base}/manifest.json"), Some(session)).await;
        assert_eq!(
            after,
            StatusCode::UNAUTHORIZED,
            "după logout sesiunea nu mai merge"
        );
    });
}

#[test]
fn the_public_mode_is_open_to_everyone() {
    let (_data, _running, base, _token) = server("mode = \"public\"");
    let runtime = tokio::runtime::Runtime::new().unwrap();
    runtime.block_on(async {
        let manifest = json_of(&format!("{base}/manifest.json")).await;
        assert_eq!(manifest["id"], "app.noctura.server");
        let url = first_url(&base, None).await;
        assert!(url.starts_with(&format!("{base}/file/")), "{url}");
        let film = reqwest::get(url).await.unwrap();
        assert_eq!(film.status(), StatusCode::OK);
        assert_eq!(film.text().await.unwrap(), "episodul doi");
    });
}
