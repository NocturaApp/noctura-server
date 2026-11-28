// Pagina „Adaugă”, pentru editori și administratori: tragi filmele în pagină, ele
// urcă pe server câte o bucată de 8 MB (un film mare nu stă în memorie, iar după
// o rețea căzută se reia doar bucata), apoi fiecare arată ce a recunoscut
// serverul (add_preview.js). Abia „Publică” îl pune în catalog. Sub zonă se poate
// da și un magnet sau un link (add_fetch.js).

"use strict";

const PIECE = 8 * 1024 * 1024;

// Filmele urcă pe rând, ca primul să fie gata repede.
let waiting = Promise.resolve();

function showAdd() {
  const back = make("button", { className: "quiet", textContent: t("back"), onclick: showList });
  const picker = make("input", { type: "file", multiple: true, accept: "video/*", hidden: true });
  const choose = make("button", { textContent: t("choose"), onclick: () => picker.click() });
  const zone = make("div", { className: "drop" }, [make("p", { textContent: t("dropHere") }), choose]);
  const rows = make("div", { className: "uploads" });
  picker.onchange = () => addFiles(rows, [...picker.files].map((file) => [file, file.name]));
  zone.ondragover = (event) => {
    event.preventDefault();
    zone.classList.add("over");
  };
  zone.ondragleave = () => zone.classList.remove("over");
  zone.ondrop = async (event) => {
    event.preventDefault();
    zone.classList.remove("over");
    addFiles(rows, await droppedFiles(event.dataTransfer));
  };
  show(back, make("h2", { textContent: t("addTitle") }), zone, fetchForm(rows), picker, rows);
}

function addFiles(rows, found) {
  const videos = onlyVideos(found);
  if (videos.length < found.length) {
    rows.append(make("p", { className: "muted", textContent: t("skipped") }));
  }
  for (const [file, path] of videos) {
    const row = make("div", { className: "upload" });
    rows.append(row);
    waiting = waiting.then(() => uploadOne(row, file, path));
  }
}

async function uploadOne(row, file, path) {
  const bar = make("div", { className: "bar" }, [make("span")]);
  const note = make("div", { className: "note", textContent: t("uploading") });
  row.replaceChildren(make("div", { className: "about" }, [make("div", { className: "name", textContent: path }), bar, note]));
  try {
    const id = await startUpload(path, file.size);
    await sendPieces(id, file, (done) => {
      bar.firstChild.style.width = `${(100 * done) / file.size}%`;
    });
    await showPreview(row, id);
  } catch (error) {
    note.textContent = t(error.message) || t("uploadFailed");
    note.className = "error";
  }
}

async function startUpload(path, size) {
  const answer = await fetch("/api/uploads", {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify({ path, size }),
  });
  if (!answer.ok) {
    throw new Error(await reason(answer));
  }
  return (await answer.json()).id;
}
