// Cât ocupă serverul și cât loc mai e (admin_space.rs), în pagina „Conturi”.

"use strict";

function spacePanel() {
  const line = make("div", { className: "space" });
  fillSpace(line);
  return line;
}

async function fillSpace(line) {
  const answer = await fetch("/api/space");
  if (!answer.ok) {
    return;
  }
  const space = await answer.json();
  const gb = (bytes) => `${(bytes / 1e9).toFixed(1)} GB`;
  const parts = [`${t("filmsOnDisk")}: ${gb(space.disk_films)}`];
  if (space.s3_films > 0) {
    parts.push(`${t("filmsInS3")}: ${gb(space.s3_films)}`);
  }
  parts.push(`${t("photos")}: ${gb(space.photos)}`);
  if (space.free != null) {
    parts.push(`${t("freeSpace")}: ${gb(space.free)}`);
  }
  line.replaceChildren(...parts.map((part) => make("span", { textContent: part })));
}
