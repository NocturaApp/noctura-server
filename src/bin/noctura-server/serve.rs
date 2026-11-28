//! Pornirea fără interfață: motorul de torrent, serverul, apoi firul principal
//! răspunde la cererile serverului până la Ctrl+C.

use futures::StreamExt;
use futures::executor::block_on;
use noctura_server::{addresses, start};
use noctura_torrent::{Engine, Route};

use crate::args::Options;

pub fn serve(options: &Options) -> anyhow::Result<()> {
    if options.network.route == Route::Direct {
        eprintln!("noctura-server: atenție, torentele pleacă direct (fără --vpn sau --proxy)");
    }
    let engine = Engine::start(options.cache.clone(), &options.network)?;
    engine.clean();
    let (running, mut asks) = start(options.config.clone())?;
    println!("Serverul Noctura ascultă pe portul {}.", running.port);
    for address in addresses(running.port) {
        println!("  Deschide în browser: {address}");
    }
    block_on(async {
        while let Some(ask) = asks.next().await {
            running.answer(Some(&engine), ask);
        }
    });
    Ok(())
}
