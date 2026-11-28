// Subtitrările filmelor serverului: playerul pune câte un <track> pentru fiecare
// fișier .srt sau .vtt de lângă film (serverul le dă ca WebVTT) și o pornește pe
// cea în limba paginii. Un editor poate pune una nouă de pe calculator.

"use strict";

async function addTracks(video, file) {
  const answer = await fetch(`/api/media/${file.id}/subtitles`);
  if (!answer.ok) {
    return;
  }
  const list = await answer.json();
  for (const subtitle of list) {
    const track = make("track", { kind: "subtitles", src: subtitle.url, srclang: subtitle.lang, label: subtitle.lang });
    // Doar una pornită; restul se aleg din meniul playerului.
    track.default = subtitle.lang === LANG && !video.querySelector("track[default]");
    video.append(track);
  }
}

function subtitleButton(file, note) {
  const input = make("input", { type: "file", accept: ".srt,.vtt", hidden: true });
  input.onchange = () => input.files[0] && sendSubtitle(file, input.files[0], note);
  const button = make("button", { className: "quiet", textContent: t("addSubtitle"), onclick: () => input.click() });
  return make("span", {}, [button, input]);
}

// Limba vine din numele fișierului („Film.ro.srt”); altfel o întrebăm.
async function sendSubtitle(file, chosen, note) {
  const parts = chosen.name.toLowerCase().split(".");
  const guess = parts.length > 2 ? parts[parts.length - 2] : "";
  const lang = /^[a-z]{2,3}$/.test(guess) ? guess : prompt(t("subtitleLang"), LANG);
  if (!lang) {
    return;
  }
  const address = `/api/media/${file.id}/subtitles?lang=${encodeURIComponent(lang.trim().toLowerCase())}`;
  const answer = await fetch(address, { method: "POST", body: chosen });
  note.textContent = answer.ok ? t("subtitleAdded") : t(await reason(answer));
}
