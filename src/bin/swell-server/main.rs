//! `swell-server`: serverul de acasă fără interfață, pentru un calculator care stă
//! pornit (NAS, mini PC, Docker). Are motorul de torrent al lui, deci nu trebuie
//! pornit în același timp cu aplicația Swell pe același folder de cache.
//!
//!     swell-server [--port 8787] [--data DIR] [--cache DIR]
//!                  [--vpn INTERFAȚĂ [--kill-switch] | --proxy socks5://...]
//!     swell-server add-user NUME      (parola se cere în terminal sau vine pe stdin)
//!     swell-server remove-user NUME
//!     swell-server users

mod args;
mod serve;
mod users;

use args::{Command, read_args};

fn main() {
    let options = match read_args(std::env::args().skip(1).collect()) {
        Ok(options) => options,
        Err(error) => {
            eprintln!("{error}\n\n{}", args::USAGE);
            std::process::exit(2);
        }
    };
    let done = match &options.command {
        Command::Serve => serve::serve(&options),
        Command::AddUser(name) => users::add(&options, name),
        Command::RemoveUser(name) => users::remove(&options, name),
        Command::Users => users::list(&options),
    };
    if let Err(error) = done {
        eprintln!("swell-server: {error:#}");
        std::process::exit(1);
    }
}
