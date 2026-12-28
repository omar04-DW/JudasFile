import { ask, h, icon, plural } from "../dom.js";
import { folderName, STATE } from "../words.js";

export function plantForm({ state, act, memory, refresh }) {
  memory.chosen ??= new Set(state.folders.slice(0, 2).map(({ path }) => path));
  memory.extra ??= [];
  memory.count ??= 3;
  const places = [...state.folders, ...memory.extra.map((path) => ({ label: folderName(path), path }))];
  const change = (key, value) => { memory[key] = value; refresh(); };
  const plant = async () => {
    for (const path of memory.chosen) if (await act("plant", { folder: path, count: memory.count, hidden: memory.hidden ?? false }) === undefined) return;
    memory.chosen.clear();
    refresh();
  };
  const pick = async () => {
    const answer = await act("pick");
    if (!answer?.folder) return;
    if (!places.some(({ path }) => path === answer.folder)) memory.extra.push(answer.folder);
    memory.chosen.add(answer.folder);
    refresh();
  };
  const total = memory.chosen.size * memory.count;
  return h("form", { class: "plant", key: "plant", onsubmit: (event) => { event.preventDefault(); plant(); } },
    h("fieldset", null, h("legend", null, "Dans quels dossiers ?"),
      h("div", { class: "places" }, places.map(({ label, path }) => h("label", { key: path, class: "place", title: path },
        h("input", { type: "checkbox", checked: memory.chosen.has(path), onchange: ({ target }) => { memory.chosen[target.checked ? "add" : "delete"](path); refresh(); } }), h("span", null, label))),
      h("button", { type: "button", class: "quiet", key: "pick", onclick: pick }, "Autre dossier"))),
    h("div", { class: "options" },
      h("div", { class: "stepper", role: "group", "aria-label": "Leurres par dossier" },
        h("button", { type: "button", "aria-label": "Moins", disabled: memory.count <= 1, onclick: () => change("count", memory.count - 1) }, icon("less")),
        h("output", null, `${memory.count} par dossier`),
        h("button", { type: "button", "aria-label": "Plus", disabled: memory.count >= 12, onclick: () => change("count", memory.count + 1) }, icon("more"))),
      h("label", { class: "check" }, h("input", { type: "checkbox", checked: memory.hidden ?? false, onchange: ({ target }) => change("hidden", target.checked) }), h("span", null, "Les cacher à mes yeux", h("small", null, "Les programmes les voient quand même")))),
    h("button", { class: "primary", disabled: !total }, total ? `Poser ${plural(total, "leurre")}` : "Choisis un dossier"));
}

export function decoys(view) {
  const { state, act, point } = view;
  const real = state.decoys.filter((decoy) => !decoy.drill);
  const folders = Map.groupBy(real, ({ folder }) => folder);
  const broken = real.filter(({ state: is }) => is === "damaged" || is === "lost").length;
  const remove = async (folder, count) => {
    if (await ask({ title: `Retirer ${plural(count, "leurre")} ?`, text: `JudasFile efface seulement les faux fichiers qu’il a écrits dans « ${folderName(folder)} ». Tes documents ne bougent pas.`, yes: "Retirer" })) act("uproot", { folder });
  };
  return h("section", { key: "decoys" },
    h("h1", null, "Leurres"),
    h("p", { class: "lead" }, "De faux documents, avec un nom qui attire et un contenu inventé. Ils ne contiennent aucune vraie donnée."),
    broken > 0 && h("p", { class: "note" }, `${plural(broken, "leurre est abîmé", "leurres sont abîmés")}. `, h("button", { class: "link", onclick: () => act("repair") }, "Les refaire à neuf")),
    plantForm(view),
    [...folders].map(([folder, list]) => h("article", { class: "folder", key: folder },
      h("header", null, h("div", { class: "grow" }, h("h2", null, folderName(folder)), h("code", null, folder)), h("button", { class: "quiet", onclick: () => remove(folder, list.length) }, "Tout retirer")),
      h("ul", { class: "rows" }, list.map((decoy) => h("li", { key: decoy.id, class: "row", onpointerenter: () => point(decoy.id), onpointerleave: () => point(null) },
        h("span", { class: `dot ${decoy.state}` }), h("span", { class: "grow" }, h("strong", null, decoy.name), h("small", null, STATE[decoy.state], decoy.hidden && ", caché")),
        h("button", { class: "bare", "aria-label": `Retirer ${decoy.name}`, title: "Retirer", onclick: () => act("uproot", { id: decoy.id }) }, icon("close"))))))),
    !real.length && h("p", { class: "muted" }, "Aucun leurre pour l’instant. Commence par Documents et Bureau : ce sont les premiers dossiers fouillés"));
}
