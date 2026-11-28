// Textele paginii în română și engleză, plus două unelte pentru celelalte scripturi:
// `make` face un element, `show` pune un ecran în <main>. Titlurile vin din
// bibliotecă, deci se pun mereu ca text (textContent), niciodată ca HTML.

"use strict";

// Textele paginii; engleza pentru browserele care nu sunt în română.
const WORDS = {
  ro: {
    name: "Nume", password: "Parolă", enter: "Intră", wrong: "Nume sau parolă greșită.",
    logout: "Ieși", continue: "Continuă vizionarea", all: "Toate filmele",
    resume: "Continuă", open: "Deschide",
    empty: "Nu e niciun film încă. Pornește un film în Noctura pe calculator și apare aici.",
    back: "Înapoi", vlc: "Deschide în VLC", copy: "Copiază linkul", copied: "Copiat",
    cannot: "Browserul nu poate reda acest fișier (de exemplu MKV sau HEVC). Deschide-l în VLC.",
    failed: "Filmul nu poate porni acum.", seen: "Văzut", left: "min rămase",
    episode: "episod", episodes: "episoade", offline: "Serverul nu răspunde.",
    // Pagina „Adaugă” și motivele date de server (`no-folder` și celelalte).
    add: "Adaugă", addTitle: "Adaugă filme și seriale",
    dropHere: "Trage aici filmele sau un folder cu un sezon întreg.", choose: "Alege fișiere",
    skipped: "Am lăsat deoparte fișierele care nu sunt filme.", uploading: "Se încarcă…",
    uploadFailed: "Încărcarea nu a mers.", signedOut: "Ai ieșit din cont. Intră din nou.",
    notEditor: "Doar editorii și administratorii pot adăuga filme.",
    noMatch: "Nu l-am găsit în Cinemeta. Caută-l, sau publică-l cu numele fișierului.",
    plain: "Folosește numele fișierului",
    fromName: "Fără Cinemeta: titlul și anul vin din numele fișierului.",
    publish: "Publică", other: "Nu e ăsta? Caută altul", search: "Caută",
    searchHint: "Numele filmului sau al serialului", nothing: "N-am găsit nimic.",
    published: "Publicat. Apare în Stremio și în Noctura în câteva clipe.",
    "no-folder": "Serverul nu are un folder pentru filme (folder în noctura-server.toml).",
    "not-video": "Fișierul nu e un film.", exists: "Un film cu același nume e deja pe server.",
    "bad-title": "Titlul e gol. Caută filmul sau redenumește fișierul.",
    "bad-episode": "Nu știu ce episod e.", "not-finished": "Filmul nu s-a încărcat până la capăt.",
    "unknown-title": "Cinemeta nu mai știe de titlul ales.", cinemeta: "Cinemeta nu răspunde acum.",
    notDone: "Nu a mers. Încearcă din nou.",
    // Filmele serverului (own.js).
    own: "Pe acest server", remove: "Șterge",
    confirmRemove: "Ștergi definitiv fișierul de pe server? Nu se mai poate recupera.",
    "s3-read-only": "Subtitrările pentru fișierele din S3 nu se pot pune de aici deocamdată.",
    addSubtitle: "Subtitrare", subtitleLang: "În ce limbă e subtitrarea? (ro, en, fr…)",
    subtitleAdded: "Subtitrarea e pe server. Apare când pornești filmul.",
    "bad-lang": "Limba se scrie din 2–3 litere (ro, en…).", "not-subtitle": "Fișierul nu e o subtitrare SRT sau VTT.",
    // Pagina „Conturi” (admin.js) și motivele date de server.
    accounts: "Conturi", journal: "Jurnal", newPassword: "Parolă nouă", save: "Salvează",
    saved: "Salvat.", addAccount: "Adaugă cont", journalEmpty: "Nicio schimbare încă.",
    member: "Membru", editor: "Editor", administrator: "Administrator",
    confirmRemoveAccount: "Ștergi contul și istoricul lui? Nu se mai poate recupera.",
    self: "Nu-ți poți schimba singur rolul și nu te poți șterge.",
    "empty-name": "Scrie un nume pentru cont.", "long-name": "Numele e prea lung (cel mult 32 de caractere).",
    "bad-name": "Numele poate avea doar litere, cifre, spații, „-” și „_”.",
    "short-password": "Parola trebuie să aibă cel puțin 8 caractere.",
    taken: "Există deja un cont cu acest nume.", "bad-role": "Rol necunoscut.",
    // Invitațiile și linkurile pentru invitați (people.js, admin_invites.js).
    links: "Invitații și linkuri", invite: "Invitație", share: "Partajează", withdraw: "Retrage", until: "până la",
    inviteMade: "Trimite linkul acesta persoanei invitate. Merge o singură dată, timp de 7 zile.",
    shareMade: "Oricine are linkul poate vedea acest film, fără cont, 7 zile:",
    invited: "Ai fost invitat pe acest server Noctura ca", join: "Fă-mi contul",
    badInvite: "Linkul de invitație nu mai merge. Cere altul.", badShare: "Linkul nu mai merge.",
    "do-invite": "a făcut o invitație:", "do-join": "a intrat cu o invitație:", "do-share": "a partajat",
    "do-subtitle": "a pus o subtitrare la", "do-publish": "a publicat", "do-match": "a ales alt titlu", "do-delete": "a șters",
    "do-add-account": "a făcut contul", "do-role": "a schimbat rolul",
    "do-password": "a schimbat parola", "do-remove-account": "a șters contul",
  },
  en: {
    name: "Name", password: "Password", enter: "Sign in", wrong: "Wrong name or password.",
    logout: "Sign out", continue: "Continue watching", all: "All movies",
    resume: "Resume", open: "Open",
    empty: "No movies yet. Play a movie in Noctura on the computer and it shows up here.",
    back: "Back", vlc: "Open in VLC", copy: "Copy link", copied: "Copied",
    cannot: "This browser can't play this file (for example MKV or HEVC). Open it in VLC.",
    failed: "The movie can't start right now.", seen: "Watched", left: "min left",
    episode: "episode", episodes: "episodes", offline: "The server isn't answering.",
    add: "Add", addTitle: "Add movies and series",
    dropHere: "Drop movies here, or a folder with a whole season.", choose: "Choose files",
    skipped: "Files that aren't movies were left out.", uploading: "Uploading…",
    uploadFailed: "The upload didn't work.", signedOut: "You were signed out. Sign in again.",
    notEditor: "Only editors and administrators can add movies.",
    noMatch: "Not found in Cinemeta. Search for it, or publish it with the file name.",
    plain: "Use the file name",
    fromName: "Without Cinemeta: the title and year come from the file name.",
    publish: "Publish", other: "Not this one? Search for another", search: "Search",
    searchHint: "Name of the movie or series", nothing: "Nothing found.",
    published: "Published. It shows up in Stremio and Noctura in a moment.",
    "no-folder": "The server has no folder for movies (folder in noctura-server.toml).",
    "not-video": "This file isn't a movie.", exists: "A movie with the same name is already on the server.",
    "bad-title": "The title is empty. Search for the movie or rename the file.",
    "bad-episode": "I can't tell which episode this is.", "not-finished": "The movie didn't finish uploading.",
    "unknown-title": "Cinemeta no longer knows the chosen title.", cinemeta: "Cinemeta isn't answering right now.",
    notDone: "That didn't work. Try again.",
    own: "On this server", remove: "Delete",
    confirmRemove: "Delete this file from the server for good? It can't be recovered.",
    "s3-read-only": "Subtitles for files in S3 can't be added from here yet.",
    addSubtitle: "Subtitles", subtitleLang: "Which language are the subtitles in? (en, ro, fr…)",
    subtitleAdded: "The subtitles are on the server. They show up when you play the movie.",
    "bad-lang": "Write the language in 2–3 letters (en, ro…).", "not-subtitle": "This file isn't SRT or VTT subtitles.",
    accounts: "Accounts", journal: "Journal", newPassword: "New password", save: "Save",
    saved: "Saved.", addAccount: "Add account", journalEmpty: "No changes yet.",
    member: "Member", editor: "Editor", administrator: "Administrator",
    confirmRemoveAccount: "Delete this account and its history? It can't be recovered.",
    self: "You can't change your own role or delete yourself.",
    "empty-name": "Write a name for the account.", "long-name": "The name is too long (32 characters at most).",
    "bad-name": "The name can only have letters, digits, spaces, \"-\" and \"_\".",
    "short-password": "The password needs at least 8 characters.",
    taken: "There's already an account with this name.", "bad-role": "Unknown role.",
    links: "Invites and links", invite: "Invite", share: "Share", withdraw: "Withdraw", until: "until",
    inviteMade: "Send this link to the person you invite. It works once, for 7 days.",
    shareMade: "Anyone with this link can watch this movie, without an account, for 7 days:",
    invited: "You've been invited to this Noctura server as", join: "Make my account",
    badInvite: "This invite link no longer works. Ask for a new one.", badShare: "This link no longer works.",
    "do-invite": "made an invite:", "do-join": "joined with an invite:", "do-share": "shared",
    "do-subtitle": "added subtitles to", "do-publish": "published", "do-match": "picked another title", "do-delete": "deleted",
    "do-add-account": "made the account", "do-role": "changed the role",
    "do-password": "changed the password", "do-remove-account": "deleted the account",
  },
};
const LANG = navigator.language.toLowerCase().startsWith("ro") ? "ro" : "en";
const t = (key) => WORDS[LANG][key];

const screen = document.getElementById("screen");

// Un element cu atribute și copii; copiii text devin noduri text, nu HTML.
function make(tag, props = {}, children = []) {
  const element = document.createElement(tag);
  Object.assign(element, props);
  for (const child of children) {
    element.append(child);
  }
  return element;
}

function show(...children) {
  screen.replaceChildren(...children);
  window.scrollTo(0, 0);
}
