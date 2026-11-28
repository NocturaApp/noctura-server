// Pagina serverului de acasă Noctura: la pornire, lista de filme sau login-ul.
// Fără biblioteci: fiecare ecran e într-un script mic (login.js, list.js, player.js).

"use strict";

// Lista de la server: titluri, fiecare cu fișierele (episoadele) lui.
let films = [];

// La pornire: lista de filme, sau login-ul dacă nu ești logat.
async function start() {
  document.documentElement.lang = LANG;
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
    showLogin();
    return;
  }
  const body = await answer.json();
  films = body.films;
  document.getElementById("who").textContent = body.user;
  document.getElementById("logout").hidden = false;
  // Doar o scurtătură: serverul verifică rolul și la fiecare cerere din „Adaugă”.
  const add = document.getElementById("add");
  add.textContent = t("add");
  add.onclick = showAdd;
  add.hidden = !(body.role === "administrator" || body.role === "editor");
  showList();
}

start();
