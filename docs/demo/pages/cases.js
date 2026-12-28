import { ask, day, duration, h, hour, icon, s } from "../dom.js";
import { DIARY, LEVEL, nameOf, signature, STATUS } from "../words.js";

export function cases({ state, act, memory, refresh, read }) {
  if (memory.tab === "diary" && !memory.diary) read("diary").then((diary) => { memory.diary = diary; refresh(); }, () => {});
  const tab = (name, label) => h("button", { role: "tab", "aria-selected": String((memory.tab ?? "cases") === name), onclick: () => { memory.tab = name; memory.diary = null; refresh(); } }, label);
  const closed = state.incidents.some(({ status }) => !["watched", "frozen", "refused"].includes(status));
  const forget = async () => { if (await ask({ title: "Effacer les affaires terminées ?", text: "Leurs preuves seront perdues. Le journal scellé, lui, garde une trace.", yes: "Effacer" })) act("forget"); };
  return h("section", { key: "cases" },
    h("h1", null, "Affaires"),
    h("div", { class: "tabs", role: "tablist" }, tab("cases", "Programmes pris"), tab("diary", "Journal scellé")),
    memory.tab === "diary" ? diary(memory.diary) : h("div", { role: "tabpanel", key: "cases" },
      state.incidents.length ? h("ul", { class: "rows tall" }, state.incidents.map((incident) => h("li", { key: incident.id }, h("a", { class: "row", href: `#/affaire/${incident.id}` },
        h("span", { class: `score ${incident.level}`, title: LEVEL[incident.level] }, incident.score),
        h("span", { class: "grow" }, h("strong", null, nameOf(incident)), h("small", null, incident.drill ? "Exercice, " : "", STATUS[incident.status].toLowerCase())),
        h("time", null, day(incident.at)), icon("next"))))) : h("p", { class: "muted" }, "Aucun programme n’a touché à tes leurres. C’est bon signe"),
      closed && h("button", { class: "quiet", onclick: forget }, "Effacer les affaires terminées")));
}

function diary(found) {
  if (!found) return h("p", { class: "muted", key: "wait" }, "Lecture du journal");
  return h("div", { role: "tabpanel", key: "diary" },
    found.broken ? h("p", { class: "note" }, `Le journal a été modifié à partir de la ligne ${found.broken}. Quelqu’un a peut-être voulu effacer ses traces.`) :
      h("p", { class: "soft" }, "Journal intact. Chaque ligne porte l’empreinte de la précédente : en changer une seule se verrait."),
    h("ol", { class: "diary" }, found.lines.map((line) => h("li", { key: line.n }, h("time", null, day(line.at)), h("span", null, DIARY[line.kind]?.(line.data) ?? line.kind), h("code", { title: line.seal }, line.seal.slice(0, 8))))));
}

const REACH = 2 * Math.PI * 52;

/** Shows the score like the dial of a pressure gauge. */
function dial({ score, level }) {
  return h("div", { class: `dial ${level}`, role: "img", "aria-label": `Danger : ${score} sur 100` },
    s("svg", { viewBox: "0 0 120 120" }, s("circle", { class: "track", cx: 60, cy: 60, r: 52, vars: { "--reach": REACH } }), s("circle", { class: "fill", cx: 60, cy: 60, r: 52, vars: { "--reach": REACH, "--part": score / 100 } })),
    h("strong", null, score), h("span", null, LEVEL[level]));
}

const DEEDS = { touch: "", freeze: "good", write: "bad", scramble: "bad", rename: "bad", delete: "bad", choice: "good", refused: "bad" };

export function oneCase({ state, act, go, id, save }) {
  const incident = state.incidents.find((known) => known.id === id);
  if (!incident) return h("section", { key: "missing" }, h("h1", null, "Affaire introuvable"), h("p", { class: "lead" }, "Elle a été effacée."), h("div", { class: "actions" }, h("button", { onclick: () => go("affaires") }, "Voir les affaires")));
  const { program, status } = incident;
  const open = ["frozen", "watched", "refused"].includes(status);
  const decide = (choice) => act("decide", { id, choice });
  const trust = async () => { if (await ask({ title: `Faire confiance à ${program.name} ?`, text: "Il pourra ouvrir tes leurres sans être figé. S’il change, même d’un octet, la confiance s’arrête.", yes: "Lui faire confiance", danger: false })) decide("trust"); };
  const known = program.pid.id !== 0;
  return h("section", { key: id, class: "case" },
    h("a", { class: "back", href: "#/affaires" }, icon("back"), "Affaires"),
    h("div", { class: "title" }, dial(incident), h("div", null, h("h1", null, nameOf(incident)), h("p", { class: `status ${status}` }, incident.drill && "Exercice. ", STATUS[status]), h("p", { class: "muted" }, signature(program)))),
    open && known && h("div", { class: "actions" },
      h("button", { class: "danger", onclick: () => decide("kill") }, "Arrêter ce programme"),
      status === "frozen" && !incident.drill && h("button", { onclick: () => decide("release") }, "Le laisser repartir"),
      !incident.drill && program.kind !== "interpreter" && h("button", { class: "quiet", onclick: trust }, "Lui faire confiance")),
    status === "frozen" && h("p", { class: "muted" }, "Figé veut dire en pause : il ne lit, n’écrit et n’envoie plus rien, mais tu peux encore le relancer. L’arrêter ferme aussi son travail non enregistré."),
    h("h2", null, "Les preuves"),
    h("ul", { class: "evidence" }, incident.evidence.map(({ points, title, detail }) => h("li", { key: title }, h("span", { class: "points" }, `+${points}`), h("div", null, h("h3", null, title), h("p", { class: "soft" }, detail))))),
    h("h2", null, "Ce qu’il a fait"),
    h("ol", { class: "steps" }, incident.steps.map((step, index) => h("li", { key: index, class: DEEDS[step.kind] }, h("time", null, hour(step.at)), h("span", null, step.text, step.times > 1 && `, ${step.times} fois`)))),
    incident.foundIn > 0 && h("p", { class: "muted" }, `Coupable retrouvé en ${duration(incident.foundIn)}, pendant que Windows le faisait attendre`),
    known && [h("h2", null, "Qui est-il ?"),
      h("dl", { class: "facts" },
        [["Emplacement", program.path], ["Commande", program.command], ["Lancé par", program.parents.join(" ← ")], ["Numéro", program.pid.id], ["Droits", program.elevated ? "Administrateur" : "Les mêmes que toi"], ["Empreinte SHA-256", program.sha256]].filter(([, value]) => value).map(([label, value]) => h("div", { key: label }, h("dt", null, label), h("dd", null, h("code", null, value)))))],
    incident.techniques.length > 0 && [h("h2", null, "Techniques reconnues"),
      h("ul", { class: "techniques" }, incident.techniques.map((technique) => h("li", { key: technique.id }, h("a", { href: `https://attack.mitre.org/techniques/${technique.id.replace(".", "/")}/`, target: "_blank", rel: "noreferrer" }, h("code", null, technique.id), technique.name)))),
      h("p", { class: "muted" }, "Ces numéros viennent de MITRE ATT&CK, le catalogue utilisé par les équipes de sécurité")],
    h("div", { class: "actions" }, h("button", { onclick: () => save(id, program.name) }, "Enregistrer le rapport")));
}

