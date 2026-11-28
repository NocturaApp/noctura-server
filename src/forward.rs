//! Octeții filmului vin de la serverul local al motorului (`noctura-torrent`), care
//! știe deja de `Range`, de sursa web și de kill switch. Aici doar îi dăm mai
//! departe browserului, cu anteturile care contează pentru salt și durată.

use axum::body::Body;
use axum::http::HeaderValue;
use axum::http::header::{ACCEPT_RANGES, CONTENT_LENGTH, CONTENT_RANGE, CONTENT_TYPE, RANGE};
use axum::response::Response;
use futures::StreamExt;

use crate::reader::Reader;

pub async fn forward(
    client: &reqwest::Client,
    url: &str,
    range: Option<&HeaderValue>,
    reader: Reader,
) -> anyhow::Result<Response> {
    let mut request = client.get(url);
    if let Some(range) = range {
        request = request.header(RANGE, range.clone());
    }
    let answer = request.send().await?;
    let mut response = Response::builder().status(answer.status());
    for name in [CONTENT_TYPE, CONTENT_LENGTH, CONTENT_RANGE, ACCEPT_RANGES] {
        if let Some(value) = answer.headers().get(&name) {
            response = response.header(name, value.clone());
        }
    }
    // `reader` pleacă din memorie abia odată cu ultimul octet (sau cu pagina închisă).
    let body = answer.bytes_stream().map(move |chunk| {
        let _still_reading = &reader;
        chunk
    });
    Ok(response.body(Body::from_stream(body))?)
}
