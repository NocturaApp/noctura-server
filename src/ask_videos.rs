//! Lista filmelor dintr-un torrent, cerută motorului ca orice altă cerere
//! (`ask.rs`): pentru un pachet de sezon adus din pagina „Adaugă” (`fetch_pack.rs`).

use futures::channel::oneshot;
use noctura_torrent::Video;

use crate::ask::{Ask, Asks};

type Answer = anyhow::Result<Vec<Video>>;

pub async fn videos(asks: &Asks, source: &str) -> Answer {
    let (answer, receiver) = oneshot::channel();
    let ask = Ask::Videos {
        source: source.to_string(),
        answer,
    };
    if asks.unbounded_send(ask).is_err() {
        anyhow::bail!("aplicația nu mai primește cereri");
    }
    match receiver.await {
        Ok(listed) => listed,
        Err(_) => anyhow::bail!("motorul de torrent nu a răspuns"),
    }
}

/// Dă răspunsul motorului mai departe, de pe runtime-ul serverului.
pub async fn pass_videos(listed: oneshot::Receiver<Answer>, answer: oneshot::Sender<Answer>) {
    let result = match listed.await {
        Ok(result) => result,
        Err(_) => Err(anyhow::anyhow!("motorul de torrent s-a oprit")),
    };
    let _ = answer.send(result);
}
