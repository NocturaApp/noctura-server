//! Sincronizarea prin HTTP, cum o face aplicația: două dispozitive se leagă fiecare
//! cu un cod (`POST /api/pair`), unul trimite unde a rămas, celălalt îl ia. Fără
//! cheie nu se vede nimic, un cod nu merge de două ori, iar un fel de date
//! necunoscut e refuzat.

mod setup;

use axum::http::StatusCode;
use axum::http::header::AUTHORIZATION;
use noctura_server::{Accounts, Config};
use serde_json::{Value, json};

#[test]
fn two_linked_devices_share_progress() {
    let data = tempfile::tempdir().unwrap();
    let config = setup::prepare(data.path());
    let codes = [code(&config), code(&config)];
    let (running, _asks) = setup::start_server(config);
    let base = format!("http://127.0.0.1:{}", running.port);
    let runtime = tokio::runtime::Runtime::new().unwrap();
    runtime.block_on(share(&base, codes));
}

async fn share(base: &str, codes: [String; 2]) {
    let web = reqwest::Client::new();
    let url = format!("{base}/api/sync");
    let nobody = web.get(format!("{url}?since=0")).send().await.unwrap();
    assert_eq!(nobody.status(), StatusCode::UNAUTHORIZED);

    let laptop = pair(&web, base, &codes[0]).await.unwrap();
    let phone = pair(&web, base, &codes[1]).await.unwrap();
    assert!(pair(&web, base, &codes[0]).await.is_none());
    let change = json!({"items": [{
        "kind": "progress", "key": "p1/aa:0",
        "body": {"position": 30.0, "duration": 600.0}, "changed_at": 1000
    }]});
    let sent = web.post(&url).header(AUTHORIZATION, &laptop).json(&change);
    assert_eq!(sent.send().await.unwrap().status(), StatusCode::NO_CONTENT);

    let page: Value = web
        .get(format!("{url}?since=0"))
        .header(AUTHORIZATION, &phone)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(page["items"][0]["key"], "p1/aa:0");
    assert_eq!(page["items"][0]["body"]["position"], 30.0);
    assert_eq!(page["more"], false);

    let odd = json!({"items": [{"kind": "anything", "key": "x", "body": {}, "changed_at": 1}]});
    let refused = web.post(&url).header(AUTHORIZATION, &laptop).json(&odd);
    assert_eq!(
        refused.send().await.unwrap().status(),
        StatusCode::BAD_REQUEST
    );
}

/// Codul îl face administratorul (aici, direct în `accounts.db`).
fn code(config: &Config) -> String {
    let accounts = Accounts::open(&config.accounts()).unwrap();
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs() as i64;
    accounts.new_pair_code(now).unwrap()
}

/// `Bearer …`, ca în aplicație; `None` dacă serverul refuză codul.
async fn pair(web: &reqwest::Client, base: &str, code: &str) -> Option<String> {
    let body = json!({"code": code, "name": "test"});
    let answer = web
        .post(format!("{base}/api/pair"))
        .json(&body)
        .send()
        .await
        .unwrap();
    if answer.status() != StatusCode::OK {
        return None;
    }
    let answer: Value = answer.json().await.unwrap();
    Some(format!("Bearer {}", answer["token"].as_str().unwrap()))
}
