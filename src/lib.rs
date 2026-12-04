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
//!
//! Conturile au roluri fixe (`roles.rs`). Editorii și administratorii pun filme
//! noi din pagina „Adaugă” (`upload_routes.rs`), direct în folderul serverului,
//! și le schimbă sau le șterg din pagina web (`own_routes.rs`), cu jurnal (`journal.rs`).

mod account_password;
mod account_roles;
#[cfg(test)]
mod account_roles_tests;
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
mod addon_subtitles;
mod addon_tokens;
mod addon_torrent;
#[cfg(test)]
mod addon_torrent_tests;
mod addresses;
mod admin_accounts;
mod admin_change;
mod admin_invites;
mod admin_libraries;
mod admin_limits;
mod admin_routes;
mod admin_space;
mod album_access;
mod album_files;
mod album_link_admin;
mod album_link_keys;
mod album_link_open;
mod album_links;
mod album_list;
mod album_one;
mod album_people;
mod album_routes;
#[cfg(test)]
mod album_tests;
mod albums;
mod albums_schema;
mod ask;
mod ask_videos;
mod catalog;
mod catalog_find;
#[cfg(test)]
mod catalog_tests;
mod cinemeta;
mod cinemeta_meta;
mod cinemeta_pick;
mod config;
mod cookie;
mod device_routes;
mod devices;
#[cfg(test)]
mod devices_tests;
mod exif;
mod exif_reader;
mod fetch_copy;
mod fetch_link;
mod fetch_pack;
mod fetch_progress;
mod fetch_source;
mod fetch_start;
#[cfg(test)]
mod fetch_tests;
mod films;
mod forward;
mod invites;
mod invites_list;
mod join;
mod journal;
mod lan;
mod libraries;
mod limits;
mod live;
mod login;
mod matches;
mod matches_year;
mod media_name;
#[cfg(test)]
mod media_name_tests;
mod media_scan;
mod media_serve;
mod open_film;
mod own_delete;
mod own_list;
mod own_list_build;
mod own_play;
mod own_progress;
mod own_rematch;
mod own_rename;
mod own_routes;
mod own_save;
mod own_subtitles;
mod owned;
mod pages;
mod parts;
#[cfg(test)]
mod parts_tests;
mod password;
mod people_routes;
mod photo_add;
mod photo_serve;
mod photo_sizes;
mod photo_store;
mod photos;
mod probe;
mod probe_check;
mod probe_route;
mod progress;
mod reader;
mod roles;
mod routes;
mod rules;
mod running;
mod s3;
mod s3_cache;
mod s3_cache_keep;
#[cfg(test)]
mod s3_cache_tests;
mod s3_relay;
mod s3_write;
mod seed_add;
mod seed_keep;
mod seed_make;
mod seed_one;
mod seed_routes;
mod seed_session;
mod seed_settings;
#[cfg(test)]
mod seed_tests;
mod seeds;
mod sessions;
#[cfg(test)]
mod sessions_tests;
mod settings;
mod setup;
mod setup_place;
#[cfg(test)]
mod setup_tests;
mod share_admin;
mod shares;
mod shelf;
mod shelf_match;
mod sight;
mod sight_catalog;
#[cfg(test)]
mod sight_tests;
mod state;
mod stream;
mod subtitles_find;
mod subtitles_vtt;
mod sync_routes;
mod sync_store;
#[cfg(test)]
mod sync_tests;
mod title_rule_route;
mod title_rules;
mod upload_move;
mod upload_names;
#[cfg(test)]
mod upload_names_tests;
mod upload_piece;
mod upload_place;
mod upload_preview;
mod upload_publish;
mod upload_routes;
mod upload_search;
mod upload_send;
mod upload_start;
mod user_library;
mod watch;

pub use accounts::{Account, Accounts};
pub use addresses::addresses;
pub use ask::Ask;
pub use config::{Config, PORT};
pub use devices::{CODE_LIFE, Device};
pub use roles::Role;
pub use rules::Refused;
pub use running::{Running, start};
pub use settings::{ADDON_PORT, Mode, Settings};
pub use user_library::remove_account;
