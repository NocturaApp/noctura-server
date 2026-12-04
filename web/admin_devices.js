// Dispozitivele Noctura legate de server (device_routes.rs), în pagina „Conturi”:
// un cod nou pentru încă unul și lista celor legate, fiecare cu „Scoate”.

"use strict";

function devicesPanel(note) {
  const code = make("p", { className: "code" });
  const rows = make("div", { className: "episodes" });
  const ask = make("button", { textContent: t("newDeviceCode"), onclick: () => showCode(code, note) });
  drawDevices(rows, note);
  return make("div", {}, [make("p", { textContent: t("devicesHelp") }), ask, code, rows]);
}

async function showCode(line, note) {
  const answer = await fetch("/api/devices/code", { method: "POST" });
  if (!answer.ok) {
    note.textContent = t(await reason(answer));
    return;
  }
  const made = await answer.json();
  const minutes = Math.round(made.expires_in / 60);
  line.textContent = `${made.code} · ${t("validFor")} ${minutes} min`;
}

async function drawDevices(rows, note) {
  const answer = await fetch("/api/devices");
  if (!answer.ok) {
    note.textContent = t(await reason(answer));
    return;
  }
  const devices = await answer.json();
  if (devices.length === 0) {
    rows.replaceChildren(make("p", { textContent: t("noDevices") }));
    return;
  }
  rows.replaceChildren(...devices.map((device) => deviceRow(device, rows, note)));
}

function deviceRow(device, rows, note) {
  const since = new Date(device.created_at * 1000).toLocaleDateString();
  const remove = make("button", { className: "quiet", textContent: t("removeDevice") });
  remove.onclick = async () => {
    await fetch(`/api/devices/${device.id}`, { method: "DELETE" });
    drawDevices(rows, note);
  };
  const name = make("span", { className: "who", textContent: `${device.name || "Noctura"} · ${since}` });
  return make("div", { className: "row" }, [name, remove]);
}

Object.assign(WORDS.ro, {
  devices: "Dispozitive Noctura", newDeviceCode: "Cod pentru un dispozitiv nou", validFor: "valabil",
  devicesHelp: "Scrie codul în Noctura, pe celălalt dispozitiv: Setări → Server acasă → Sincronizare. Dispozitivele legate văd toate profilurile.",
  noDevices: "Niciun dispozitiv legat încă.", removeDevice: "Scoate",
});
Object.assign(WORDS.en, {
  devices: "Noctura devices", newDeviceCode: "Code for a new device", validFor: "valid for",
  devicesHelp: "Type the code in Noctura on the other device: Settings → Home server → Sync. Linked devices see every profile.",
  noDevices: "No linked devices yet.", removeDevice: "Remove",
});
