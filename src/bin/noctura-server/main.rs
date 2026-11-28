//! `noctura-server`: serverul de acasă fără interfață, pentru un calculator care stă
//! pornit (NAS, mini PC, Docker). Are motorul de torrent al lui, deci nu trebuie
//! pornit în același timp cu aplicația Noctura pe același folder de cache.
//!
//!     noctura-server [--port 8787] [--data DIR] [--cache DIR]
//!                  [--vpn INTERFAȚĂ [--kill-switch] | --proxy socks5://...]
//!     noctura-server add-user NUME [--role ROL]  (parola se cere în terminal sau vine pe stdin)
//!     noctura-server set-role NUME ROL  (administrator, editor sau member)
//!     noctura-server set-password NUME
//!     noctura-server remove-user NUME
//!     noctura-server users
//!     noctura-server journal         (ultimele schimbări din bibliotecă)
//!     noctura-server addon-link NUME    (linkul de pus în Stremio)
//!     noctura-server addon-revoke NUME

mod addon;
mod args;
mod journal;
mod serve;
mod users;

use args::{Command, read_args};

fn main() {
    // Datele de pe vremea numelui Swell trec în Noctura (`old_name.rs`).
    noctura_library::move_old_data();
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
        Command::SetRole(name, role) => users::set_role(&options, name, *role),
        Command::RemoveUser(name) => users::remove(&options, name),
        Command::Users => users::list(&options),
        Command::Journal => journal::journal(&options),
        Command::SetPassword(name) => users::set_password(&options, name),
        Command::AddonLink(name) => addon::link(&options, name),
        Command::AddonRevoke(name) => addon::revoke(&options, name),
    };
    if let Err(error) = done {
        eprintln!("noctura-server: {error:#}");
        std::process::exit(1);
    }
}
