// Un album: miniaturile, în ordinea în care s-au făcut pozele; un clic deschide
// poza mare (lightbox.js). Proprietarul adaugă poze și împarte albumul
// (album_owner.js). Pozele mari se cer abia când le deschizi.

"use strict";

async function showAlbum(id) {
  const answer = await fetch(`/api/albums/${id}`);
  if (!answer.ok) {
    show(make("p", { className: "error", textContent: t(await reason(answer)) }));
    return;
  }
  const { album, mine, photos, people, links } = await answer.json();
  const back = make("button", { className: "quiet", textContent: t("back"), onclick: showAlbums });
  const note = make("p", { className: "error" });
  const src = (photo, size) => `/api/photos/${photo.id}/${size}`;
  const grid = photoGrid(photos, src, mine ? (photo) => removePhoto(photo, id, note) : null);
  const parts = [back, make("h2", { textContent: album.name })];
  if (mine) {
    parts.push(uploadPhotos(id, note), ownerTools(album, people, links, note));
  }
  show(...parts, note, grid);
}

// Grila e aceeași și pentru linkurile fără cont (album_link.js), cu alt `src`.
function photoGrid(photos, src, remove) {
  if (photos.length === 0) {
    return make("p", { className: "muted", textContent: t("noPhotos") });
  }
  return make("div", { className: "photos" }, photos.map((photo, index) => {
    const picture = make("img", { src: src(photo, "thumb"), alt: photo.name, loading: "lazy" });
    const open = make("button", { className: "photo", onclick: () => lightbox(photos, index, src, remove) }, [picture]);
    return open;
  }));
}

function uploadPhotos(id, note) {
  const input = make("input", { type: "file", accept: "image/*", multiple: true, hidden: true });
  const pick = make("button", { textContent: t("addPhotos"), onclick: () => input.click() });
  input.onchange = async () => {
    const files = [...input.files];
    for (const [index, file] of files.entries()) {
      note.textContent = `${t("uploading")} ${index + 1} / ${files.length}`;
      const answer = await fetch(`/api/albums/${id}/photos?name=${encodeURIComponent(file.name)}`, { method: "POST", body: file });
      if (!answer.ok) {
        note.textContent = `${file.name}: ${t(await reason(answer))}`;
        return;
      }
    }
    showAlbum(id);
  };
  return make("div", { className: "row" }, [pick, input]);
}

async function removePhoto(photo, id, note) {
  if (!confirm(`${t("confirmRemovePhoto")}\n${photo.name}`)) {
    return;
  }
  const answer = await fetch(`/api/photos/${photo.id}`, { method: "DELETE" });
  answer.ok ? showAlbum(id) : (note.textContent = t(await reason(answer)));
}
