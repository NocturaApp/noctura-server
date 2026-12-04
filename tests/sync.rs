//! Sincronizarea prin HTTP, cum o face aplicația: două dispozitive ale aceluiași cont
//! se loghează cu `POST /addon/login`, unul trimite unde a rămas, celălalt îl ia.
//! Fără sesiune nu se vede nimic, iar un fel de date necunoscut e refuzat.

mod setup;

use axum::http::StatusCode;
use axum::http::header::AUTHORIZATION;
use serde_json::{Value, json};

#[test]
fn two_devices_of_one_account_share_progress() {
    let data = tempfile::tempdir().unwrap();
    let (running, _asks) = setup::start_server(setup::prepare(data.path()));
    let base = format!("http://127.0.0.1:{}", running.port);
    let runtime = tokio::runtime::Runtime::new().unwrap();
    runtime.block_on(share(&base));
}

async fn share(base: &str) {
    let web = reqwest::Client::new();
    let url = format!("{base}/api/sync");
    let nobody = web.get(format!("{url}?since=0")).send().await.unwrap();
    assert_eq!(nobody.status(), StatusCode::UNAUTHORIZED);

    let laptop = session(&web, base).await;
    let phone = session(&web, base).await;
    let change = json!({"items": [{
        "kind": "progress", "key": "aa:0",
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
    assert_eq!(page["items"][0]["key"], "aa:0");
    assert_eq!(page["items"][0]["body"]["position"], 30.0);
    assert_eq!(page["more"], false);

    let odd = json!({"items": [{"kind": "anything", "key": "x", "body": {}, "changed_at": 1}]});
    let refused = web.post(&url).header(AUTHORIZATION, &laptop).json(&odd);
    assert_eq!(refused.send().await.unwrap().status(), StatusCode::BAD_REQUEST);
}

/// `Bearer …`, ca în aplicație.
async fn session(web: &reqwest::Client, base: &str) -> String {
    let login = json!({"name": "Ana", "password": "parola-ana"});
    let answer: Value = web
        .post(format!("{base}/addon/login"))
        .json(&login)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    format!("Bearer {}", answer["session"].as_str().unwrap())
}
