//! Ce cere serverul motorului de torrent. Motorul rămâne al celui care l-a pornit
//! (aplicația sau `noctura-server` fără interfață), care primește cererile pe un
//! canal și le dă mai departe cu `Running::answer`. Așa, serverul nu ține motorul
//! și nu-l încurcă atunci când aplicația îl repornește pe alt drum (VPN, proxy).

use futures::channel::{mpsc, oneshot};
use noctura_torrent::{Opened, Pick, Video};

pub enum Ask {
    /// Deschide torrentul de la `source` și pregătește fișierul `pick`.
    Open {
        source: String,
        pick: Pick,
        answer: oneshot::Sender<anyhow::Result<Opened>>,
    },
    /// Nimeni nu se mai uită la torrentul cu acest infohash (ca `Engine::release`).
    Release(String),
    /// Filmele din torrent, fără să descarce nimic (`ask_videos.rs`).
    Videos {
        source: String,
        answer: oneshot::Sender<anyhow::Result<Vec<Video>>>,
    },
}

pub type Asks = mpsc::UnboundedSender<Ask>;

/// Cere deschiderea și așteaptă răspunsul.
pub async fn open(asks: &Asks, source: &str, pick: Pick) -> anyhow::Result<Opened> {
    let (answer, receiver) = oneshot::channel();
    let ask = Ask::Open {
        source: source.to_string(),
        pick,
        answer,
    };
    if asks.unbounded_send(ask).is_err() {
        anyhow::bail!("aplicația nu mai primește cereri");
    }
    match receiver.await {
        Ok(opened) => opened,
        Err(_) => anyhow::bail!("motorul de torrent nu a răspuns"),
    }
}

pub fn release(asks: &Asks, info_hash: String) {
    let _ = asks.unbounded_send(Ask::Release(info_hash));
}
