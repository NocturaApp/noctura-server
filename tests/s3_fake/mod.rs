//! Un bucket S3 fals, în memorie, cât trebuie serverului: lista, citirea, urcarea
//! în bucăți (multipart) și ștergerea. Semnăturile nu se verifică: aici testăm
//! serverul, nu S3. Cheile nu conțin caractere de scăpat în XML.
#![allow(dead_code)]

use std::collections::HashMap;
use std::net::Ipv4Addr;
use std::sync::{Arc, Mutex};

use axum::Router;
use axum::body::Bytes;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::get;

/// Obiectele, după cheie; bucățile unei urcări stau sub „upload-{număr}”.
pub type Objects = Arc<Mutex<HashMap<String, Vec<u8>>>>;
type Asked = Query<HashMap<String, String>>;

const NS: &str = "http://s3.amazonaws.com/doc/2006-03-01/";

/// Adresa bucketului (pentru `endpoint`) și obiectele lui, de citit din test.
pub async fn fake_s3() -> (String, Objects) {
    let objects = Objects::default();
    let listener = tokio::net::TcpListener::bind((Ipv4Addr::LOCALHOST, 0))
        .await
        .unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let app = Router::new()
        .route("/{bucket}", get(list))
        .route("/{bucket}/", get(list))
        .route(
            "/{bucket}/{*key}",
            get(read).put(put_part).post(post).delete(remove),
        )
        .with_state(objects.clone());
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    (url, objects)
}

async fn list(State(objects): State<Objects>) -> String {
    let mut contents = String::new();
    for (key, bytes) in objects.lock().unwrap().iter() {
        if !key.starts_with("upload-") {
            contents.push_str(&format!(
                "<Contents><Key>{key}</Key><Size>{}</Size></Contents>",
                bytes.len()
            ));
        }
    }
    format!(
        "<ListBucketResult xmlns=\"{NS}\">{contents}<IsTruncated>false</IsTruncated></ListBucketResult>"
    )
}

async fn read(State(objects): State<Objects>, Path((_, key)): Path<(String, String)>) -> Response {
    match objects.lock().unwrap().get(&key) {
        Some(bytes) => bytes.clone().into_response(),
        None => StatusCode::NOT_FOUND.into_response(),
    }
}

async fn put_part(State(objects): State<Objects>, Query(asked): Asked, body: Bytes) -> Response {
    let number = &asked["partNumber"];
    objects
        .lock()
        .unwrap()
        .insert(format!("upload-{number}"), body.to_vec());
    ([("etag", format!("\"etag-{number}\""))], "").into_response()
}

/// `?uploads` începe o urcare; `?uploadId=` o termină, lipind bucățile în ordine.
async fn post(
    State(objects): State<Objects>,
    Path((_, key)): Path<(String, String)>,
    Query(asked): Asked,
) -> String {
    if asked.contains_key("uploads") {
        return format!(
            "<InitiateMultipartUploadResult xmlns=\"{NS}\"><UploadId>u1</UploadId></InitiateMultipartUploadResult>"
        );
    }
    let mut objects = objects.lock().unwrap();
    let mut whole = Vec::new();
    let mut number = 1;
    while let Some(part) = objects.remove(&format!("upload-{number}")) {
        whole.extend(part);
        number += 1;
    }
    objects.insert(key, whole);
    format!("<CompleteMultipartUploadResult xmlns=\"{NS}\"></CompleteMultipartUploadResult>")
}

async fn remove(
    State(objects): State<Objects>,
    Path((_, key)): Path<(String, String)>,
) -> StatusCode {
    objects.lock().unwrap().remove(&key);
    StatusCode::NO_CONTENT
}
