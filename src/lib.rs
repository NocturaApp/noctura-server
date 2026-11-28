//! Serverul de acasă al lui Noctura: calculatorul din casă servește filmele din
//! bibliotecă browserelor din rețeaua locală (telefon, TV, alt laptop). Fiecare
//! se loghează cu contul lui (parole doar ca hash argon2) și are istoricul lui.
//! Filmul vine prin motorul de torrent al celui care a pornit serverul, cu salt
//! oriunde (HTTP Range). Din afara rețelei din casă serverul nu răspunde.
//!
//! Serverul poate avea și filme și seriale proprii, dintr-un folder sau dintr-un
//! bucket S3 (`settings.rs`), date mai departe în Stremio ca add-on, cu o cheie
//! pe cont (`addon_routes.rs`). Din afara casei ajunge doar add-on-ul, printr-un
//! port separat, pus în spatele unui reverse proxy cu HTTPS (`addon_listen.rs`).

mod accounts;
#[cfg(test)]
mod accounts_tests;
mod addon_access;
mod addon_json;
mod addon_listen;
mod addon_login;
mod addon_manifest;
mod addon_meta;
mod addon_routes;
mod addon_stream;
mod addon_tokens;
mod addresses;
mod ask;
mod catalog;
mod catalog_find;
#[cfg(test)]
mod catalog_tests;
mod cinemeta;
mod config;
mod cookie;
mod films;
mod forward;
mod lan;
mod live;
mod login;
mod matches;
mod media_name;
#[cfg(test)]
mod media_name_tests;
mod media_scan;
mod open_film;
mod pages;
mod password;
mod progress;
mod reader;
mod routes;
mod rules;
mod running;
mod s3;
mod s3_relay;
mod sessions;
#[cfg(test)]
mod sessions_tests;
mod settings;
mod shelf;
mod shelf_match;
mod state;
mod stream;
mod user_library;

pub use accounts::{Account, Accounts};
pub use addresses::addresses;
pub use ask::Ask;
pub use config::{Config, PORT};
pub use rules::Refused;
pub use running::{Running, start};
pub use settings::{ADDON_PORT, Mode, Settings};
pub use user_library::remove_account;
