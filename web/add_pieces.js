// Filmul trimis bucată cu bucată. `file.slice` nu citește filmul în memorie.
// O bucată căzută se mai încearcă de trei ori, de unde spune serverul că a rămas.

"use strict";

async function sendPieces(id, file, progress) {
  let at = 0;
  let tries = 0;
  while (at < file.size) {
    let answer = null;
    try {
      answer = await fetch(`/api/uploads/${id}?offset=${at}`, { method: "PUT", body: file.slice(at, at + PIECE) });
    } catch {
      // Rețeaua a căzut; încercăm din nou mai jos.
    }
    // 409: serverul are mai puțin decât credeam și spune de unde reluăm.
    if (answer && (answer.ok || answer.status === 409)) {
      at = (await answer.json()).received;
      tries = 0;
      progress(at);
      continue;
    }
    tries += 1;
    if (tries > 3) {
      throw new Error(answer ? await reason(answer) : "offline");
    }
    await new Promise((done) => setTimeout(done, 1000 * tries));
  }
}

// Serverul spune de ce nu merge într-un cuvânt („no-folder”), tradus în words.js.
async function reason(answer) {
  if (answer.status === 401) {
    return "signedOut";
  }
  if (answer.status === 403) {
    return "notEditor";
  }
  const text = await answer.text();
  return WORDS[LANG][text] ? text : "uploadFailed";
}
