// Sub un film: codecurile lui (din `ffprobe`, pe server) și ce nu va merge în
// browser. Fără `ffprobe` pe server nu apare nimic.

"use strict";

function codecLine(checked) {
  if (!checked || !checked.codecs) {
    return "";
  }
  const names = [checked.codecs.video, ...checked.codecs.audio].filter((name) => name).join(" · ");
  if (checked.problems.length === 0) {
    return make("div", { className: "note", textContent: `${names} · ${t("playsEverywhere")}` });
  }
  const why = checked.problems.map((problem) => t(problem)).join(" ");
  return make("div", { className: "warn", textContent: `⚠ ${names}: ${why}` });
}

// Pentru pagina unui titlu: întreabă serverul după ce s-a desenat pagina.
async function checkFile(file, place) {
  const answer = await fetch(`/api/media/${file.id}/check`);
  if (answer.ok) {
    place.replaceChildren(codecLine(await answer.json()));
  }
}
