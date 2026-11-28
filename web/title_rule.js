// Pe pagina unui titlu, pentru editori: în ce bibliotecă stă și de la ce vârstă
// e (admin_limits.js). Regula ține de folderul titlului, deci prinde tot serialul.

"use strict";

function ruleForm(title, note) {
  const library = libraryChoice(title.library);
  const age = ageChoice(title.age, "unrated");
  const save = async () => {
    const rule = { library: numberOrNull(library.value), age: numberOrNull(age.value) };
    const answer = await fetch(`/api/media/${title.files[0].id}/rule`, {
      method: "PUT", headers: { "Content-Type": "application/json" }, body: JSON.stringify(rule),
    });
    if (!answer.ok) {
      note.textContent = t(await reason(answer));
      return;
    }
    Object.assign(title, rule);
    note.textContent = t("saved");
  };
  library.onchange = save;
  age.onchange = save;
  return make("div", { className: "row" }, [make("span", { className: "muted", textContent: t("library") }), library, age]);
}
