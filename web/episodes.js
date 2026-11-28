// Episoadele unui serial (sau fișierele unui titlu cu mai multe părți), în ordine.

"use strict";

function showEpisodes(film) {
  const back = make("button", { className: "quiet", textContent: t("back"), onclick: showList });
  const list = film.files.map((file) =>
    make("button", { className: "quiet play", onclick: () => play(film, file) }, [episodeLine(file)]),
  );
  show(back, make("h2", { textContent: film.name }), make("div", { className: "episodes" }, list));
}

// „S1 E4”, „Cap. 4” sau numele fișierului, ca în aplicație.
function episodeName(file) {
  if (file.season != null && file.episode != null) {
    return `S${file.season} E${file.episode}`;
  }
  if (file.episode != null) {
    return `${LANG === "ro" ? "Cap." : "Ch."} ${file.episode}`;
  }
  return file.name;
}

function episodeLine(file) {
  const state = minutesLeft(file);
  return state ? `${episodeName(file)} · ${state}` : episodeName(file);
}

// „Văzut”, „12 min rămase” sau nimic, dacă fișierul n-a fost pornit.
function minutesLeft(file) {
  if (file.finished) {
    return t("seen");
  }
  if (file.position > 0 && file.duration > 0) {
    return `${Math.ceil((file.duration - file.position) / 60)} ${t("left")}`;
  }
  return "";
}
