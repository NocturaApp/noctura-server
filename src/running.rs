//! Serverul pornit: un runtime tokio al lui, ca în `swell-torrent`, ascultând pe
//! toate interfețele (`0.0.0.0`), ca dispozitivele din casă să ajungă la el.
//! Cine îl pornește primește canalul de cereri pentru motor și răspunde cu
//! `answer`. Când `Running` dispare, dispare și serverul, cu tot ce rula în el.

use std::net::{Ipv4Addr, SocketAddr};
use std::sync::Arc;

use futures::channel::{mpsc, oneshot};
use swell_torrent::{Engine, Opened};
use tokio::net::TcpListener;
use tokio::runtime::Runtime;

use crate::accounts::Accounts;
use crate::ask::{self, Ask, Asks};
use crate::config::Config;
use crate::live::{IDLE, Live};
use crate::routes::routes;
use crate::sessions::Sessions;
use crate::state::State;

pub struct Running {
    runtime: Runtime,
    asks: Asks,
    pub port: u16,
}

/// Pornește serverul; dă și canalul pe care vin cererile pentru motor.
pub fn start(config: Config) -> anyhow::Result<(Running, mpsc::UnboundedReceiver<Ask>)> {
    // Conturile se deschid acum, ca un folder fără drept de scriere să se vadă la pornire.
    Accounts::open(&config.accounts())?;
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .thread_name("swell-server")
        .worker_threads(2)
        .enable_all()
        .build()?;
    let listener = runtime.block_on(TcpListener::bind((Ipv4Addr::UNSPECIFIED, config.port)))?;
    let port = listener.local_addr()?.port();
    let (asks, receiver) = mpsc::unbounded();
    let state = State {
        config,
        sessions: Sessions::default(),
        live: Live::default(),
        asks: asks.clone(),
        local: reqwest::Client::builder().no_proxy().build()?,
        login_turn: Arc::new(tokio::sync::Mutex::new(())),
    };
    runtime.spawn(release_idle(state.live.clone(), asks.clone()));
    let app = routes(state).into_make_service_with_connect_info::<SocketAddr>();
    runtime.spawn(async move {
        if let Err(error) = axum::serve(listener, app).await {
            eprintln!("swell-server: serverul s-a oprit: {error}");
        }
    });
    let running = Running {
        runtime,
        asks,
        port,
    };
    Ok((running, receiver))
}

/// O dată pe minut, filmele pe care nu le mai citește nimeni se eliberează.
async fn release_idle(live: Live, asks: Asks) {
    loop {
        tokio::time::sleep(std::time::Duration::from_secs(60)).await;
        for info_hash in live.idle(IDLE) {
            ask::release(&asks, info_hash);
        }
    }
}

impl Running {
    /// Răspunde la o cerere cu motorul de acum; fără motor (VPN-ul lipsește), cu o eroare.
    pub fn answer(&self, engine: Option<&Engine>, ask: Ask) {
        match (ask, engine) {
            (Ask::Release(info_hash), Some(engine)) => engine.release(&info_hash),
            (Ask::Release(_), None) => {}
            (Ask::Open { answer, .. }, None) => {
                let error = anyhow::anyhow!("motorul de torrent nu e pornit acum");
                let _ = answer.send(Err(error));
            }
            (
                Ask::Open {
                    source,
                    pick,
                    answer,
                },
                Some(engine),
            ) => {
                let opened = engine.open(&source, pick);
                self.runtime
                    .spawn(pass_on(opened, answer, self.asks.clone()));
            }
        }
    }
}

/// Dă răspunsul motorului mai departe. Dacă cererea din browser a plecat între
/// timp, filmul deschis degeaba se eliberează, ca după orice `open`.
async fn pass_on(
    opened: oneshot::Receiver<anyhow::Result<Opened>>,
    answer: oneshot::Sender<anyhow::Result<Opened>>,
    asks: Asks,
) {
    let result = match opened.await {
        Ok(result) => result,
        Err(_) => Err(anyhow::anyhow!("motorul de torrent s-a oprit")),
    };
    if let Err(Ok(opened)) = answer.send(result) {
        ask::release(&asks, opened.info_hash);
    }
}
