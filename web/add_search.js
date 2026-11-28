// „Nu e ăsta? Caută altul”: o căutare în Cinemeta, prin server, cu posterele
// rezultatelor. Un clic pe unul îl alege (pentru previzualizare sau, în own.js,
// pentru un titlu deja publicat, unde „numele fișierului” nu are sens).

"use strict";

function searchOther(place, info, pick, withPlain = true) {
  const box = make("input", { placeholder: t("searchHint"), value: info.title });
  const results = make("div", { className: "grid small" });
  const go = make("button", { type: "submit", textContent: t("search") });
  // Când Cinemeta nu are filmul: titlul și anul rămân cele din numele fișierului.
  const plain = make("button", { type: "button", className: "quiet", textContent: t("plain"), onclick: () => pick(null) });
  const form = make("form", { className: "row" }, withPlain ? [box, go, plain] : [box, go]);
  form.onsubmit = async (event) => {
    event.preventDefault();
    const query = new URLSearchParams({ kind: info.kind, q: box.value });
    const answer = await fetch(`/api/search?${query}`);
    const metas = answer.ok ? await answer.json() : [];
    results.replaceChildren(...metas.map((meta) => resultCard(meta, pick)));
    if (metas.length === 0) {
      results.append(make("p", { className: "muted", textContent: t(answer.ok ? "nothing" : "cinemeta") }));
    }
  };
  place.replaceChildren(form, results);
  box.focus();
}

function resultCard(meta, pick) {
  const picture = meta.poster
    ? make("img", { src: meta.poster, alt: "", loading: "lazy" })
    : make("div", { className: "blank" });
  return make("button", { type: "button", className: "card", onclick: () => pick(meta) }, [
    picture,
    make("div", { className: "name", textContent: meta.name }),
    make("div", { className: "note", textContent: meta.releaseInfo }),
  ]);
}
