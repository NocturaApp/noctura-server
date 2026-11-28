// Formularele paginii „Conturi”: un cont nou, o parolă nouă (într-un câmp ascuns,
// nu într-o fereastră care o arată) și jurnalul, cel mai nou rând primul.

"use strict";

function newAccountForm(note) {
  const name = make("input", { placeholder: t("name"), autocomplete: "off" });
  const password = make("input", { type: "password", placeholder: t("password"), autocomplete: "new-password" });
  const role = roleChoice("member");
  const go = make("button", { type: "submit", textContent: t("addAccount") });
  const form = make("form", { className: "row" }, [name, password, role, go]);
  form.onsubmit = async (event) => {
    event.preventDefault();
    const body = JSON.stringify({ name: name.value, password: password.value, role: role.value });
    const answer = await fetch("/api/accounts", { method: "POST", headers: { "Content-Type": "application/json" }, body });
    if (!answer.ok) {
      note.textContent = t(await reason(answer));
      return;
    }
    await showAdmin();
  };
  return form;
}

function passwordForm(account, note) {
  const password = make("input", { type: "password", placeholder: t("newPassword"), autocomplete: "new-password" });
  const save = make("button", { type: "submit", textContent: t("save") });
  const form = make("form", { className: "row" }, [password, save]);
  form.onsubmit = (event) => {
    event.preventDefault();
    changeAccount(account, { password: password.value }, note);
  };
  setTimeout(() => password.focus());
  return form;
}

async function drawJournal(lines) {
  const answer = await fetch("/api/journal");
  const list = answer.ok ? await answer.json() : [];
  if (list.length === 0) {
    lines.replaceChildren(make("p", { className: "muted", textContent: t("journalEmpty") }));
    return;
  }
  const said = (action) => t(`do-${action}`) || action;
  lines.replaceChildren(...list.map((line) =>
    make("div", { textContent: `${line.at} · ${line.account} ${said(line.action)}: ${line.what}` })));
}
