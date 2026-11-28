// Ce trage omul în pagina „Adaugă”: fișiere sau foldere întregi (un sezon). Din
// foldere luăm toate fișierele, cu calea lor („Show/Season 1/S01E02.mkv”),
// fiindcă și numele folderului ajută serverul să ghicească titlul.

"use strict";

// Perechi [fișier, cale]. Elementele trase se citesc înainte de primul `await`:
// după aceea browserul nu le mai dă.
async function droppedFiles(transfer) {
  const entries = [];
  for (const item of transfer.items) {
    const entry = item.webkitGetAsEntry ? item.webkitGetAsEntry() : null;
    if (entry) {
      entries.push(entry);
    }
  }
  const found = [];
  if (entries.length === 0) {
    for (const file of transfer.files) {
      found.push([file, file.name]);
    }
  }
  for (const entry of entries) {
    await readEntry(entry, found);
  }
  return found;
}

async function readEntry(entry, found) {
  if (entry.isFile) {
    const file = await new Promise((done, failed) => entry.file(done, failed));
    found.push([file, entry.fullPath.replace(/^\//, "")]);
    return;
  }
  const reader = entry.createReader();
  // `readEntries` dă folderul pe bucăți; o listă goală înseamnă că s-a terminat.
  for (;;) {
    const part = await new Promise((done, failed) => reader.readEntries(done, failed));
    if (part.length === 0) {
      return;
    }
    for (const child of part) {
      await readEntry(child, found);
    }
  }
}

// Doar filmele, fără mostrele de 30 de secunde; pozele și subtitrările, mai târziu.
function onlyVideos(found) {
  const video = /\.(mp4|mkv|avi|mov|m4v|webm|ts)$/i;
  return found.filter(([, path]) => video.test(path) && !/sample\.\w+$/i.test(path));
}
