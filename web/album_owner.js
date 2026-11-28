// Uneltele proprietarului unui album (album.js): cu ce conturi îl împarte, linkuri
// pentru oameni fără cont (cu zile și parolă opțională) și ștergerea albumului.
// Stau strânse sub „Împarte”, ca pozele să rămână în față.

"use strict";

function ownerTools(album, shared, links, note) {
  const people = make("div", { className: "row" });
  fetch("/api/people").then((answer) => answer.json()).then((list) => {
    const ticks = list.map((person) => tick(person.name, shared.includes(person.id), person.id));
    ticks.forEach((one) => (one.box.onchange = () => savePeople(album.id, ticks, note)));
    people.replaceChildren(...(ticks.length ? ticks : [make("span", { className: "muted", textContent: t("noPeople") })]));
  });
  const made = make("div");
  const list = make("div", { className: "episodes" }, links.map((link) => linkRow(album.id, link, note)));
  const remove = make("button", { className: "quiet", textContent: t("removeAlbum"), onclick: () => removeAlbum(album, note) });
  return make("details", { className: "panel tools" }, [
    make("summary", { textContent: t("shareAlbum") }),
    make("h3", { textContent: t("sharedWith") }), people,
    make("h3", { textContent: t("albumLinks") }), albumLinkForm(album.id, made, note), made, list,
    make("div", { className: "row" }, [remove]),
  ]);
}

async function savePeople(id, ticks, note) {
  const people = ticks.filter((one) => one.box.checked).map((one) => one.value);
  const answer = await fetch(`/api/albums/${id}/people`, {
    method: "PUT", headers: { "Content-Type": "application/json" }, body: JSON.stringify({ people }),
  });
  note.textContent = answer.ok ? t("saved") : t(await reason(answer));
}

function albumLinkForm(id, made, note) {
  const days = make("select", {}, [1, 7, 30].map((n) => make("option", { value: String(n), textContent: `${n} ${t(n === 1 ? "oneDay" : "manyDays")}` })));
  days.value = "7";
  const password = make("input", { type: "password", placeholder: t("linkPassword"), autocomplete: "new-password" });
  const form = make("form", { className: "row" }, [days, password, make("button", { type: "submit", textContent: t("makeLink") })]);
  form.onsubmit = async (event) => {
    event.preventDefault();
    const body = JSON.stringify({ days: Number(days.value), password: password.value });
    const answer = await fetch(`/api/albums/${id}/links`, { method: "POST", headers: { "Content-Type": "application/json" }, body });
    if (!answer.ok) {
      note.textContent = t(await reason(answer));
      return;
    }
    made.replaceChildren(linkToGive(`/album/${(await answer.json()).code}`));
  };
  return form;
}

function linkRow(id, link, note) {
  const what = `${t("until")} ${link.expires}${link.password ? ` · ${t("withPassword")}` : ""}`;
  const remove = make("button", { className: "quiet", textContent: t("withdraw") });
  remove.onclick = async () => {
    const answer = await fetch(`/api/albums/${id}/links/${link.id}`, { method: "DELETE" });
    answer.ok ? showAlbum(id) : (note.textContent = t(await reason(answer)));
  };
  return make("div", { className: "row" }, [make("span", { textContent: what }), remove]);
}

async function removeAlbum(album, note) {
  if (!confirm(`${t("confirmRemoveAlbum")}\n${album.name}`)) {
    return;
  }
  const answer = await fetch(`/api/albums/${album.id}`, { method: "DELETE" });
  answer.ok ? showAlbums() : (note.textContent = t(await reason(answer)));
}
