// Textele paginilor adăugate mai târziu (codecuri, magnet, biblioteci, prima
// pornire, poze), puse peste cele din words.js, ca words.js să rămână scurt.

"use strict";

Object.assign(WORDS.ro, {
  "codec-video": "Imaginea nu merge în browser (merge în VLC).",
  "codec-audio": "Sunetul nu merge în browser (merge în VLC).",
  container: "Safari și iPhone nu deschid acest fel de fișier.",
  playsEverywhere: "merge în orice browser",
  magnetOrLink: "Sau lipește un magnet, un link .torrent ori un link spre un film",
  bring: "Adu-l", looking: "Caut…", bringing: "Serverul îl aduce…",
  fetchFailed: "Descărcarea s-a oprit.", "bad-source": "Asta nu e un magnet sau un link.",
  "no-torrent": "Torrentul nu s-a putut deschide.", "no-link": "Linkul nu răspunde.",
  "no-size": "Linkul nu spune cât de mare e filmul.",
  "home-link": "Serverul nu aduce linkuri din rețeaua din casă.",
});

Object.assign(WORDS.en, {
  "codec-video": "The picture won't play in a browser (VLC plays it).",
  "codec-audio": "The sound won't play in a browser (VLC plays it).",
  container: "Safari and iPhone can't open this kind of file.",
  playsEverywhere: "plays in any browser",
  magnetOrLink: "Or paste a magnet, a .torrent link or a link to a movie",
  bring: "Fetch it", looking: "Looking…", bringing: "The server is fetching it…",
  fetchFailed: "The download stopped.", "bad-source": "That's not a magnet or a link.",
  "no-torrent": "The torrent couldn't be opened.", "no-link": "The link doesn't answer.",
  "no-size": "The link doesn't say how big the movie is.",
  "home-link": "The server doesn't fetch links from the home network.",
});
