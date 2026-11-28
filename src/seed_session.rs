//! Sesiunea BitTorrent a seed-ului, separată de motorul aplicației. Motorul e făcut
//! pentru intimitate (fără port deschis, fără DHT direct), deci n-ar putea fi găsit
//! de nimeni. Aici e invers: ascultăm pe un port și ne anunțăm în DHT, ca alții să
//! ne găsească. Pornește doar cu `[seed] enabled = true`.

use std::net::{Ipv4Addr, SocketAddr};
use std::path::PathBuf;
use std::sync::Arc;

use librqbit::{DhtSessionConfig, ListenerMode, ListenerOptions, Session, SessionOptions};

use crate::settings::SeedSettings;

pub async fn open(folder: PathBuf, settings: &SeedSettings) -> anyhow::Result<Arc<Session>> {
    std::fs::create_dir_all(&folder)?;
    let options = SessionOptions {
        // Fără `persistence`: nu scriem nimic pe disc în afară de fișierele `.torrent`.
        dht: Some(DhtSessionConfig {
            persistence: None,
            ..Default::default()
        }),
        listen: Some(ListenerOptions {
            mode: ListenerMode::TcpOnly,
            listen_addr: SocketAddr::from((Ipv4Addr::UNSPECIFIED, settings.port)),
            // Serverul nu umblă singur la router; portul se deschide de mână.
            enable_upnp_port_forwarding: false,
            ..Default::default()
        }),
        persistence: None,
        // Ce e pe server se vede deja în casă prin pagina web.
        disable_local_service_discovery: true,
        ..Default::default()
    };
    Session::new_with_opts(folder, options).await
}
