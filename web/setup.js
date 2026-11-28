// Asistentul de la prima pornire, cât timp serverul n-are niciun cont: contul de
// administrator și, dacă serverul nu știe încă, unde stau filmele (un folder sau
// un bucket S3). Folderul și S3 se pot alege și mai târziu, în noctura-server.toml.

"use strict";

function showSetup(info) {
  const name = make("input", { placeholder: t("name"), autocomplete: "username", required: true });
  const password = make("input", { type: "password", placeholder: t("password"), autocomplete: "new-password", required: true });
  const again = make("input", { type: "password", placeholder: t("passwordAgain"), autocomplete: "new-password", required: true });
  const place = info.has_media ? null : placeChoice();
  const error = make("p", { className: "error" });
  const go = make("button", { type: "submit", textContent: t("setUp") });
  const form = make("form", { className: "login setup" }, [
    make("h2", { textContent: t("welcome") }), make("p", { className: "muted", textContent: t("setupHelp") }),
    name, password, again, ...(place ? [place] : []), go, error,
  ]);
  form.onsubmit = async (event) => {
    event.preventDefault();
    if (password.value !== again.value) {
      error.textContent = t("passwordsDiffer");
      return;
    }
    go.disabled = true;
    error.textContent = place ? t("checking") : "";
    const body = { name: name.value, password: password.value, ...(place ? place.chosen() : {}) };
    const answer = await fetch("/api/setup", { method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify(body) });
    go.disabled = false;
    if (!answer.ok) {
      error.textContent = t(await reason(answer));
      return;
    }
    const made = await answer.json();
    made.restart ? showRestart() : await loadFilms();
  };
  show(form);
  name.focus();
}

// Serverul citește folderul și S3 doar la pornire; contul merge de acum.
function showRestart() {
  const next = make("button", { textContent: t("continue"), onclick: loadFilms });
  show(make("div", { className: "login setup" }, [make("h2", { textContent: t("setUpDone") }),
    make("p", { textContent: t("restartToRead") }), next]));
}
