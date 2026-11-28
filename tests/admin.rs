//! Pagina „Conturi”, prin HTTP: doar administratorul vede și schimbă conturile,
//! nu se poate încurca singur (rol, ștergere), iar jurnalul ține minte tot.

mod addon_setup;

use addon_setup::{add_account, fake_cinemeta, prepare};
use axum::http::StatusCode;
use axum::http::header::{COOKIE, SET_COOKIE};
use noctura_server::{Accounts, Role, start};
use serde_json::{Value, json};

async fn login(web: &reqwest::Client, base: &str, name: &str, password: &str) -> Option<String> {
    let body = json!({ "name": name, "password": password });
    let answer = web
        .post(format!("{base}/api/login"))
        .json(&body)
        .send()
        .await
        .unwrap();
    let set = answer.headers().get(SET_COOKIE)?.to_str().unwrap();
    Some(set.split(';').next().unwrap().to_string())
}

#[test]
fn only_the_administrator_manages_accounts() {
    let data = tempfile::tempdir().unwrap();
    let runtime = tokio::runtime::Runtime::new().unwrap();
    let cinemeta = runtime.block_on(fake_cinemeta());
    let config = prepare(data.path(), &cinemeta, "");
    add_account(&config);
    let accounts = Accounts::open(&config.accounts()).unwrap();
    let ana = accounts.find(1).unwrap().unwrap();
    accounts
        .add_with_role("Ion", "parola-ion", Role::Member)
        .unwrap();
    let (running, _asks) = start(config).unwrap();
    let base = format!("http://127.0.0.1:{}", running.port);
    runtime.block_on(async {
        let web = reqwest::Client::new();
        let ion = login(&web, &base, "Ion", "parola-ion").await.unwrap();
        let admin = login(&web, &base, "Ana", "parola-ana").await.unwrap();
        let list = |cookie: String| {
            web.get(format!("{base}/api/accounts"))
                .header(COOKIE, cookie)
                .send()
        };
        assert_eq!(list(ion).await.unwrap().status(), StatusCode::FORBIDDEN);
        let all: Value = list(admin.clone()).await.unwrap().json().await.unwrap();
        assert_eq!(all.as_array().unwrap().len(), 2);

        let add = |body: Value| {
            web.post(format!("{base}/api/accounts"))
                .header(COOKIE, &admin)
                .json(&body)
                .send()
        };
        let short = add(json!({ "name": "Dan", "password": "scurt", "role": "editor" }))
            .await
            .unwrap();
        assert_eq!(short.status(), StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(short.text().await.unwrap(), "short-password");
        let dan = add(json!({ "name": "Dan", "password": "parola-dan", "role": "editor" }))
            .await
            .unwrap();
        assert_eq!(dan.status(), StatusCode::CREATED);
        let dan: Value = dan.json().await.unwrap();
        assert_eq!(dan["role"], "editor");
        let dan_id = dan["id"].as_i64().unwrap();

        let change = |id: i64, body: Value| {
            web.patch(format!("{base}/api/accounts/{id}"))
                .header(COOKIE, &admin)
                .json(&body)
                .send()
        };
        let own = change(ana.id, json!({ "role": "member" })).await.unwrap();
        assert_eq!(own.status(), StatusCode::CONFLICT);
        assert_eq!(
            change(dan_id, json!({ "role": "member" }))
                .await
                .unwrap()
                .status(),
            StatusCode::NO_CONTENT
        );
        let new = change(dan_id, json!({ "password": "parola-noua" }))
            .await
            .unwrap();
        assert_eq!(new.status(), StatusCode::NO_CONTENT);
        assert!(login(&web, &base, "Dan", "parola-dan").await.is_none());
        assert!(login(&web, &base, "Dan", "parola-noua").await.is_some());

        let delete = |id: i64| {
            web.delete(format!("{base}/api/accounts/{id}"))
                .header(COOKIE, &admin)
                .send()
        };
        assert_eq!(delete(ana.id).await.unwrap().status(), StatusCode::CONFLICT);
        assert_eq!(
            delete(dan_id).await.unwrap().status(),
            StatusCode::NO_CONTENT
        );
        let journal = web
            .get(format!("{base}/api/journal"))
            .header(COOKIE, &admin);
        let journal: Value = journal.send().await.unwrap().json().await.unwrap();
        let actions: Vec<&str> = journal
            .as_array()
            .unwrap()
            .iter()
            .map(|l| l["action"].as_str().unwrap())
            .collect();
        assert_eq!(
            actions,
            ["remove-account", "password", "role", "add-account"]
        );
        assert_eq!(journal[2]["what"], "Dan → member");
    });
    assert!(accounts.find(1).unwrap().unwrap().role == Role::Administrator);
}
