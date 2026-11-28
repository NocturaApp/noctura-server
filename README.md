<p align="center"><img src="docs/social.png" width="640" alt="Noctura Server"></p>

Noctura Server brings your [Noctura](https://github.com/NocturaApp/noctura) library to every
browser at home: phone, TV or another laptop. Each person signs in with their own account
and keeps their own history. It only answers inside your home network.

It runs inside the Noctura app (Settings → Home server) or on its own, on a computer that
stays on.

## Run it on its own

```sh
cargo run --release -- add-user alice     # asks for a password
cargo run --release -- --port 8787
```

Then open `http://<this computer's address>:8787` on another device.

Options: `--data DIR`, `--cache DIR`, and `--vpn INTERFACE [--kill-switch]` or
`--proxy socks5://…` to keep the torrent traffic private. Other commands:
`remove-user NAME`, `users`.

## Your own movies and series, in Stremio

The server can also serve its own files, from a folder or an S3-compatible bucket
(AWS, Cloudflare R2, Backblaze B2, MinIO), as a Stremio add-on. Titles, years and
episodes (`S01E04`) come from the file names; posters and IMDb ids from Cinemeta.

Put this in `server/noctura-server.toml` inside the data folder (on macOS,
`~/Library/Application Support/Noctura`) and `chmod 600` it:

```toml
folder = "/srv/movies"            # a folder, a bucket, or both

[s3]
endpoint = "https://<account>.r2.cloudflarestorage.com"
region = "auto"
bucket = "movies"
access_key = "…"                  # never leaves the server
secret_key = "…"

[addon]
mode = "private"                  # or "public"
stremio_links = true              # private mode: allow personal Stremio links
public_url = "https://movies.example.com"   # optional, for the printed link
```

**Public:** anyone with the link can browse and play, with no account:
`/addon/manifest.json`, for Stremio and Noctura alike. S3 files redirect to a
presigned link that lasts 6 hours.

**Private** (the default): nothing answers without signing in.

- The Noctura app signs in with `POST /addon/login` (`{"name", "password"}`),
  gets `{"session": "…"}` and sends `Authorization: Bearer …` with every request,
  movie files included. `POST /addon/logout` ends the session.
- Stremio has no accounts, so each person gets a personal, revocable link (a new
  link replaces the old one). Set `stremio_links = false` to allow Noctura only.
- S3 files are streamed through the server, so no S3 link ever reaches a client.

```sh
noctura-server addon-link alice
noctura-server addon-revoke alice
```

At home, the link on port 8787 works as it is. To use it away from home, put an
HTTPS reverse proxy in front of the add-on port, which only listens on
`127.0.0.1:8788` and serves nothing but the add-on. For example, with Caddy:

```
movies.example.com {
    reverse_proxy 127.0.0.1:8788
}
```

Never point a proxy at port 8787: that port trusts every local address.

## License

[GPL-3.0-or-later](LICENSE)
