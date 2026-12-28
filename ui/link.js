// The conversation with the program. The key arrives after the # of the address, and
// is kept only as long as this window is open.

const given = /cle=([0-9a-f]+)/.exec(location.hash)?.[1];
if (given) {
  sessionStorage.setItem("cle", given);
  history.replaceState(null, "", `${location.pathname}#/`);
}
const headers = { "X-Judas": given ?? sessionStorage.getItem("cle") ?? "" };

async function answer(response) {
  const json = await response.json().catch(() => null);
  if (!response.ok) throw new Error(json?.error ?? "JudasFile ne répond pas");
  return json;
}

export const get = async (path) => answer(await fetch(`/api/${path}`, { headers }));
export const post = async (path, body = {}) => answer(await fetch(`/api/${path}`, { method: "POST", headers, body: JSON.stringify(body) }));

export async function report(id) {
  const response = await fetch(`/api/report/${id}`, { headers });
  if (!response.ok) return answer(response);
  return new Blob([await response.text()], { type: "text/html" });
}

const wait = (ms) => new Promise((resolve) => setTimeout(resolve, ms));

/** Calls `see` with the whole state, now and at each change. `lost` tells that the program is gone. */
export async function follow(see, lost) {
  for (let silence = 0; ; ) {
    try {
      const response = await fetch("/api/stream", { headers });
      if (response.status === 401) return lost("Cette fenêtre est périmée. Ferme-la et rouvre JudasFile");
      const reader = response.body.pipeThrough(new TextDecoderStream()).getReader();
      let text = "";
      for (;;) {
        const { value, done } = await reader.read();
        if (done) break;
        silence = 0;
        text += value;
        const parts = text.split("\n\n");
        text = parts.pop();
        const last = parts.findLast((part) => part.startsWith("data: "));
        if (last) see(JSON.parse(last.slice(6)));
      }
    } catch { /* The program has stopped, or is starting again. */ }
    if (++silence > 2) lost("JudasFile est arrêté. Relance-le pour reprendre la surveillance");
    await wait(Math.min(400 * silence, 4000));
  }
}
