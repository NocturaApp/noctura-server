//! Linkul de Stremio al unui cont, din terminal. Cheia se arată o singură dată,
//! acum: serverul păstrează doar hash-ul ei. Un link nou îl înlocuiește pe cel
//! vechi; `addon-revoke` îl oprește fără să dea altul.

use noctura_server::{Accounts, Settings, addresses};

use crate::args::Options;
use crate::users::find;

pub fn link(options: &Options, name: &str) -> anyhow::Result<()> {
    let accounts = Accounts::open(&options.config.accounts())?;
    let account = find(&accounts, name)?;
    let token = accounts.new_addon_token(account.id)?;
    let settings = Settings::read(&options.config.settings())?;
    println!(
        "Linkul de Stremio pentru „{}” (în Stremio: Add-ons → caută → lipește):",
        account.name
    );
    if let Some(public) = &settings.addon.public_url {
        let public = public.trim_end_matches('/');
        println!("  din afara casei: {public}/addon/{token}/manifest.json");
    }
    for address in addresses(options.config.port) {
        println!("  din casă:        {address}/addon/{token}/manifest.json");
    }
    println!("Linkul vechi al contului, dacă era unul, nu mai merge.");
    Ok(())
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
