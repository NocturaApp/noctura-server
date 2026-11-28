// Invitațiile și linkurile pentru invitați, în pagina „Conturi”: o invitație nouă
// cu rolul ales (linkul se vede o singură dată), cele încă bune și retragerea lor.

"use strict";

function inviteForm(place, note) {
  const role = roleChoice("member");
  const go = make("button", { type: "submit", textContent: t("invite") });
  const form = make("form", { className: "row" }, [role, go]);
  form.onsubmit = async (event) => {
    event.preventDefault();
    const body = JSON.stringify({ role: role.value });
    const answer = await fetch("/api/invites", { method: "POST", headers: { "Content-Type": "application/json" }, body });
    if (!answer.ok) {
      note.textContent = t(await reason(answer));
      return;
    }
    const made = await answer.json();
    place.replaceChildren(make("p", { className: "muted", textContent: t("inviteMade") }), linkToGive(`/join/${made.code}`));
    await drawLinks(document.getElementById("links"), note);
  };
  return form;
}

// Invitațiile și linkurile încă bune, fiecare cu „Retrage”.
async function drawLinks(rows, note) {
  const [invites, shares] = await Promise.all([fetch("/api/invites"), fetch("/api/shares")]);
  const rowsOf = async (answer, kind, label) => {
    const list = answer.ok ? await answer.json() : [];
    return list.map((item) => {
      const text = `${label(item)} · ${item.made_by} · ${t("until")} ${item.expires}`;
      const remove = make("button", { className: "quiet", textContent: t("withdraw") });
      remove.onclick = async () => {
        const gone = await fetch(`/api/${kind}/${item.id}`, { method: "DELETE" });
        gone.ok ? drawLinks(rows, note) : (note.textContent = t(await reason(gone)));
      };
      return make("div", { className: "row" }, [make("span", { textContent: text }), remove]);
    });
  };
  const inviteRows = await rowsOf(invites, "invites", (item) => `${t("invite")}: ${t(item.role)}`);
  const shareRows = await rowsOf(shares, "shares", (item) => `${t("share")}: ${item.name}`);
  rows.replaceChildren(...inviteRows, ...shareRows);
}
