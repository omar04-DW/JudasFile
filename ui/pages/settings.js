import { ask, h, icon } from "../dom.js";

export function settings({ state, act }) {
  const toggle = (key, label, text, on = state[key]) => h("label", { class: "setting", key }, h("span", { class: "grow" }, h("strong", null, label), h("small", null, text)), h("input", { type: "checkbox", role: "switch", checked: on, onchange: ({ target }) => act("configure", { [key]: target.checked }) }));
  const empty = async () => { if (await ask({ title: "Retirer tous les leurres ?", text: "JudasFile efface seulement les faux fichiers qu’il a écrits. Tes documents ne bougent pas.", yes: "Tout retirer" })) act("uproot", { all: true }); };
  return h("section", { key: "settings" },
    h("h1", null, "Réglages"),
    h("div", { class: "settings" },
      toggle("protect", "Figer les programmes", "Un programme suspect est mis en pause dès qu’il touche un leurre. Sinon, tu es seulement prévenu"),
      toggle("paused", "Mettre en pause", "Les leurres restent en place mais ne préviennent plus"),
      toggle("startup", "Démarrer avec Windows", "JudasFile se lance en silence, à côté de l’horloge"),
      toggle("sound", "Sons", "Une morsure s’entend quand cette fenêtre est ouverte")),
    h("h2", null, "Programmes de confiance"),
    state.trusted.length ? h("ul", { class: "rows" }, state.trusted.map((path) => h("li", { class: "row", key: path }, h("code", { class: "grow" }, path), h("button", { class: "bare", "aria-label": `Ne plus faire confiance à ${path}`, title: "Ne plus lui faire confiance", onclick: () => act("distrust", { path }) }, icon("close"))))) :
      h("p", { class: "soft" }, "Aucun. Tu peux en ajouter un depuis son affaire, après l’avoir vérifié."),
    h("h2", null, "Repartir de zéro"),
    h("p", { class: "soft" }, "Avant de supprimer JudasFile, retire les leurres pour ne rien laisser derrière lui."),
    h("div", { class: "actions" }, h("button", { onclick: empty, disabled: !state.decoys.some((decoy) => !decoy.drill) }, "Retirer tous les leurres")),
    h("p", { class: "muted" }, `Version ${state.version}. Tout reste sur cet ordinateur, dans `, h("code", null, state.home)));
}
