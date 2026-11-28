//! Argumentele din linia de comandă, citite de mână: puține și simple, fără
//! o bibliotecă întreagă pentru ele.

use std::path::PathBuf;

use noctura_server::{Config, PORT, Role};
use noctura_torrent::{Network, Route, cache_folder};

pub const USAGE: &str = "Folosire:
  noctura-server [--port 8787] [--data DIR] [--cache DIR]
               [--vpn INTERFAȚĂ [--kill-switch] | --proxy socks5://...]
  noctura-server add-user NUME [--role administrator|editor|member]
  noctura-server set-role NUME ROL
  noctura-server set-password NUME
  noctura-server remove-user NUME
  noctura-server users
  noctura-server journal            (cine a publicat, schimbat sau șters filme)
  noctura-server addon-link NUME     (linkul de Stremio; înlocuiește linkul vechi)
  noctura-server addon-revoke NUME";

pub enum Command {
    Serve,
    AddUser(String),
    SetRole(String, Role),
    SetPassword(String),
    RemoveUser(String),
    Users,
    Journal,
    AddonLink(String),
    AddonRevoke(String),
}

pub struct Options {
    pub command: Command,
    pub config: Config,
    pub cache: PathBuf,
    pub network: Network,
    /// Rolul unui cont nou (`add-user --role`); fără el, membru.
    pub role: Role,
}

pub fn read_args(args: Vec<String>) -> Result<Options, String> {
    let mut options = Options {
        command: Command::Serve,
        config: Config::new(PORT),
        cache: cache_folder(),
        network: Network::direct(),
        role: Role::Member,
    };
    let mut rest = args.into_iter();
    while let Some(arg) = rest.next() {
        match arg.as_str() {
            "--port" => options.config.port = number(rest.next())?,
            "--data" => options.config.data = PathBuf::from(value(rest.next(), &arg)?),
            "--cache" => options.cache = PathBuf::from(value(rest.next(), &arg)?),
            "--vpn" => options.network.route = Route::Interface(value(rest.next(), &arg)?),
            "--proxy" => options.network.route = Route::Socks5(value(rest.next(), &arg)?),
            "--kill-switch" => options.network.kill_switch = true,
            "add-user" => options.command = Command::AddUser(value(rest.next(), &arg)?),
            "--role" => options.role = role(rest.next())?,
            "set-role" => {
                let name = value(rest.next(), &arg)?;
                options.command = Command::SetRole(name, role(rest.next())?);
            }
            "set-password" => options.command = Command::SetPassword(value(rest.next(), &arg)?),
            "remove-user" => options.command = Command::RemoveUser(value(rest.next(), &arg)?),
            "users" => options.command = Command::Users,
            "journal" => options.command = Command::Journal,
            "addon-link" => options.command = Command::AddonLink(value(rest.next(), &arg)?),
            "addon-revoke" => options.command = Command::AddonRevoke(value(rest.next(), &arg)?),
            _ => return Err(format!("nu știu ce înseamnă „{arg}”")),
        }
    }
    Ok(options)
}

fn value(next: Option<String>, name: &str) -> Result<String, String> {
    next.ok_or_else(|| format!("lipsește valoarea după {name}"))
}

fn role(next: Option<String>) -> Result<Role, String> {
    let text = value(next, "--role")?;
    Role::parse(&text)
        .ok_or_else(|| format!("„{text}” nu e un rol: administrator, editor sau member"))
}

fn number(next: Option<String>) -> Result<u16, String> {
    let text = value(next, "--port")?;
    text.parse()
        .map_err(|_| format!("„{text}” nu e un port bun"))
}
