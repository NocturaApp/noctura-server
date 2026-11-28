//! Serverul pornit: un runtime tokio al lui, ca în `noctura-torrent`, ascultând pe
//! toate interfețele (`0.0.0.0`), ca dispozitivele din casă să ajungă la el.
//! Cine îl pornește primește canalul de cereri pentru motor și răspunde cu
//! `answer`. Când `Running` dispare, dispare și serverul, cu tot ce rula în el.
//! Cu filme proprii în setări (folder sau S3), pornește și catalogul lor și
//! portul add-on-ului Stremio (`addon_listen.rs`).

use std::net::{Ipv4Addr, SocketAddr};
use std::sync::Arc;

use futures::channel::{mpsc, oneshot};
use noctura_torrent::{Engine, Opened};
use tokio::net::TcpListener;
use tokio::runtime::Runtime;

use crate::accounts::Accounts;
use crate::addon_listen::listen;
use crate::ask::{self, Ask, Asks};
use crate::ask_videos::pass_videos;
use crate::config::Config;
use crate::live::{IDLE, Live};
use crate::routes::routes;
use crate::s3::S3;
use crate::seed_keep::keep_seeding;
use crate::seeds::Seeds;
use crate::settings::Settings;
use crate::shelf::{Media, Shelf, keep_fresh};
use crate::state::State;

pub struct Running {
    runtime: Runtime,
    asks: Asks,
    pub port: u16,
    /// Portul add-on-ului Stremio, pe 127.0.0.1; `None` fără filme proprii.
    pub addon_port: Option<u16>,
}

/// Pornește serverul; dă și canalul pe care vin cererile pentru motor.
pub fn start(config: Config) -> anyhow::Result<(Running, mpsc::UnboundedReceiver<Ask>)> {
    // Conturile se deschid acum, ca un folder fără drept de scriere să se vadă la pornire.
    Accounts::open(&config.accounts())?;
    let media = media(&config)?;
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .thread_name("noctura-server")
        .worker_threads(2)
        .enable_all()
        .build()?;
    let listener = runtime.block_on(TcpListener::bind((Ipv4Addr::UNSPECIFIED, config.port)))?;
    let port = listener.local_addr()?.port();
    let (asks, receiver) = mpsc::unbounded();
    let state = State {
        config,
        live: Live::default(),
        media: media.clone(),
        asks: asks.clone(),
        local: reqwest::Client::builder().no_proxy().build()?,
        login_turn: Arc::new(tokio::sync::Mutex::new(())),
        seeds: Seeds::default(),
    };
    runtime.spawn(release_idle(state.live.clone(), asks.clone()));
    let mut addon_port = None;
    if media.settings.has_media() {
        runtime.spawn(keep_fresh(media.clone()));
        let port = media.settings.addon.port;
        addon_port = Some(listen(&runtime, state.clone(), port)?);
    }
    if media.settings.seed.enabled && media.settings.folder.is_some() {
        runtime.spawn(keep_seeding(state.clone()));
    }
    let app = routes(state).into_make_service_with_connect_info::<SocketAddr>();
    runtime.spawn(async move {
        if let Err(error) = axum::serve(listener, app).await {
            eprintln!("noctura-server: serverul s-a oprit: {error}");
        }
    });
    let running = Running {
        runtime,
        asks,
        port,
        addon_port,
    };
    Ok((running, receiver))
}

/// Setările citite la pornire: o greșeală în fișier oprește pornirea, ca să se vadă.
fn media(config: &Config) -> anyhow::Result<Media> {
    let settings = Settings::read(&config.settings())?;
    let s3 = match &settings.s3 {
        Some(s3) => Some(S3::new(s3)?),
        None => None,
    };
    Ok(Media {
        settings,
        s3,
        shelf: Shelf::default(),
        matches: config.matches(),
        client: reqwest::Client::new(),
    })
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
            (Ask::Videos { answer, .. }, None) => {
                let error = anyhow::anyhow!("motorul de torrent nu e pornit acum");
                let _ = answer.send(Err(error));
            }
            (Ask::Videos { source, answer }, Some(engine)) => {
                let listed = engine.videos(&source);
                self.runtime.spawn(pass_videos(listed, answer));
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
