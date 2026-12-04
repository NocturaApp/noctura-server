// Pagina „Conturi”, doar pentru administratori: fiecare cont cu rolul lui, o
// parolă nouă, ștergerea, un cont nou (admin_forms.js), invitațiile și linkurile
// pentru invitați (admin_invites.js), bibliotecile și limitele (admin_limits.js)
// jurnalul schimbărilor, spațiul folosit (admin_space.js) și dispozitivele
// Noctura legate cu cod (admin_devices.js).
// Serverul verifică rolul la fiecare cerere; butonul din antet e doar o scurtătură.

"use strict";

const ROLES = ["member", "editor", "administrator"];

async function showAdmin() {
  const back = make("button", { className: "quiet", textContent: t("back"), onclick: showList });
  const note = make("p", { className: "error" });
  const rows = make("div", { className: "episodes" });
  const lines = make("div", { className: "journal" });
  const made = make("div");
  const links = make("div", { className: "episodes", id: "links" });
  const panel = (title, ...inside) => make("section", { className: "panel" }, [make("h2", { textContent: t(title) }), ...inside]);
  await loadLibraries();
  show(back, panel("space", spacePanel()), panel("accounts", rows, newAccountForm(note), note), panel("libraries", librariesPanel(note)), panel("devices", devicesPanel(note)),
    panel("links", inviteForm(made, note), made, links), panel("journal", lines));
  await drawAccounts(rows, note);
  await drawLinks(links, note);
  await drawJournal(lines);
}

async function drawAccounts(rows, note) {
  const answer = await fetch("/api/accounts");
  if (!answer.ok) {
    note.textContent = t(await reason(answer));
    return;
  }
  const list = await answer.json();
  rows.replaceChildren(...list.map((account) => accountRow(account, note)));
}

function accountRow(account, note) {
  const choice = roleChoice(account.role);
  choice.onchange = () => changeAccount(account, { role: choice.value }, note);
  const password = make("button", { className: "quiet", textContent: t("newPassword") });
  password.onclick = () => password.replaceWith(passwordForm(account, note));
  const remove = make("button", { className: "quiet", textContent: t("remove"), onclick: () => removeAccount(account, note) });
  const place = make("div");
  const limits = make("button", { className: "quiet", textContent: t("limits"), onclick: () => openLimits(account, place, note) });
  const row = make("div", { className: "row" }, [make("span", { className: "who", textContent: account.name }), choice, password, limits, remove]);
  return make("div", { className: "file" }, [row, place]);
}

function roleChoice(role) {
  const select = make("select", {}, ROLES.map((name) => make("option", { value: name, textContent: t(name) })));
  select.value = role;
  return select;
}

// Un refuz (de pildă „self”) redesenează pagina, ca rolul afișat să fie cel adevărat.
async function changeAccount(account, change, note) {
  const answer = await fetch(`/api/accounts/${account.id}`, {
    method: "PATCH", headers: { "Content-Type": "application/json" }, body: JSON.stringify(change),
  });
  if (!answer.ok) {
    const why = t(await reason(answer));
    await showAdmin();
    screen.querySelector(".error").textContent = why;
    return;
  }
  note.textContent = t("saved");
}

async function removeAccount(account, note) {
  if (!confirm(`${t("confirmRemoveAccount")}\n${account.name}`)) {
    return;
  }
  const answer = await fetch(`/api/accounts/${account.id}`, { method: "DELETE" });
  if (!answer.ok) {
    note.textContent = t(await reason(answer));
    return;
  }
  await showAdmin();
}
