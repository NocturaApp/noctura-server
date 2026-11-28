// Lista de filme: întâi „Continuă vizionarea” (fișierele începute și nevăzute
// până la capăt), apoi filmele serverului (own.js), apoi toate titlurile din
// aplicație, apoi colecțiile (next.js). Un serial deschide lista episoadelor.

"use strict";

function showList() {
  const parts = [];
  const started = startedFiles();
  const top = hero(started);
  if (top) {
    parts.push(top);
  }
  if (started.length > 0) {
    parts.push(make("h2", { textContent: t("continue") }));
    parts.push(make("div", { className: "grid" }, started.map(([film, file]) => fileCard(film, file))));
  }
  if (own.length > 0) {
    parts.push(make("h2", { textContent: t("own") }));
    parts.push(make("div", { className: "grid" }, own.map(ownCard)));
  }
  for (const [name, titles] of collections()) {
    parts.push(make("h2", { textContent: `${t("collection")}: ${name}` }));
    parts.push(make("div", { className: "grid" }, titles.map(ownCard)));
  }
  // Cu filme pe server, o listă goală din aplicație nu mai e o veste.
  if (films.length > 0 || own.length === 0) {
    parts.push(make("h2", { textContent: t("all") }));
  }
  if (films.length === 0 && own.length === 0) {
    parts.push(make("p", { className: "muted", textContent: t("empty") }));
  }
  parts.push(make("div", { className: "grid" }, films.map(filmCard)));
  show(...parts);
}

// Din aplicație și de pe server, la un loc.
function startedFiles() {
  const found = [];
  for (const film of [...films, ...own]) {
    for (const file of film.files) {
      if (file.position > 0 && !file.finished) {
        found.push([film, file]);
      }
    }
  }
  return [...found, ...nextUp()];
}

function filmCard(film) {
  const note = film.files.length > 1 ? `${film.files.length} ${t("episodes")}` : "";
  const open = () => (film.files.length > 1 ? showEpisodes(film) : play(film, film.files[0]));
  return card(film, film.name, note, film.files.length === 1 ? film.files[0] : null, open);
}

function fileCard(film, file) {
  const note = film.files.length > 1 ? episodeLine(file) : minutesLeft(file);
  return card(film, film.name, note, file, () => play(film, file));
}

function card(film, name, note, file, open) {
  const picture = film.poster
    ? make("img", { src: film.poster, alt: "", loading: "lazy" })
    : make("div", { className: "blank" });
  const children = [picture];
  if (file && file.duration > 0) {
    const bar = make("div", { className: "bar" }, [make("span")]);
    bar.firstChild.style.width = `${Math.min(100, (100 * file.position) / file.duration)}%`;
    children.push(bar);
  }
  children.push(make("div", { className: "name", textContent: name }));
  children.push(make("div", { className: "note", textContent: note }));
  return make("button", { className: "card", onclick: open }, children);
}
