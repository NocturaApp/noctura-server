//! Adresele de deschis pe celelalte dispozitive, de arătat în Setări și în
//! terminal: câte una pentru fiecare adresă din rețeaua locală a calculatorului.
//! Tunelurile VPN au și ele adrese private (10.x), dar din casă nu se ajunge prin
//! ele, așa că nu le arătăm.

use std::net::IpAddr;

use network_interface::{Addr, NetworkInterface, NetworkInterfaceConfig};

use crate::lan::is_local;

/// De exemplu `http://192.168.1.20:8787`; fără 127.0.0.1, care merge doar aici.
pub fn addresses(port: u16) -> Vec<String> {
    let mut found = Vec::new();
    let Ok(interfaces) = NetworkInterface::show() else {
        return found;
    };
    for interface in interfaces {
        if is_tunnel(&interface.name) {
            continue;
        }
        for addr in interface.addr {
            let Addr::V4(v4) = addr else {
                continue;
            };
            let ip = IpAddr::V4(v4.ip);
            let address = format!("http://{ip}:{port}");
            if is_local(ip) && !ip.is_loopback() && !found.contains(&address) {
                found.push(address);
            }
        }
    }
    found.sort();
    found
}

/// Numele interfețelor de VPN: `utun` pe macOS, `tun`/`wg`/`ppp` pe Linux.
fn is_tunnel(name: &str) -> bool {
    let tunnels = ["utun", "tun", "tap", "wg", "ppp", "ipsec"];
    for start in tunnels {
        if name.starts_with(start) {
            return true;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::is_tunnel;

    #[test]
    fn vpn_tunnels_are_not_shown() {
        assert!(is_tunnel("utun4"));
        assert!(is_tunnel("wg0"));
        assert!(!is_tunnel("en0"));
        assert!(!is_tunnel("eth0"));
    }
}
