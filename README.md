<p align="center"><img src="docs/social.png" width="640" alt="Noctura Server"></p>

Noctura Server brings your [Noctura](https://github.com/NocturaApp/noctura) library to every
browser at home: phone, TV or another laptop. Each person signs in with their own account
and keeps their own history. It only answers inside your home network.

It runs inside the Noctura app (Settings → Home server) or on its own, on a computer that
stays on.

## Run it on its own

Download the program for your system from the
[latest release](https://github.com/NocturaApp/noctura-server/releases/latest): Linux
(x64, or ARM like a Raspberry Pi), macOS (Apple silicon) or Windows. Unpack it and start it:

```sh
tar -xzf noctura-server-linux-x64.tar.gz
cd noctura-server-linux-x64
./noctura-server add-user alice     # asks for a password; the first account is the administrator
./noctura-server add-user bob --role editor
./noctura-server --port 8787
```

On Windows it's `noctura-server.exe`. The Mac program isn't signed, so macOS blocks
it the first time; run `xattr -d com.apple.quarantine noctura-server` once. On Linux
it needs OpenSSL 3 (Debian 12, Ubuntu 22.04 or newer). To build it from source
instead, use `cargo run --release --` in place of `./noctura-server`.

Then open `http://<this computer's address>:8787` on another device.

A server with no accounts yet opens with a short setup in the browser instead
(skip `add-user`): make the administrator account and, if the settings file doesn't
say so already, choose where the movies live (a folder, which is created if
missing, or an S3 bucket, tried before it's saved). The choice goes into
`server/noctura-server.toml` and is read at the next start. Once the first account
exists, the setup is gone for good.

Options: `--data DIR`, `--cache DIR`, and `--vpn INTERFACE [--kill-switch]` or
`--proxy socks5://…` to keep the torrent traffic private. Other commands:
`set-role NAME ROLE`, `set-password NAME`, `remove-user NAME`, `users`, and
`journal` (who published, rematched or deleted what, and when).

Administrators also get an **Accounts** page in the browser: add accounts, change
roles, set a new password, delete accounts, and read the journal. An administrator
can't change their own role or delete themselves, so the server always keeps one.

Each account has one of three roles: **administrator**, **editor** (adds movies
and series) or **member** (watches). The server checks the role on every request.

### With Docker (Linux)

```sh
mkdir -p data/server movies
echo 'folder = "/movies"' > data/server/noctura-server.toml
docker compose up -d --build
docker compose run --rm noctura add-user alice
```

`compose.yaml` uses host networking on purpose: the server then sees each client's
real address, so the web page (port 8787) still answers only inside the home
network, and the add-on stays on `127.0.0.1:8788` for an HTTPS reverse proxy.
With published ports Docker makes every request look local, so don't use `ports:`.
To only try it on a Mac or Windows (Docker Desktop has no host networking by
default), publish the page on the laptop alone: `-p 127.0.0.1:8787:8787`.
The torrent engine also opens its own port for peers. `./data` keeps accounts,
settings and the library, `./cache` the torrent downloads, `./movies` your files.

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

### Adding movies from the browser

Editors and administrators get an **Add** button on the home page. Drop movies, or
a folder with a whole season, onto the page. They upload in 8 MB pieces into
`folder`, then each one shows what the server recognised (title, year, `S01E04`,
poster). "Not this one?" searches Cinemeta again, and nothing reaches the catalog
before **Publish**, which files it as `Title (Year)/Title (Year).mkv` or
`Show/Season 01/Show S01E04.mkv`. Uploads left unfinished are deleted after two days.

Instead of files, you can paste a magnet, a `.torrent` link or a direct link to a
video. The server fetches it into the same upload folder (from a torrent it takes the
largest video), shows the progress, then the same preview and **Publish**. A season
pack (a torrent with several `S01E04`-style episodes) brings every episode, one at a
time, each with its own row and preview. It won't fetch links that lead into the
home network.

If `ffprobe` (part of [FFmpeg](https://ffmpeg.org)) is installed, the preview and a
title's page also show the codecs and warn about what a browser can't play: HEVC
video, AC3 or DTS sound, or an MKV that Safari and iPhones won't open. VLC plays them
all. The Docker image includes FFmpeg.

The server's own movies and series show up for every account under **On this
server** on the home page, and play in the browser (or in VLC), resuming where each
account stopped (**Continue watching**). On a title's page,
editors can pick another Cinemeta title ("Not this one?"), fix the name and year by
hand (**Rename**), or delete a file, from the folder or from the bucket.

When an episode ends, the player offers the next one, with a 10-second countdown;
**Continue watching** also shows the next episode once you finish one. Films split
into pieces (`CD1`, `CD2`, `disc 2`) play the next piece the same way. Films whose
names say they are parts (`Kill Bill: Vol. 2`, `Dune: Part Two`) are grouped into one
row per collection on the home page, in order.

Administrators see on the **Accounts** page how much space the films take on disk and
in the bucket, the photos, and what is still free on the disk.

A server with a bucket and no `folder` publishes into the bucket: the upload waits
in `server/uploads` in the data folder, then goes up in 64 MB parts (multipart), so
large movies work too. With both, uploads go to the folder.

Subtitles next to a video, named after it (`Movie (2010).ro.srt`,
`Movie (2010).en.vtt`), play in the browser and reach Stremio with the stream.
Old SRT files in Windows-1250 (common for Romanian) are read correctly. Editors can
add one from a title's page with **Subtitles**; a new one replaces the old one in
the same language.

### Invites and guest links

Nobody signs up on their own. An administrator makes an invite link on the
**Accounts** page, with the role already chosen; the person opens it, picks a name
and a password, and is signed in. A link works once, for 7 days, and can be
withdrawn before that.

Editors can **Share** a single movie or episode with someone who has no account:
the `/watch/…` link plays only that file (with its subtitles) for 7 days, until it
is withdrawn on the **Accounts** page. Like the rest of the web page, both links
answer only inside the home network for now.

### Libraries and limits

An administrator can make **Libraries** (say "Kids" or "Dan's movies") on the
**Accounts** page, and editors put a title into one, with an age (7+, 12+, 15+,
18+), from the title's page. The rule belongs to the title's top folder, so a
whole series moves at once. Everyone sees a title with no library; a library's
titles are seen only by the accounts it was given to (and by administrators).
Stremio's public add-on, with no account, sees only titles with no library.

Each account also has **Limits**: an age limit (titles with no age are hidden from
it, since nobody checked them), whether it may **Share** or **Download** files, and
a space quota for what it uploads or fetches.

## Photos

Every account, members too, can make photo **albums** under **Photos** and upload
JPEG, PNG, WebP, GIF, TIFF or BMP files (up to 80 MB each, within the account's
quota). The server keeps the original and makes a thumbnail and a screen-sized copy
once, turned the right way up; the date and the camera come from the photo's EXIF,
and the album is sorted by date. Photos live in `server/photos` in the data folder.

An album is private: only its owner sees it, administrators included, until the
owner shares it with other accounts or makes a link for people without an account
(1, 7 or 30 days, with an optional password; it can be withdrawn). Photos stay in
Noctura's web page: Stremio has no photo gallery.

## Seeding on BitTorrent

Off by default. When you turn it on, the server shares every film **from the folder**
that is in no library on the public BitTorrent network. Anyone with the magnet link
can download it, and other peers see the server's IP address. Only turn it on for
films you have the right to share.

```toml
[seed]
enabled = true
port = 51413                      # open this port in your router; no UPnP
trackers = ["udp://tracker.opentrackr.org:1337/announce"]   # the default
```

- The DHT is always on. The Noctura app only uses the DHT through a VPN, so the
  torrents also name a public tracker by default; `trackers = []` leaves only the
  DHT.
- The server makes a `.torrent` for each film once (it reads the whole file) and
  keeps it in `server/torrents/`. A film that changes on disk gets a new torrent.
- A film is seeded only when the file on disk is whole. If the file doesn't match
  its torrent, the server drops it rather than download pieces over your file.
- The title page shows **Magnet** and **.torrent** links for seeded films, and
  Stremio gets a second stream for them (`infoHash`, with the trackers and DHT), so
  it can also download from other peers.
- With `[addon] public_url = "https://…"`, torrents and magnets also carry a web
  seed (BEP 19): `https://…/addon/seed/{id}/{name}`, so a client can download from
  the server over HTTPS even with no peers. The Noctura app uses it as well.
- Films in S3 are seeded only with `s3_cache_gb = 50` (or any size) under `[seed]`.
  A torrent needs the whole file, so the server brings films from the bucket into
  `server/s3-cache/`, one at a time, as long as they fit, then seeds them and plays
  them from there. Films that leave the catalog leave the cache too. To make room
  after lowering the limit, delete the folder; the server fills it again.
- The setting is read at startup, so restart the server after you change it.

## License

[GPL-3.0-or-later](LICENSE)
