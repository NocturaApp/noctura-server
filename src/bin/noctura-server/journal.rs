//! `noctura-server journal`: cine a publicat, a schimbat sau a șters filme și
//! conturi, și când (`journal.rs` din bibliotecă).

use noctura_server::Accounts;

use crate::args::Options;

/// Ultimele 100 de schimbări, cea mai nouă la urmă.
pub fn journal(options: &Options) -> anyhow::Result<()> {
    for line in Accounts::open(&options.config.accounts())?.journal(100)? {
        println!(
            "{}  {}  {}  {}",
            line.at, line.account, line.action, line.what
        );
    }
    Ok(())
}
