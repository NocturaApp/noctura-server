//! Un link direct spre un film. Numele vine din ultima parte a adresei (după
//! redirecționări), mărimea din `Content-Length`: fără ea nu știm când e gata.
//! Adresele din casă (localhost, 192.168…) nu se aduc: pagina n-are de ce să
//! ceară serverului ce e în rețeaua din casă. Se verifică adresa la care s-a
//! conectat cererea, deci și un nume care trimite spre casă e oprit.

use std::net::IpAddr;

use axum::http::StatusCode;
use percent_encoding::percent_decode_str;

use crate::fetch_source::Fetched;
use crate::state::State;
use crate::upload_place::Refusal;

pub async fn open_link(state: &State, source: &str) -> Result<Fetched, Refusal> {
    let Ok(url) = reqwest::Url::parse(source) else {
        return Err((StatusCode::UNPROCESSABLE_ENTITY, "bad-source"));
    };
    let answer = state.media.client.get(url).send().await;
    let Ok(response) = answer.and_then(|answer| answer.error_for_status()) else {
        return Err((StatusCode::BAD_GATEWAY, "no-link"));
    };
    let peer = response.remote_addr().map(|address| address.ip());
    if peer.is_none_or(is_home) {
        return Err((StatusCode::UNPROCESSABLE_ENTITY, "home-link"));
    }
    let Some(size) = response.content_length().filter(|size| *size > 0) else {
        return Err((StatusCode::UNPROCESSABLE_ENTITY, "no-size"));
    };
    let last = response.url().path().rsplit('/').next().unwrap_or("");
    let name = percent_decode_str(last).decode_utf8_lossy().to_string();
    Ok(Fetched {
        name,
        size,
        response,
        torrent: None,
    })
}

pub fn is_home(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(ip) => {
            ip.is_loopback() || ip.is_private() || ip.is_link_local() || ip.is_unspecified()
        }
        IpAddr::V6(ip) => match ip.to_ipv4_mapped() {
            Some(v4) => is_home(IpAddr::V4(v4)),
            None => ip.is_loopback() || ip.is_unique_local() || ip.is_unspecified(),
        },
    }
}
