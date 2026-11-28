// Playerul: un <video> care citește filmul de la server, cu salt oriunde (HTTP
// Range). Pornește de unde ai rămas și salvează poziția la 10 secunde, la pauză
// și la închiderea paginii, în istoricul contului tău. Filmele serverului (own.js)
// au un `id` în loc de torrent, deci poziția lor merge la `/api/shelf/progress`,
// iar subtitrările lor vin din subtitles.js. La final, next.js propune ce urmează.

"use strict";

const SAVE_EVERY_MS = 10000;
let saving = null;

function play(film, file) {
  const address = file.hash ? `/stream/${file.hash}/${file.index}` : `/api/media/${file.id}`;
  const video = make("video", { src: address, controls: true, autoplay: true, playsInline: true });
  const error = make("p", { className: "error" });
  const back = make("button", { className: "quiet", textContent: t("back"), onclick: () => leave(video) });
  const vlc = make("div", { className: "row" }, [vlcButton(address)]);
  const next = make("div");
  if (!file.hash) {
    addTracks(video, file);
  }
  const title = film.files.length > 1 ? `${film.name} · ${episodeName(file)}` : film.name;
  video.addEventListener("loadedmetadata", () => {
    if (file.position > 0 && !file.finished) {
      video.currentTime = file.position;
    }
  });
  video.addEventListener("error", () => (error.textContent = t("cannot")));
  video.addEventListener("pause", () => save(file, video));
  video.addEventListener("ended", () => offerNext(film, file, next));
  window.onpagehide = () => save(file, video);
  clearInterval(saving);
  saving = setInterval(() => save(file, video), SAVE_EVERY_MS);
  show(back, make("h2", { textContent: title }), video, error, next, vlc);
}

// Ține minte poziția și în lista din pagină, ca „Continuă” să fie la zi fără reîncărcare.
function save(file, video) {
  if (!(video.duration > 0) || video.currentTime <= 0) {
    return;
  }
  file.position = video.currentTime;
  file.duration = video.duration;
  file.finished = video.currentTime >= video.duration * 0.9;
  const where = file.hash ? { hash: file.hash, index: file.index } : { id: file.id };
  const body = JSON.stringify({ ...where, position: video.currentTime, duration: video.duration });
  // `keepalive`: cererea pleacă și când pagina tocmai se închide.
  fetch(file.hash ? "/api/progress" : "/api/shelf/progress", {
    method: "POST", keepalive: true, headers: { "Content-Type": "application/json" }, body,
  });
}

function leave(video) {
  stopNext();
  video.pause();
  clearInterval(saving);
  window.onpagehide = null;
  video.removeAttribute("src");
  video.load();
  showList();
}
