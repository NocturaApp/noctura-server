// Pagina serverului de acasă Noctura: la pornire, lista de filme sau login-ul.
// Fără biblioteci: fiecare ecran e într-un script mic (login.js, list.js, player.js).

"use strict";

// Lista de la server: titluri, fiecare cu fișierele (episoadele) lui. `films` vin
// din biblioteca aplicației (torrente), `own` sunt filmele serverului (own.js).
let films = [];
let own = [];
let role = "";
// Ce are voie contul pe lângă rol (descărcare, partajare); tot serverul decide.
let limits = {};
// Numele contului logat, ca albumele altora să arate al cui sunt.
let me = "";

// Doar o scurtătură: serverul verifică rolul la fiecare cerere care schimbă ceva.
const canEdit = () => role === "administrator" || role === "editor";

// La pornire: lista de filme, sau login-ul dacă nu ești logat.
async function start() {
  document.documentElement.lang = LANG;
  // Invitațiile și linkurile pentru invitați merg fără cont (people.js, album_link.js).
  const [, page, code] = location.pathname.split("/");
  const guest = { join: showJoin, watch: showWatch, album: showAlbumLink };
  if (guest[page]) {
    guest[page](code);
    return;
  }
  const logout = document.getElementById("logout");
  logout.textContent = t("logout");
  logout.onclick = async () => {
    await fetch("/api/logout", { method: "POST" });
    location.reload();
  };
  await loadFilms();
}

async function loadFilms() {
  let answer;
  try {
    answer = await fetch("/api/films");
  } catch {
    show(make("p", { className: "error", textContent: t("offline") }));
    return;
  }
  if (answer.status === 401) {
    // Un server fără niciun cont pornește cu asistentul (setup.js).
    const setup = await fetch("/api/setup").then((reply) => reply.json()).catch(() => ({}));
    setup.needed ? showSetup(setup) : showLogin();
    return;
  }
  const body = await answer.json();
  films = body.films;
  role = body.role;
  limits = body.limits || {};
  const shelf = await fetch("/api/shelf");
  own = shelf.ok ? await shelf.json() : [];
  const who = document.getElementById("who");
  who.textContent = body.user;
  me = body.user;
  who.dataset.initial = body.user.charAt(0).toUpperCase();
  document.getElementById("logout").hidden = false;
  const add = document.getElementById("add");
  add.textContent = t("add");
  add.onclick = showAdd;
  add.hidden = !canEdit();
  const photos = document.getElementById("photos");
  photos.textContent = t("photos");
  photos.onclick = showAlbums;
  photos.hidden = false;
  const accounts = document.getElementById("accounts");
  accounts.textContent = t("accounts");
  accounts.onclick = showAdmin;
  accounts.hidden = role !== "administrator";
  showList();
}

start();
