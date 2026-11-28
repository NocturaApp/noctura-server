// Partea „Unde stau filmele?” din asistentul de la prima pornire (setup.js):
// un folder de pe server, un bucket S3 sau „mai târziu”. `chosen()` dă ce
// trimitem serverului.

"use strict";

function placeChoice() {
  const kinds = ["folder", "s3", "later"];
  const choice = make("select", {}, kinds.map((kind) => make("option", { value: kind, textContent: t(`place-${kind}`) })));
  const folder = make("input", { placeholder: "/srv/noctura/filme", autocomplete: "off" });
  const s3 = {};
  const fields = ["endpoint", "region", "bucket", "prefix", "access_key", "secret_key"];
  for (const field of fields) {
    s3[field] = make("input", { placeholder: t(`s3-${field}`), autocomplete: "off", type: field === "secret_key" ? "password" : "text" });
  }
  const s3Box = make("div", { className: "setup-s3" }, fields.map((field) => s3[field]));
  const redraw = () => {
    folder.hidden = choice.value !== "folder";
    s3Box.hidden = choice.value !== "s3";
  };
  choice.onchange = redraw;
  redraw();
  const box = make("div", { className: "setup-place" }, [make("label", { textContent: t("wherePlace") }), choice, folder, s3Box]);
  box.chosen = () => {
    if (choice.value === "folder") {
      return { folder: folder.value };
    }
    if (choice.value === "s3") {
      const values = {};
      fields.forEach((field) => (values[field] = s3[field].value.trim()));
      return { s3: values };
    }
    return {};
  };
  return box;
}
