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
  libraries: "Biblioteci", libraryName: "Numele bibliotecii", addLibrary: "Fă biblioteca",
  librariesHelp: "Pune titlurile în biblioteci și alege, la fiecare cont, ce biblioteci vede. Un titlu fără bibliotecă îl văd toți.",
  confirmRemoveLibrary: "Ștergi biblioteca? Titlurile ei rămân, fără bibliotecă.",
  "library-taken": "Există deja o bibliotecă cu numele ăsta.", "bad-library": "Biblioteca nu mai există.",
  "bad-age": "Vârsta trebuie să fie între 0 și 18.",
  limits: "Limite", anyAge: "Orice vârstă", unrated: "Fără vârstă", canShare: "poate partaja",
  canDownload: "poate descărca", noQuota: "fără cotă", used: "Folosit", noLibraries: "Nicio bibliotecă încă.",
  library: "Biblioteca", noLibrary: "Fără bibliotecă", download: "Descarcă",
  quota: "Contul și-a umplut cota de spațiu.", "no-share": "Contul nu are voie să partajeze.",
  "no-download": "Contul nu are voie să descarce.",
  "do-library": "a făcut biblioteca", "do-remove-library": "a șters biblioteca",
  "do-limits": "a schimbat limitele lui", "do-rule": "a pus biblioteca și vârsta pentru",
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
  libraries: "Libraries", libraryName: "Library name", addLibrary: "Make the library",
  librariesHelp: "Put titles into libraries and choose, for each account, which libraries it sees. Everyone sees a title with no library.",
  confirmRemoveLibrary: "Remove the library? Its titles stay, with no library.",
  "library-taken": "There's already a library with that name.", "bad-library": "That library no longer exists.",
  "bad-age": "The age must be between 0 and 18.",
  limits: "Limits", anyAge: "Any age", unrated: "No age", canShare: "can share",
  canDownload: "can download", noQuota: "no quota", used: "Used", noLibraries: "No libraries yet.",
  library: "Library", noLibrary: "No library", download: "Download",
  quota: "The account has used up its space quota.", "no-share": "The account isn't allowed to share.",
  "no-download": "The account isn't allowed to download.",
  "do-library": "made the library", "do-remove-library": "removed the library",
  "do-limits": "changed the limits of", "do-rule": "set the library and age for",
});
