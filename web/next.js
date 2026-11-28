// Ce urmează după un fișier (PLAN.md, secțiunea 9b): episodul următor la un serial
// și bucata următoare (CD2) la un film împărțit pornesc singure, după o
// numărătoare inversă. Partea următoare dintr-o colecție apare în „Continuă”.

"use strict";

const NEXT_IN_S = 10;
let nextTimer = null;

// Doar la seriale și la bucăți: două fișiere ale unui film (1080p și 4K) nu se urmează.
function following(film, file) {
  const next = film.files[film.files.indexOf(file) + 1];
  if (!next) {
    return null;
  }
  if (film.kind === "series") {
    return next;
  }
  return file.piece != null && next.piece === file.piece + 1 ? next : null;
}

function offerNext(film, file, place) {
  const next = following(film, file);
  if (!next) {
    return;
  }
  let left = NEXT_IN_S;
  const label = make("span");
  const go = () => {
    stopNext();
    play(film, next);
  };
  const cancel = make("button", { className: "quiet", textContent: t("notNow"), onclick: () => (stopNext(), place.replaceChildren()) });
  const tick = () => (label.textContent = `${t("upNext")}: ${episodeName(next)} · ${left} s`);
  tick();
  stopNext();
  nextTimer = setInterval(() => (--left <= 0 ? go() : tick()), 1000);
  place.replaceChildren(make("div", { className: "row next" }, [label, make("button", { textContent: t("playNow"), onclick: go }), cancel]));
}

function stopNext() {
  clearInterval(nextTimer);
  nextTimer = null;
}

// Pentru „Continuă”: după un episod văzut, următorul; după o parte văzută, următoarea.
function nextUp() {
  const found = [];
  for (const film of own) {
    const seen = film.files.filter((file) => file.finished).pop();
    const next = seen && following(film, seen);
    if (next && next.position === 0 && !next.finished) {
      found.push([film, next]);
    }
  }
  for (const [, titles] of collections()) {
    const seen = titles.filter((title) => title.files.some((file) => file.finished)).pop();
    const next = seen && titles[titles.indexOf(seen) + 1];
    if (next && next.files.every((file) => file.position === 0)) {
      found.push([next, next.files[0]]);
    }
  }
  return found;
}

// Colecțiile cu cel puțin două părți pe server, fiecare cu titlurile în ordine.
function collections() {
  const groups = new Map();
  for (const title of own) {
    if (title.collection) {
      groups.set(title.collection, [...(groups.get(title.collection) || []), title]);
    }
  }
  const found = [];
  for (const [name, titles] of groups) {
    if (titles.length > 1) {
      found.push([name, titles.sort((a, b) => a.part - b.part)]);
    }
  }
  return found;
}
