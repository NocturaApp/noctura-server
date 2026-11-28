// Pagina „Poze”: albumele contului (ale lui și cele împărțite cu el), fiecare cu
// prima poză drept copertă, și un album nou. Pozele unui album sunt în album.js.

"use strict";

async function showAlbums() {
  const back = make("button", { className: "quiet", textContent: t("back"), onclick: showList });
  const note = make("p", { className: "error" });
  const grid = make("div", { className: "grid albums" });
  show(back, make("h2", { textContent: t("photos") }), newAlbumForm(note), note, grid);
  const answer = await fetch("/api/albums");
  if (!answer.ok) {
    note.textContent = t(await reason(answer));
    return;
  }
  const list = await answer.json();
  if (list.length === 0) {
    grid.replaceWith(make("p", { className: "muted", textContent: t("noAlbums") }));
    return;
  }
  grid.replaceChildren(...list.map(albumCard));
}

function albumCard(album) {
  const cover = album.cover ? { poster: `/api/photos/${album.cover}/thumb` } : {};
  const count = `${album.count} ${t(album.count === 1 ? "photo" : "photosMany")}`;
  const note = album.owner === me ? count : `${count} · ${album.owner}`;
  return card(cover, album.name, note, null, () => showAlbum(album.id));
}

function newAlbumForm(note) {
  const name = make("input", { placeholder: t("albumName"), autocomplete: "off", required: true });
  const form = make("form", { className: "row" }, [name, make("button", { type: "submit", textContent: t("newAlbum") })]);
  form.onsubmit = async (event) => {
    event.preventDefault();
    const answer = await fetch("/api/albums", {
      method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify({ name: name.value }),
    });
    if (!answer.ok) {
      note.textContent = t(await reason(answer));
      return;
    }
    showAlbum((await answer.json()).id);
  };
  return form;
}
