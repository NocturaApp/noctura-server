// Formularul de login. Cheia de sesiune vine într-un cookie HttpOnly, pe care
// scriptul nu-l vede; după login cerem din nou lista de filme.

"use strict";

function showLogin() {
  const name = make("input", { placeholder: t("name"), autocomplete: "username", required: true });
  const password = make("input", {
    type: "password", placeholder: t("password"), autocomplete: "current-password", required: true,
  });
  const error = make("p", { className: "error" });
  const enter = make("button", { type: "submit", textContent: t("enter") });
  const form = make("form", { className: "login" }, [name, password, enter, error]);
  form.onsubmit = async (event) => {
    event.preventDefault();
    enter.disabled = true;
    const ok = await logIn(name.value, password.value);
    enter.disabled = false;
    if (ok) {
      await loadFilms();
    } else {
      error.textContent = t("wrong");
      password.value = "";
      password.focus();
    }
  };
  show(form);
  name.focus();
}

async function logIn(name, password) {
  const answer = await fetch("/api/login", {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify({ name, password }),
  });
  return answer.ok;
}
