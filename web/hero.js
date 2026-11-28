// Banda mare din capul listei: filmul început cel mai recent (sau, dacă nu e
// niciunul, primul film al serverului), cu posterul încețoșat ca fundal și un
// buton „Pornește”. E doar o scurtătură: același film e și în grila de dedesubt.

"use strict";

function hero(started) {
  let film = null;
  let file = null;
  let kicker = "continue";
  if (started.length > 0) {
    [film, file] = started[0];
  } else if (own.length > 0) {
    film = own[0];
    kicker = "own";
  } else {
    return null;
  }
  const open = file ? () => play(film, file) : () => showTitle(film);
  const about = [make("div", { className: "kicker", textContent: t(kicker) }), make("h1", { textContent: film.name })];
  if (file && file.duration > 0) {
    const bar = make("div", { className: "bar" }, [make("span")]);
    bar.firstChild.style.width = `${Math.min(100, (100 * file.position) / file.duration)}%`;
    about.push(make("p", { className: "muted", textContent: episodeLine(file) }), bar);
  }
  about.push(make("button", { textContent: t(file ? "resume" : "open"), onclick: open }));
  const parts = film.poster ? [make("img", { src: film.poster, alt: "" })] : [];
  parts.push(make("div", {}, about));
  return withBackdrop(make("section", { className: "hero" }, parts), film.poster);
}

// Posterul ca fundal, printr-o variabilă CSS (`--backdrop`, citită în shelf.css).
function withBackdrop(element, poster) {
  if (poster) {
    element.style.setProperty("--backdrop", `url(${JSON.stringify(poster)})`);
  }
  return element;
}
