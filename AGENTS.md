# Notes for coding agents

Noctura Server serves the Noctura library to browsers on the home network, with
accounts (argon2 password hashes, SHA-256 session keys) and one history per account.
It is a library crate, used by the Noctura app, plus the `noctura-server` binary.

## Layout

- `src/` — the server: routes, login and sessions, accounts with fixed roles
  (`roles.rs`, checked on every request with `State::editor`), the film list, the
  stream forwarded from the torrent engine (with HTTP Range), the Stremio add-on
  (`addon_*.rs`), the browser uploads (`upload_*.rs`), the server's own titles in
  the web page (`own_*.rs`: list, play, progress, rematch, delete), the Accounts page
  for administrators (`admin_*.rs`, checked with `State::admin`) and the journal of
  changes (`journal.rs`, in `accounts.db`). Seeding (`seed_*.rs`, off by default)
  runs its own librqbit session with an open port and DHT, apart from the app's
  private torrent engine; S3 films are seeded from a local whole-file cache
  (`s3_cache*.rs`).
- `src/bin/noctura-server/` — the command line: `serve`, `add-user [--role]`,
  `set-role`, `set-password`, `remove-user`, `users`, `journal`, `addon-link`,
  `addon-revoke`.
- `web/` — the browser page (plain HTML, CSS and JS, built into the binary with `include_str!`).
  Its text is in `web/words.js`, in Romanian and English.
- `noctura-library` and `noctura-torrent` come from
  [NocturaApp/noctura](https://github.com/NocturaApp/noctura) through git. When you
  change them together with the server, work in the app repo with a
  `[patch."https://github.com/NocturaApp/noctura-server"]` entry pointing here.

## Commands

```sh
cargo test
cargo fmt
cargo run -- --port 8787
```

After a change here, the app picks it up with `cargo update -p noctura-server`.

## Code style (keep it simple)

- Code a person can read top to bottom. Small files and functions (about 50 lines).
- Every file starts with a short `//!` header: what it does and why.
- Plain loops and `match` instead of long iterator chains. No macros, generics,
  lifetimes or `dyn` unless they are really needed.
- Comments explain why, not what. Comments are written in Romanian.
- The server must never answer requests from outside the local network (`lan.rs`).
