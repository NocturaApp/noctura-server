// Oamenii fără cont: pagina de înscriere dintr-o invitație (`/join/{cod}`) și
// pagina unui invitat cu un link spre un film (`/watch/{cod}`). Amândouă merg
// fără login; codul din adresă e singura cheie, verificată de server.

"use strict";

async function showJoin(code) {
  const answer = await fetch(`/api/join/${code}`);
  if (!answer.ok) {
    show(make("p", { className: "error", textContent: t("badInvite") }));
    return;
  }
  const { role } = await answer.json();
  const name = make("input", { placeholder: t("name"), autocomplete: "username", required: true });
  const password = make("input", { type: "password", placeholder: t("password"), autocomplete: "new-password", required: true });
  const error = make("p", { className: "error" });
  const go = make("button", { type: "submit", textContent: t("join") });
  const form = make("form", { className: "login" }, [make("p", { textContent: `${t("invited")} ${t(role)}.` }), name, password, go, error]);
  form.onsubmit = async (event) => {
    event.preventDefault();
    const body = JSON.stringify({ name: name.value, password: password.value });
    const made = await fetch(`/api/join/${code}`, { method: "POST", headers: { "Content-Type": "application/json" }, body });
    if (made.ok) {
      location.replace("/");
      return;
    }
    error.textContent = made.status === 404 ? t("badInvite") : t(await reason(made));
  };
  show(form);
  name.focus();
}

async function showWatch(code) {
  const answer = await fetch(`/api/watch/${code}`);
  if (!answer.ok) {
    show(make("p", { className: "error", textContent: t("badShare") }));
    return;
  }
  const shared = await answer.json();
  const video = make("video", { src: `/api/watch/${code}/video`, controls: true, autoplay: true, playsInline: true });
  for (const subtitle of shared.subtitles) {
    const track = make("track", { kind: "subtitles", src: subtitle.url, srclang: subtitle.lang, label: subtitle.lang });
    track.default = subtitle.lang === LANG && !video.querySelector("track[default]");
    video.append(track);
  }
  const error = make("p", { className: "error" });
  video.addEventListener("error", () => (error.textContent = t("cannot")));
  show(make("h2", { textContent: shared.name }), video, error);
}

// Un link de dat mai departe, cu buton de copiere (ca la VLC, vlc.js).
function linkToGive(path) {
  const link = `${location.origin}${path}`;
  const text = make("span", { className: "link", textContent: link });
  const copy = make("button", { className: "quiet", textContent: t("copy") });
  copy.onclick = async () => {
    await copyText(text, link);
    copy.textContent = t("copied");
  };
  return make("div", { className: "row" }, [copy, text]);
}
