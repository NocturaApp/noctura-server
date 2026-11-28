//! În modul privat, filmul din S3 trece prin server: fiecare cerere a playerului
//! (cu `Range`, pentru salt) devine o cerere spre S3, cu o adresă pre-semnată care
//! expiră după un minut și nu iese de pe server. S3 verifică semnătura doar la
//! începutul cererii, deci un film lung curge mai departe și după acel minut.

use std::time::Duration;

use axum::body::Body;
use axum::http::header::{ACCEPT_RANGES, CONTENT_LENGTH, CONTENT_RANGE, CONTENT_TYPE, RANGE};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};

use crate::s3::S3;

const SIGNED_FOR: Duration = Duration::from_secs(60);

pub async fn relay(client: &reqwest::Client, s3: &S3, key: &str, asked: &HeaderMap) -> Response {
    let mut request = client.get(s3.read_url(key, SIGNED_FOR));
    if let Some(range) = asked.get(RANGE) {
        request = request.header(RANGE, range.clone());
    }
    let answer = match request.send().await {
        Ok(answer) => answer,
        Err(error) => {
            eprintln!("noctura-server: S3 nu răspunde: {error}");
            return StatusCode::BAD_GATEWAY.into_response();
        }
    };
    let mut response = Response::builder().status(answer.status());
    for name in [CONTENT_TYPE, CONTENT_LENGTH, CONTENT_RANGE, ACCEPT_RANGES] {
        if let Some(value) = answer.headers().get(&name) {
            response = response.header(name, value.clone());
        }
    }
    match response.body(Body::from_stream(answer.bytes_stream())) {
        Ok(response) => response,
        Err(_) => StatusCode::BAD_GATEWAY.into_response(),
    }
}
