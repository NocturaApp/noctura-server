// Formularul „Limite” al unui cont (admin_limits.js): bibliotecile bifate,
// vârsta, partajarea, descărcarea și cota în GB. Se deschide sub rândul
// contului, ca lista să rămână scurtă.

"use strict";

async function openLimits(account, place, note) {
  const answer = await fetch(`/api/accounts/${account.id}/limits`);
  if (!answer.ok) {
    note.textContent = t(await reason(answer));
    return;
  }
  place.replaceChildren(limitsForm(account, await answer.json(), note));
}

function limitsForm(account, now, note) {
  const ticks = libraries.map((library) => tick(library.name, now.libraries.includes(library.id), library.id));
  const age = ageChoice(now.max_age, "anyAge");
  const share = tick(t("canShare"), now.can_share);
  const download = tick(t("canDownload"), now.can_download);
  const quota = make("input", { type: "number", min: "0", step: "1", placeholder: t("noQuota"),
    value: now.quota_mb == null ? "" : String(Math.round(now.quota_mb / 1024)) });
  const used = make("span", { className: "muted", textContent: `${t("used")}: ${(now.used_mb / 1024).toFixed(1)} GB` });
  const form = make("form", { className: "limits" }, [
    make("div", { className: "row" }, ticks.length ? ticks : [make("span", { className: "muted", textContent: t("noLibraries") })]),
    make("div", { className: "row" }, [age, share, download]),
    make("div", { className: "row" }, [quota, make("span", { textContent: "GB" }), used]),
    make("button", { type: "submit", textContent: t("save") }),
  ]);
  form.onsubmit = (event) => {
    event.preventDefault();
    const gb = numberOrNull(quota.value);
    saveLimits(account, {
      libraries: ticks.filter((one) => one.box.checked).map((one) => one.value),
      max_age: numberOrNull(age.value),
      can_share: share.box.checked,
      can_download: download.box.checked,
      quota_mb: gb == null ? null : gb * 1024,
    }, note);
  };
  return form;
}

function tick(label, checked, value) {
  const box = make("input", { type: "checkbox", checked });
  const line = make("label", { className: "tick" }, [box, label]);
  return Object.assign(line, { box, value });
}

async function saveLimits(account, limits, note) {
  const answer = await fetch(`/api/accounts/${account.id}/limits`, {
    method: "PUT", headers: { "Content-Type": "application/json" }, body: JSON.stringify(limits),
  });
  note.textContent = answer.ok ? t("saved") : t(await reason(answer));
}
