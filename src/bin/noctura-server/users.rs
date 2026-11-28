//! Conturile, din terminal. Parola se cere fără ecou când rulăm într-un terminal;
//! altfel (de exemplu `echo parola | noctura-server add-user Ana` în Docker) se
//! citește prima linie de pe stdin. Primul cont e mereu administrator.

use std::io::{BufRead, IsTerminal};

use noctura_server::{Account, Accounts, Role, remove_account};

use crate::args::Options;

pub fn add(options: &Options, name: &str) -> anyhow::Result<()> {
    let password = read_password()?;
    let accounts = Accounts::open(&options.config.accounts())?;
    let account = accounts.add_with_role(name, &password, options.role)?;
    println!(
        "Contul „{}” e gata ({}).",
        account.name,
        account.role.as_str()
    );
    Ok(())
}

pub fn remove(options: &Options, name: &str) -> anyhow::Result<()> {
    let accounts = Accounts::open(&options.config.accounts())?;
    let account = find(&accounts, name)?;
    remove_account(&options.config, account.id)?;
    println!("Contul „{}” și istoricul lui au fost șterse.", account.name);
    Ok(())
}

pub fn list(options: &Options) -> anyhow::Result<()> {
    for account in Accounts::open(&options.config.accounts())?.list()? {
        println!("{}  ({})", account.name, account.role.as_str());
    }
    Ok(())
}

/// O parolă nouă, cerută ca la `add-user`; sesiunile vechi ale contului se închid.
pub fn set_password(options: &Options, name: &str) -> anyhow::Result<()> {
    let accounts = Accounts::open(&options.config.accounts())?;
    let account = find(&accounts, name)?;
    accounts.set_password(account.id, &read_password()?)?;
    println!("„{}” are o parolă nouă.", account.name);
    Ok(())
}

pub fn set_role(options: &Options, name: &str, role: Role) -> anyhow::Result<()> {
    let accounts = Accounts::open(&options.config.accounts())?;
    let account = find(&accounts, name)?;
    accounts.set_role(account.id, role)?;
    println!("„{}” e acum {}.", account.name, role.as_str());
    Ok(())
}

/// Contul după nume, fără să conteze literele mari.
pub fn find(accounts: &Accounts, name: &str) -> anyhow::Result<Account> {
    let found = accounts
        .list()?
        .into_iter()
        .find(|a| a.name.eq_ignore_ascii_case(name));
    match found {
        Some(account) => Ok(account),
        None => anyhow::bail!("nu există contul „{name}”"),
    }
}

fn read_password() -> anyhow::Result<String> {
    if std::io::stdin().is_terminal() {
        return Ok(rpassword::prompt_password("Parola: ")?);
    }
    let mut line = String::new();
    std::io::stdin().lock().read_line(&mut line)?;
    Ok(line.trim_end_matches(['\r', '\n']).to_string())
}
