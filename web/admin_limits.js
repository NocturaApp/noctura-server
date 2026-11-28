// Bibliotecile și limitele conturilor, în pagina „Conturi”: o listă de
// biblioteci (de pildă „Copii”, „Filmele mele”) și, la fiecare cont, ce
// biblioteci vede, vârsta maximă, dacă poate partaja sau descărca și cota.
// Un cont fără nicio bibliotecă bifată vede titlurile care nu țin de nicio bibliotecă.

"use strict";

let libraries = [];

async function loadLibraries() {
  const answer = await fetch("/api/libraries");
  libraries = answer.ok ? await answer.json() : [];
}

function librariesPanel(note) {
  const rows = make("div", { className: "row" }, libraries.map((library) =>
    make("button", { className: "quiet", textContent: `${library.name} ✕`, onclick: () => removeLibrary(library, note) })));
  const name = make("input", { placeholder: t("libraryName"), autocomplete: "off" });
  const form = make("form", { className: "row" }, [name, make("button", { type: "submit", textContent: t("addLibrary") })]);
  form.onsubmit = async (event) => {
    event.preventDefault();
    const body = JSON.stringify({ name: name.value });
    const answer = await fetch("/api/libraries", { method: "POST", headers: { "Content-Type": "application/json" }, body });
    answer.ok ? await showAdmin() : (note.textContent = t(await reason(answer)));
  };
  return make("div", {}, [make("p", { className: "muted", textContent: t("librariesHelp") }), rows, form]);
}

async function removeLibrary(library, note) {
  if (!confirm(`${t("confirmRemoveLibrary")}\n${library.name}`)) {
    return;
  }
  const answer = await fetch(`/api/libraries/${library.id}`, { method: "DELETE" });
  answer.ok ? await showAdmin() : (note.textContent = t(await reason(answer)));
}

// Vârsta: fără limită sau una din treptele obișnuite pentru filme.
function ageChoice(age, none) {
  const steps = [["", t(none)], ...[7, 12, 15, 18].map((years) => [String(years), `${years}+`])];
  const select = make("select", {}, steps.map(([value, label]) => make("option", { value, textContent: label })));
  select.value = age == null ? "" : String(age);
  return select;
}

function libraryChoice(library) {
  const options = [["", t("noLibrary")], ...libraries.map((one) => [String(one.id), one.name])];
  const select = make("select", {}, options.map(([value, label]) => make("option", { value, textContent: label })));
  select.value = library == null ? "" : String(library);
  return select;
}

const numberOrNull = (value) => (value === "" ? null : Number(value));
