//! Serverul de acasă al lui Noctura: calculatorul din casă servește filmele din
//! bibliotecă browserelor din rețeaua locală (telefon, TV, alt laptop). Fiecare
//! se loghează cu contul lui (parole doar ca hash argon2) și are istoricul lui.
//! Filmul vine prin motorul de torrent al celui care a pornit serverul, cu salt
//! oriunde (HTTP Range). Din afara rețelei din casă serverul nu răspunde.

mod accounts;
#[cfg(test)]
mod accounts_tests;
mod addresses;
mod ask;
mod config;
mod cookie;
mod films;
mod forward;
mod lan;
mod live;
mod login;
mod open_film;
mod pages;
mod password;
mod progress;
mod reader;
mod routes;
mod rules;
mod running;
mod sessions;
#[cfg(test)]
mod sessions_tests;
mod state;
mod stream;
mod user_library;

pub use accounts::{Account, Accounts};
pub use addresses::addresses;
pub use ask::Ask;
pub use config::{Config, PORT};
pub use rules::Refused;
pub use running::{Running, start};
pub use user_library::remove_account;
