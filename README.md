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

## License

[GPL-3.0-or-later](LICENSE)
