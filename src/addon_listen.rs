//! Al doilea port, doar pentru add-on-ul Stremio, ascultat doar pe 127.0.0.1.
//! E portul spre care trimite un reverse proxy cu HTTPS (Caddy, nginx, Cloudflare
//! Tunnel) de pe același calculator, ca Stremio să ajungă la filme și din afara
//! casei. Aici nu e nimic altceva: nici pagina web, nici login-ul, nici filmele
//! din torrente. Portul principal rămâne doar pentru rețeaua din casă (`lan.rs`).
//!
//! Proxy-ul trebuie să trimită doar spre acest port: cererile lui vin de la
//! 127.0.0.1, deci pe portul principal ar trece de `only_lan`.

use std::net::{Ipv4Addr, SocketAddr};

use tokio::net::TcpListener;
use tokio::runtime::Runtime;

use crate::addon_routes::addon_routes;
use crate::state::State;

/// Pornește portul add-on-ului; dă portul ales (0 în setări înseamnă oricare liber).
pub fn listen(runtime: &Runtime, state: State, port: u16) -> anyhow::Result<u16> {
    let listener = runtime.block_on(TcpListener::bind((Ipv4Addr::LOCALHOST, port)))?;
    let port = listener.local_addr()?.port();
    let app = addon_routes()
        .with_state(state)
        .into_make_service_with_connect_info::<SocketAddr>();
    runtime.spawn(async move {
        if let Err(error) = axum::serve(listener, app).await {
            eprintln!("noctura-server: add-on-ul Stremio s-a oprit: {error}");
        }
    });
    Ok(port)
}
