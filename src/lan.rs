//! Doar din rețeaua din casă: o cerere de la o adresă din afara LAN-ului primește
//! 403 înainte de orice altceva. Primim și 100.64.0.0/10, plaja folosită de
//! Tailscale, ca un VPN de casă să poată ajunge la server din afară.

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};

use axum::extract::{ConnectInfo, Request};
use axum::http::StatusCode;
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};

pub async fn only_lan(
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    request: Request,
    next: Next,
) -> Response {
    match is_local(peer.ip()) {
        true => next.run(request).await,
        false => StatusCode::FORBIDDEN.into_response(),
    }
}

pub fn is_local(ip: IpAddr) -> bool {
    match ip.to_canonical() {
        IpAddr::V4(ip) => local_v4(ip),
        IpAddr::V6(ip) => local_v6(ip),
    }
}

fn local_v4(ip: Ipv4Addr) -> bool {
    let [first, second, _, _] = ip.octets();
    let tailscale = first == 100 && (second & 0xC0) == 64;
    ip.is_loopback() || ip.is_private() || ip.is_link_local() || tailscale
}

/// `fc00::/7` (adrese unice locale) și `fe80::/10` (link-local).
fn local_v6(ip: Ipv6Addr) -> bool {
    let first = ip.segments()[0];
    ip.is_loopback() || (first & 0xFE00) == 0xFC00 || (first & 0xFFC0) == 0xFE80
}

#[cfg(test)]
mod tests {
    use super::*;

    fn local(text: &str) -> bool {
        is_local(text.parse().unwrap())
    }

    #[test]
    fn home_addresses_pass_and_internet_ones_do_not() {
        assert!(local("192.168.1.20"));
        assert!(local("10.0.0.5"));
        assert!(local("172.20.1.1"));
        assert!(local("127.0.0.1"));
        assert!(local("100.101.102.103"));
        assert!(local("::ffff:192.168.1.20"));
        assert!(local("fe80::1"));
        assert!(!local("8.8.8.8"));
        assert!(!local("172.32.0.1"));
        assert!(!local("100.128.0.1"));
        assert!(!local("2a00:1450::1"));
    }
}
