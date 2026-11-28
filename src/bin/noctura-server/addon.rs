//! Linkul de Stremio al unui cont, din terminal. Cheia se arată o singură dată,
//! acum: serverul păstrează doar hash-ul ei. Un link nou îl înlocuiește pe cel
//! vechi; `addon-revoke` îl oprește fără să dea altul. În modul public linkul e
//! unul singur, fără cheie.

use noctura_server::{Accounts, Mode, Settings, addresses};

use crate::args::Options;
use crate::users::find;

pub fn link(options: &Options, name: &str) -> anyhow::Result<()> {
    let settings = Settings::read(&options.config.settings())?;
    match (settings.addon.mode, settings.addon.stremio_links) {
        (Mode::Public, _) => {
            println!("Serverul e public: linkul e același pentru toți, fără cheie.");
            print_links(options, &settings, "");
            return Ok(());
        }
        (Mode::Private, false) => {
            anyhow::bail!("linkurile de Stremio sunt oprite (stremio_links = false)");
        }
        (Mode::Private, true) => {}
    }
    let accounts = Accounts::open(&options.config.accounts())?;
    let account = find(&accounts, name)?;
    let token = accounts.new_addon_token(account.id)?;
    println!(
        "Linkul de Stremio pentru „{}” (în Stremio: Add-ons → caută → lipește):",
        account.name
    );
    print_links(options, &settings, &format!("/{token}"));
    println!("Linkul vechi al contului, dacă era unul, nu mai merge.");
    Ok(())
}

/// `token` e `/{cheie}`, sau gol în modul public.
fn print_links(options: &Options, settings: &Settings, token: &str) {
    if let Some(public) = &settings.addon.public_url {
        let public = public.trim_end_matches('/');
        println!("  din afara casei: {public}/addon{token}/manifest.json");
    }
    for address in addresses(options.config.port) {
        println!("  din casă:        {address}/addon{token}/manifest.json");
    }
}

pub fn revoke(options: &Options, name: &str) -> anyhow::Result<()> {
    let accounts = Accounts::open(&options.config.accounts())?;
    let account = find(&accounts, name)?;
    match accounts.revoke_addon_token(account.id)? {
        true => println!("Linkul de Stremio al lui „{}” nu mai merge.", account.name),
        false => println!("„{}” nu avea link de Stremio.", account.name),
    }
    Ok(())
}
