import { day, duration, h, icon, plural } from "../dom.js";
import { LEVEL, nameOf, STATUS } from "../words.js";
import { plantForm } from "./decoys.js";

const REAL = (decoy) => !decoy.drill;

function drill({ state, act, go }) {
  const { drill, incidents } = state;
  const caught = incidents.find((incident) => incident.drill && incident.at > state.now - 600_000);
  if (drill.phase === "preparing") {
    return [h("h1", null, "Une fausse attaque arrive"), h("p", { class: "lead" }, `JudasFile vient de créer ${drill.total} fichiers sans valeur et 3 leurres dans son propre dossier. Un faux ransomware va essayer de tous les abîmer. Tes vrais fichiers ne risquent rien.`)];
  }
  const stopped = caught?.status === "frozen";
  const figures = h("dl", { class: "figures" },
    h("div", null, h("dt", null, "Fichiers abîmés"), h("dd", { class: drill.lost ? "bad" : "good" }, `${drill.lost}`, h("small", null, ` sur ${drill.total}`))),
    caught && h("div", null, h("dt", null, "Coupable trouvé en"), h("dd", null, duration(caught.foundIn))));
  const text = stopped ? "Le faux ransomware a touché un leurre avant tes fichiers. Windows l’a mis en attente, JudasFile l’a retrouvé et l’a figé. Il est encore là, dans les dents du poisson." :
    drill.phase === "running" ? (drill.protected ? "Il fouille le dossier dans l’ordre alphabétique." : "Tu as choisi de regarder sans figer : il abîme les fichiers un par un.") :
    drill.protected ? "L’exercice est fini et son dossier a été effacé." : "Sans protection, tous les fichiers d’exercice y passent. Dans les réglages, choisis « Figer les programmes » et recommence.";
  return [
    h("h1", null, stopped ? "L’intrus a mordu" : drill.phase === "running" ? "L’attaque est en cours" : drill.lost ? "Tout a été abîmé" : "Exercice réussi"),
    h("p", { class: "lead" }, text), figures,
    h("div", { class: "actions" },
      stopped && h("button", { class: "danger", onclick: () => act("decide", { id: caught.id, choice: "kill" }) }, "Arrêter l’intrus"),
      caught && h("button", { onclick: () => go(`affaire/${caught.id}`) }, "Voir les preuves"),
      !stopped && drill.phase === "done" && h("button", { class: "primary", onclick: () => act("drill") }, "Recommencer"),
      h("button", { class: "quiet", onclick: () => { act("drill/end"); go("", { drill: false }); } }, drill.phase === "done" ? "Fermer" : "Finir l’exercice")),
  ];
}

export function home(view) {
  const { state, act, go, memory } = view;
  const decoys = state.decoys.filter(REAL);
  if (state.drill.phase === "preparing" || state.drill.phase === "running" || (state.drill.phase === "done" && memory.drill)) return h("section", { class: "hero", key: "drill" }, drill(view));

  const frozen = state.incidents.filter((incident) => incident.status === "frozen");
  if (frozen.length) {
    const [last] = frozen;
    return h("section", { class: "hero", key: "caught" },
      h("h1", null, `${nameOf(last)} est figé`),
      h("p", { class: "lead" }, `Il a voulu ouvrir ${last.touched.length > 1 ? `${last.touched.length} faux fichiers` : "un faux fichier"}. JudasFile l’a trouvé en ${duration(last.foundIn)} et l’a arrêté net. Il attend ta décision, sans pouvoir rien faire.`),
      h("div", { class: "actions" }, h("button", { class: "primary", onclick: () => go(`affaire/${last.id}`) }, "Voir ce qu’il a fait"), frozen.length > 1 && h("p", { class: "muted" }, `et ${plural(frozen.length - 1, "autre programme figé", "autres programmes figés")}`)));
  }

  if (!decoys.length) {
    return h("section", { class: "hero wide", key: "welcome" },
      h("h1", null, "Tends ton premier piège"),
      h("p", { class: "lead" }, "JudasFile pose de faux documents au milieu des vrais. Toi, tu ne les ouvriras jamais. Un programme qui fouille ou qui chiffre tes fichiers, lui, finira par en toucher un, et il sera figé aussitôt."),
      plantForm(view),
      h("p", { class: "muted" }, "Tu veux d’abord voir ce que ça donne ? ", h("button", { class: "link", onclick: () => act("drill") }, "Lance une fausse attaque"), ", sans danger et sans rien poser."));
  }

  const awake = decoys.filter(({ state: is }) => is === "armed" || is === "touched").length;
  const broken = decoys.filter(({ state: is }) => is === "damaged" || is === "lost").length;
  const folders = new Set(decoys.map(({ folder }) => folder)).size;
  const recent = state.incidents.slice(0, 3);
  return h("section", { class: "hero", key: "calm" },
    h("h1", null, state.paused ? "Les leurres dorment" : plural(awake, "leurre à l’affût", "leurres à l’affût")),
    h("p", { class: "lead" }, state.paused ? "La surveillance est en pause : aucun programme ne sera figé." :
      `Ils sont cachés parmi tes vrais fichiers, dans ${plural(folders, "dossier")}. ${state.protect ? "Un programme suspect qui en ouvre un est figé avant d’avoir lu une seule lettre." : "Tu as choisi de regarder sans figer : tu seras seulement prévenu."}`),
    broken > 0 && h("p", { class: "note" }, `${plural(broken, "leurre est abîmé", "leurres sont abîmés")}. `, h("button", { class: "link", onclick: () => act("repair") }, "Les refaire à neuf")),
    h("div", { class: "actions" },
      state.paused ? h("button", { class: "primary", onclick: () => act("configure", { paused: false }) }, "Réveiller les leurres") : h("button", { class: "primary", onclick: () => act("drill") }, "Lancer une fausse attaque"),
      h("button", { onclick: () => go("leurres") }, "Gérer les leurres")),
    h("div", { class: "recent" },
      recent.length > 0 && h("h2", null, "Dernières affaires"),
      recent.length > 0 && h("ul", { class: "rows" }, recent.map((incident) => h("li", { key: incident.id }, h("a", { class: "row", href: `#/affaire/${incident.id}` }, h("span", { class: `dot ${incident.level}`, title: LEVEL[incident.level] }), h("span", { class: "grow" }, h("strong", null, nameOf(incident)), h("small", null, incident.drill ? "Exercice" : STATUS[incident.status])), h("time", null, day(incident.at)), icon("next"))))),
      h("p", { class: "muted" }, state.visits ? `${plural(state.visits, "visite")} sans danger depuis le démarrage : antivirus, recherche ou aperçus de Windows` : "Aucune visite depuis le démarrage")));
}
