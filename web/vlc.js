// „Deschide în VLC”: pentru fișierele pe care browserul nu le poate reda. VLC nu
// știe de cookie-uri, așa că adresa primește o cheie doar pentru filme (`t`).

"use strict";

function vlcButton(address) {
  const button = make("button", { className: "quiet", textContent: t("vlc") });
  button.onclick = async () => {
    const answer = await fetch("/api/play-key", { method: "POST" });
    if (!answer.ok) {
      return;
    }
    const link = `${location.origin}${address}?t=${await answer.text()}`;
    button.replaceWith(vlcLinks(link));
  };
  return button;
}

// Linkul `vlc://` deschide VLC pe telefon; pe calculator linkul se copiază în VLC.
function vlcLinks(link) {
  const open = make("a", { className: "button", href: `vlc://${link}`, textContent: t("vlc") });
  const copy = make("button", { className: "quiet", textContent: t("copy") });
  const text = make("span", { className: "link", textContent: link });
  copy.onclick = async () => {
    await copyText(text, link);
    copy.textContent = t("copied");
  };
  return make("div", { className: "row" }, [open, copy, text]);
}

// Pe HTTP browserele nu dau voie la clipboard; atunci doar selectăm linkul.
async function copyText(element, link) {
  if (navigator.clipboard) {
    await navigator.clipboard.writeText(link);
    return;
  }
  const range = document.createRange();
  range.selectNodeContents(element);
  getSelection().removeAllRanges();
  getSelection().addRange(range);
}
