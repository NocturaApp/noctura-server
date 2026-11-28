// Ce a recunoscut serverul în filmul încărcat: posterul, titlul, anul și, la
// seriale, sezonul și episodul. „Nu e ăsta?” caută în Cinemeta (add_search.js);
// „Publică” îl pune în catalog. Titlurile vin de pe Internet, deci doar ca text.

"use strict";

async function showPreview(row, id) {
  const answer = await fetch(`/api/uploads/${id}`);
  if (!answer.ok) {
    throw new Error(await reason(answer));
  }
  const info = await answer.json();
  drawPreview(row, id, info, info.found);
}

// `chosen` e titlul din Cinemeta; fără el rămân titlul și anul din numele fișierului.
function drawPreview(row, id, info, chosen) {
  const poster = chosen && chosen.poster ? make("img", { src: chosen.poster, alt: "" }) : make("div", { className: "blank" });
  const note = make("p", { className: "muted", textContent: chosen ? "" : t(info.title ? "fromName" : "noMatch") });
  const publishButton = make("button", { textContent: t("publish") });
  const other = make("button", { className: "quiet", textContent: t("other") });
  const search = make("div");
  publishButton.onclick = () => publishOne(row, id, info, chosen, note);
  other.onclick = () => searchOther(search, info, (meta) => drawPreview(row, id, info, meta));
  const about = make("div", { className: "about" }, [
    make("div", { className: "name", textContent: titleLine(info, chosen) }),
    make("div", { className: "note", textContent: info.path }),
    codecLine(info),
    note,
    make("div", { className: "row" }, [publishButton, other]),
    search,
  ]);
  row.replaceChildren(poster, about);
  row.className = "upload ready";
}

// „Sintel (2010)” sau „The Office (2005–2013) · S02E10”.
function titleLine(info, chosen) {
  const name = chosen ? chosen.name : info.title || info.path;
  const year = chosen ? chosen.releaseInfo : info.year;
  const pad = (number) => String(number).padStart(2, "0");
  const episode = info.kind === "series" ? ` · S${pad(info.season)}E${pad(info.episode)}` : "";
  return `${name}${year ? ` (${year})` : ""}${episode}`;
}

async function publishOne(row, id, info, chosen, note) {
  const body = {
    kind: info.kind, imdb_id: chosen ? chosen.id : null, title: info.title,
    year: info.year, season: info.season, episode: info.episode,
  };
  const answer = await fetch(`/api/uploads/${id}/publish`, {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify(body),
  });
  if (!answer.ok) {
    note.textContent = t(await reason(answer));
    note.className = "error";
    return;
  }
  const done = make("div", { className: "about" }, [
    make("div", { className: "name", textContent: titleLine(info, chosen) }),
    make("div", { className: "note", textContent: t("published") }),
  ]);
  row.replaceChildren(row.firstChild, done);
}
