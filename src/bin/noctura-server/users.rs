//! Conturile, din terminal. Parola se cere fără ecou când rulăm într-un terminal;
//! altfel (de exemplu `echo parola | noctura-server add-user Ana` în Docker) se
//! citește prima linie de pe stdin.

use std::io::{BufRead, IsTerminal};

use noctura_server::{Accounts, remove_account};

use crate::args::Options;

pub fn add(options: &Options, name: &str) -> anyhow::Result<()> {
    let password = read_password()?;
    let accounts = Accounts::open(&options.config.accounts())?;
    let account = accounts.add(name, &password)?;
    println!("Contul „{}” e gata.", account.name);
    Ok(())
}

pub fn remove(options: &Options, name: &str) -> anyhow::Result<()> {
    let accounts = Accounts::open(&options.config.accounts())?;
    let found = accounts
        .list()?
        .into_iter()
        .find(|a| a.name.eq_ignore_ascii_case(name));
    let Some(account) = found else {
        anyhow::bail!("nu există contul „{name}”");
    };
    remove_account(&options.config, account.id)?;
    println!("Contul „{}” și istoricul lui au fost șterse.", account.name);
    Ok(())
}

pub fn list(options: &Options) -> anyhow::Result<()> {
    for account in Accounts::open(&options.config.accounts())?.list()? {
        println!("{}", account.name);
    }
    Ok(())
}

fn read_password() -> anyhow::Result<String> {
    if std::io::stdin().is_terminal() {
        return Ok(rpassword::prompt_password("Parola: ")?);
    }
    let mut line = String::new();
    std::io::stdin().lock().read_line(&mut line)?;
    Ok(line.trim_end_matches(['\r', '\n']).to_string())
}
