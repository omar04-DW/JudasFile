// Puts together the state of the program, the page being read and the scene behind it.

import { h, mark, morph, say } from "./dom.js";
import { follow, get, post, report } from "./link.js";
import { home } from "./pages/home.js";
import { decoys } from "./pages/decoys.js";
import { cases, oneCase } from "./pages/cases.js";
import { settings } from "./pages/settings.js";
import { play } from "./sound.js";
import { nameOf } from "./words.js";

const PAGES = { "": [home, "Veille", "home"], leurres: [decoys, "Leurres", "decoys"], affaires: [cases, "Affaires", "calm"], affaire: [oneCase, "Affaire", "case"], reglages: [settings, "Réglages", "calm"] };
const [top, page] = [document.getElementById("top"), document.getElementById("page")];
/** What the person has chosen but not sent yet. */
const memory = {};
let [state, scene, shown, gone] = [null, null, null, null];

const route = () => {
  const [name, id] = location.hash.replace(/^#\/?/, "").split("/");
  return PAGES[name] ? { name, id } : { name: "", id: undefined };
};

function go(where, change = {}) {
  Object.assign(memory, change);
  location.hash = `#/${where}`;
  render();
}

/** Asks the program for something. The new state arrives by itself afterwards. */
async function act(what, body) {
  if (what === "drill") { memory.drill = true; go(""); }
  try {
    return await post(what, body) ?? null;
  } catch (error) {
    say(error.message);
    return undefined;
  }
}

async function save(id, name) {
  try {
    const url = URL.createObjectURL(await report(id));
    h("a", { href: url, download: `JudasFile - ${name}.html` }).click();
    setTimeout(() => URL.revokeObjectURL(url), 10_000);
  } catch (error) { say(error.message); }
}

function render() {
  if (gone) {
    document.body.dataset.mood = "gone";
    morph(page, [h("section", { class: "hero", key: "gone" }, h("h1", null, "Connexion perdue"), h("p", { class: "lead" }, gone))]);
    return;
  }
  if (!state) return;
  const { name, id } = route();
  const [draw, title, shot] = PAGES[name];
  const frozen = state.incidents.filter((incident) => incident.status === "frozen");
  document.title = frozen.length ? `Figé : ${nameOf(frozen[0])}` : `${title}, JudasFile`;
  document.body.dataset.mood = frozen.length ? "alarm" : state.paused ? "asleep" : "calm";
  document.body.dataset.page = name || "veille";
  const link = (path, label) => h("a", { href: `#/${path}`, "aria-current": name === path || (name === "affaire" && path === "affaires") ? "page" : null }, label, path === "affaires" && frozen.length > 0 && h("span", { class: "count", "aria-label": `${frozen.length} à décider` }, frozen.length));
  morph(top, [h("a", { class: "brand", href: "#/", "aria-label": "JudasFile, veille" }, mark(), "JudasFile"), h("nav", { "aria-label": "Pages" }, link("", "Veille"), link("leurres", "Leurres"), link("affaires", "Affaires"), link("reglages", "Réglages"))]);
  morph(page, [draw({ state, act, go, id, memory, refresh: render, read: get, save, point: (decoy) => scene?.point(decoy) })]);

  const place = `${name}/${id ?? ""}`;
  if (place !== shown) {
    if (shown !== null) { scrollTo(0, 0); page.focus({ preventScroll: true }); }
    shown = place;
  }
  if (name === "affaire") {
    const incident = state.incidents.find((known) => known.id === id);
    if (incident && !incident.seen) post("seen", { id }).catch(() => {});
  }
  scene?.look(name === "affaire" && !matchMedia("(max-width: 1279px), (max-aspect-ratio: 159/100)").matches ? "case" : shot, { peep: name === "affaire" });
}

/** The fish plays what has just happened. */
function perform(before, after) {
  const frozen = (some) => some.incidents.filter((incident) => incident.status === "frozen").map(({ id }) => id);
  const [old, now] = [before ? frozen(before) : [], frozen(after)];
  const caught = now.some((id) => !old.includes(id));
  if (caught && before) {
    scene?.act("hunt");
    setTimeout(() => play("bite", state.sound), scene?.still ? 0 : 950);
  } else if (now.length) scene?.act("held");
  else if (old.length) {
    const ended = after.incidents.find(({ id }) => id === old[0])?.status;
    const free = ended === "released" || ended === "trusted";
    scene?.act(free ? "freed" : "crushed");
    play(free ? "free" : "bite", after.sound);
  } else if (!before) scene?.act("calm");
  const armed = (some) => some.decoys.filter((decoy) => decoy.state === "armed").length;
  if (before && armed(after) > armed(before) && !now.length) play("ready", after.sound);
  scene?.show(after.decoys);
}

addEventListener("hashchange", render);
addEventListener("scroll", () => { top.classList.toggle("over", scrollY > 8); }, { passive: true });
follow((next) => {
  const before = state;
  [state, gone] = [next, null];
  perform(before, next);
  render();
}, (reason) => { gone = reason; render(); });

// The page is already useful before the scene is ready, and also without it.
import("./abyss/scene.js").then(({ Abyss }) => {
  scene = new Abyss(document.getElementById("abyss"));
  document.body.dataset.scene = "on";
  if (state) { perform(null, state); render(); }
}).catch(() => { document.body.dataset.scene = "off"; });
