# Serverul Noctura într-o imagine mică: se compilează într-o imagine Rust, apoi
# rămâne doar programul, pe Debian slim, cu certificatele pentru HTTPS (Cinemeta,
# S3) și cu FFmpeg, al cărui `ffprobe` spune dacă un film merge în browser.
# Datele (conturi, bibliotecă, setări) stau în /data, cache-ul torrentelor în
# /cache; amândouă sunt volume, deci rămân la o imagine nouă.
FROM rust:1-bookworm AS build
WORKDIR /src
COPY . .
RUN cargo build --release --locked --bin noctura-server

FROM debian:bookworm-slim
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates ffmpeg \
    && rm -rf /var/lib/apt/lists/*
COPY --from=build /src/target/release/noctura-server /usr/local/bin/noctura-server
VOLUME ["/data", "/cache"]
EXPOSE 8787
# Opțiunile pot sta oriunde, deci `docker compose run --rm noctura users` merge.
ENTRYPOINT ["noctura-server", "--data", "/data", "--cache", "/cache"]
