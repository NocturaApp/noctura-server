// Textele paginii în română și engleză, plus două unelte pentru celelalte scripturi:
// `make` face un element, `show` pune un ecran în <main>. Titlurile vin din
// bibliotecă, deci se pun mereu ca text (textContent), niciodată ca HTML.

"use strict";

// Textele paginii; engleza pentru browserele care nu sunt în română.
const WORDS = {
  ro: {
    name: "Nume", password: "Parolă", enter: "Intră", wrong: "Nume sau parolă greșită.",
    logout: "Ieși", continue: "Continuă vizionarea", all: "Toate filmele",
    empty: "Nu e niciun film încă. Pornește un film în Noctura pe calculator și apare aici.",
    back: "Înapoi", vlc: "Deschide în VLC", copy: "Copiază linkul", copied: "Copiat",
    cannot: "Browserul nu poate reda acest fișier (de exemplu MKV sau HEVC). Deschide-l în VLC.",
    failed: "Filmul nu poate porni acum.", seen: "Văzut", left: "min rămase",
    episodes: "episoade", offline: "Serverul nu răspunde.",
  },
  en: {
    name: "Name", password: "Password", enter: "Sign in", wrong: "Wrong name or password.",
    logout: "Sign out", continue: "Continue watching", all: "All movies",
    empty: "No movies yet. Play a movie in Noctura on the computer and it shows up here.",
    back: "Back", vlc: "Open in VLC", copy: "Copy link", copied: "Copied",
    cannot: "This browser can't play this file (for example MKV or HEVC). Open it in VLC.",
    failed: "The movie can't start right now.", seen: "Watched", left: "min left",
    episodes: "episodes", offline: "The server isn't answering.",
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
