// Un album primit printr-un link, fără cont (`/album/{cod}`). Dacă linkul are
// parolă, o cerem întâi; serverul dă apoi pozele și o cheie de o zi, cu care se
// cer miniaturile și pozele mari.

"use strict";

async function showAlbumLink(code, password = "") {
  const answer = await fetch(`/api/album-link/${code}`, {
    method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify({ password }),
  });
  if (answer.status === 401) {
    showLinkPassword(code, password !== "");
    return;
  }
  if (!answer.ok) {
    show(make("p", { className: "error", textContent: t("linkGone") }));
    return;
  }
  const { key, name, photos } = await answer.json();
  const src = (photo, size) => `/api/album-link/photo/${photo.id}/${size}?k=${key}`;
  show(make("h2", { textContent: name }), photoGrid(photos, src, null));
}

function showLinkPassword(code, wrong) {
  const password = make("input", { type: "password", placeholder: t("password"), required: true });
  const error = make("p", { className: "error", textContent: wrong ? t("wrongLinkPassword") : "" });
  const form = make("form", { className: "login" }, [
    make("p", { textContent: t("albumNeedsPassword") }), password, make("button", { type: "submit", textContent: t("open") }), error,
  ]);
  form.onsubmit = (event) => {
    event.preventDefault();
    showAlbumLink(code, password.value);
  };
  show(form);
  password.focus();
}
