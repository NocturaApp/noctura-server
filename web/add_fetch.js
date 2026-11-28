// Un magnet, un link .torrent sau un link direct spre un film, în loc de fișiere
// trase în pagină: serverul îl aduce singur (fetch_start.rs). Rândul arată cât a
// sosit, apoi aceeași previzualizare ca la o încărcare (add_preview.js).

"use strict";

const ASK_EVERY_MS = 2000;

function fetchForm(rows) {
  const source = make("input", { placeholder: t("magnetOrLink"), required: true });
  const go = make("button", { type: "submit", textContent: t("bring") });
  const form = make("form", { className: "row fetch" }, [source, go]);
  form.onsubmit = (event) => {
    event.preventDefault();
    const row = make("div", { className: "upload" });
    rows.prepend(row);
    fetchOne(row, source.value.trim());
    source.value = "";
  };
  return form;
}

async function fetchOne(row, source) {
  const name = make("div", { className: "name", textContent: source });
  const bar = make("div", { className: "bar" }, [make("span")]);
  const note = make("div", { className: "note", textContent: t("looking") });
  row.replaceChildren(make("div", { className: "about" }, [name, bar, note]));
  try {
    const answer = await fetch("/api/uploads/fetch", {
      method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify({ source }),
    });
    if (!answer.ok) {
      throw new Error(await reason(answer));
    }
    const { uploads } = await answer.json();
    // Un pachet de sezon vine ca mai multe încărcări, câte una pe episod (fetch_pack.rs).
    let last = row;
    const rest = uploads.slice(1).map((started) => {
      const other = make("div", { className: "upload" });
      last.after(other);
      last = other;
      return bringOne(other, started);
    });
    await Promise.all([bringOne(row, uploads[0]), ...rest]);
  } catch (error) {
    bar.remove();
    note.textContent = t(error.message) || t("fetchFailed");
    note.className = "error";
  }
}

// Un singur film: bara lui, apoi previzualizarea. Erorile rămân pe rândul lui.
async function bringOne(row, started) {
  const name = make("div", { className: "name", textContent: started.path });
  const bar = make("div", { className: "bar" }, [make("span")]);
  const note = make("div", { className: "note", textContent: t("bringing") });
  row.replaceChildren(make("div", { className: "about" }, [name, bar, note]));
  try {
    await waitForFile(started.id, (received, size) => {
      bar.firstChild.style.width = `${(100 * received) / size}%`;
    });
    await showPreview(row, started.id);
  } catch (error) {
    bar.remove();
    note.textContent = t(error.message) || t("fetchFailed");
    note.className = "error";
  }
}

// Întreabă din două în două secunde până a sosit tot filmul.
async function waitForFile(id, onProgress) {
  for (;;) {
    const answer = await fetch(`/api/uploads/${id}/progress`);
    if (!answer.ok) {
      throw new Error(await reason(answer));
    }
    const state = await answer.json();
    if (state.failed) {
      throw new Error("fetchFailed");
    }
    onProgress(state.received, state.size);
    if (state.received >= state.size) {
      return;
    }
    await new Promise((done) => setTimeout(done, ASK_EVERY_MS));
  }
}
