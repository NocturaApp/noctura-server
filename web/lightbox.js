// Poza mare, peste pagină: varianta pentru ecran (nu originalul), cu data și
// camera din EXIF, săgeți (și tastele ← →) spre poza de alături și un link spre
// original. Esc sau un clic pe fundal o închide.

"use strict";

function lightbox(photos, index, src, remove) {
  const picture = make("img", { alt: "" });
  const caption = make("div", { className: "caption" });
  const original = make("a", { className: "button quiet", textContent: t("original"), target: "_blank" });
  const tools = [original];
  if (remove) {
    tools.push(make("button", { className: "quiet", textContent: t("remove"), onclick: () => { close(); remove(photos[index]); } }));
  }
  const prev = make("button", { className: "quiet arrow", textContent: "‹", onclick: () => go(-1) });
  const next = make("button", { className: "quiet arrow", textContent: "›", onclick: () => go(1) });
  const box = make("div", { className: "lightbox" }, [prev, picture, next, make("div", { className: "row" }, [caption, ...tools])]);
  const draw = () => {
    const photo = photos[index];
    picture.src = src(photo, "medium");
    original.href = src(photo, "full");
    caption.textContent = [photo.taken, photo.camera].filter((part) => part).join(" · ") || photo.name;
  };
  const go = (step) => {
    index = (index + step + photos.length) % photos.length;
    draw();
  };
  const keys = (event) => {
    const moves = { ArrowLeft: -1, ArrowRight: 1 };
    event.key === "Escape" ? close() : moves[event.key] && go(moves[event.key]);
  };
  const close = () => {
    box.remove();
    document.removeEventListener("keydown", keys);
  };
  box.onclick = (event) => event.target === box && close();
  document.addEventListener("keydown", keys);
  draw();
  document.body.append(box);
}
