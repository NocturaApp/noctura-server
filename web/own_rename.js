// Numele și anul unui titlu, scrise de mână de un editor (own_rename.rs), pentru
// ce nu știe Cinemeta: un film de familie, un concert, o înregistrare veche.

"use strict";

function renameForm(title, note) {
  const name = make("input", { value: title.name, required: true, maxLength: 200 });
  const year = make("input", { type: "number", min: 1880, max: 2100, value: title.year || "", placeholder: t("year") });
  const save = make("button", { type: "submit", className: "quiet", textContent: t("rename") });
  const form = make("form", { className: "row rename" }, [name, year, save]);
  form.onsubmit = async (event) => {
    event.preventDefault();
    const address = `/api/titles/${title.kind}/${encodeURIComponent(title.id)}/name`;
    const body = JSON.stringify({ name: name.value.trim(), year: year.value ? Number(year.value) : null });
    const answer = await fetch(address, { method: "POST", headers: { "Content-Type": "application/json" }, body });
    if (!answer.ok) {
      note.textContent = t(await reason(answer));
      return;
    }
    // Catalogul se citește din nou pe server; până atunci arătăm noul nume aici.
    title.name = name.value.trim();
    title.year = year.value ? Number(year.value) : null;
    note.textContent = t("renamed");
  };
  return form;
}
