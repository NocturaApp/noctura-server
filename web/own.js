// Filmele și serialele serverului (din folder sau S3). Pagina unui titlu arată
// fișierele lui; editorii pot alege alt titlu din Cinemeta („Nu e ăsta?”) și pot
// șterge un fișier, îi pot pune o subtitrare (subtitles.js) sau îl pot da
// cuiva fără cont, printr-un link (people.js), și îl pot pune într-o bibliotecă
// (title_rule.js). Cine are voie îl poate descărca. Serverul verifică oricum, la fiecare cerere.

"use strict";

function ownCard(title) {
  const count = title.files.length;
  const note = title.kind === "series" ? `${count} ${t(count === 1 ? "episode" : "episodes")}` : title.year || "";
  return card(title, title.name, String(note), null, () => showTitle(title));
}

function showTitle(title) {
  const back = make("button", { className: "quiet", textContent: t("back"), onclick: showList });
  const poster = title.poster ? make("img", { src: title.poster, alt: "" }) : make("div", { className: "blank" });
  const note = make("p", { className: "muted" });
  const files = make("div", { className: "episodes" }, title.files.map((file) => fileRow(title, file, note)));
  const about = make("div", { className: "about" }, [
    make("h2", { textContent: title.year ? `${title.name} (${title.year})` : title.name }),
    files,
    note,
  ]);
  if (canEdit()) {
    const search = make("div");
    const other = make("button", { className: "quiet", textContent: t("other") });
    other.onclick = () => searchOther(search, { kind: title.kind, title: title.name }, (meta) => rematch(title, meta, note), false);
    about.append(make("div", { className: "row" }, [other]), search, renameForm(title, note));
    loadLibraries().then(() => about.insertBefore(ruleForm(title, note), note));
  }
  show(back, withBackdrop(make("div", { className: "upload title" }, [poster, about]), title.poster));
}

function fileRow(title, file, note) {
  const size = file.size >= 1e9 ? `${(file.size / 1e9).toFixed(1)} GB` : `${Math.ceil(file.size / 1e6)} MB`;
  const label = [episodeName(file), size, minutesLeft(file)].filter((part) => part).join(" · ");
  const playButton = make("button", { className: "quiet play", onclick: () => play(title, file) }, [label]);
  const download = make("a", { className: "button quiet", href: `/api/media/${file.id}?download=1`, textContent: t("download") });
  const mine = [playButton, ...(limits.can_download ? [download] : []), ...torrentLinks(file)];
  if (!canEdit()) {
    return make("div", { className: "row" }, mine);
  }
  const remove = make("button", { className: "quiet", textContent: t("remove"), onclick: () => removeFile(title, file, note) });
  const share = make("button", { className: "quiet", textContent: t("share"), onclick: () => shareFile(file, note) });
  const codecs = make("div");
  checkFile(file, codecs);
  const row = make("div", { className: "row" }, [...mine, subtitleButton(file, note), ...(limits.can_share ? [share] : []), remove]);
  return make("div", { className: "file" }, [row, codecs]);
}

// Doar filmele pe care serverul le seed-ează au magnet (`[seed]` în setări).
function torrentLinks(file) {
  if (!file.magnet) {
    return [];
  }
  const magnet = make("a", { className: "button quiet", href: file.magnet, title: t("seedHelp"), textContent: "Magnet" });
  const torrent = make("a", { className: "button quiet", href: `/api/media/${file.id}/torrent`, title: t("seedHelp"), textContent: ".torrent" });
  return [magnet, torrent];
}

async function rematch(title, meta, note) {
  const address = `/api/titles/${title.kind}/${encodeURIComponent(title.id)}/match`;
  const answer = await fetch(address, {
    method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify({ imdb_id: meta.id }),
  });
  if (!answer.ok) {
    note.textContent = t(await reason(answer));
    return;
  }
  const found = await answer.json();
  Object.assign(title, { id: found.id, name: found.name, poster: found.poster, year: parseInt(found.releaseInfo) || null });
  showTitle(title);
}

// Un link de o săptămână pentru cineva fără cont; se retrage din „Conturi”.
async function shareFile(file, note) {
  const body = JSON.stringify({ id: file.id, days: 7 });
  const answer = await fetch("/api/shares", { method: "POST", headers: { "Content-Type": "application/json" }, body });
  if (!answer.ok) {
    note.textContent = t(await reason(answer));
    return;
  }
  const made = await answer.json();
  note.replaceChildren(t("shareMade"), linkToGive(`/watch/${made.code}`));
}

async function removeFile(title, file, note) {
  if (!confirm(`${t("confirmRemove")}\n${file.name}`)) {
    return;
  }
  const answer = await fetch(`/api/media/${file.id}`, { method: "DELETE" });
  if (!answer.ok) {
    note.textContent = t(await reason(answer));
    return;
  }
  title.files = title.files.filter((other) => other !== file);
  own = own.filter((other) => other.files.length > 0);
  title.files.length > 0 ? showTitle(title) : showList();
}
