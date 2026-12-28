// Takes the place of the real program in the online demonstration. Nothing here can see a file:
// the folders, the programs and the attacks are all invented, and live only in this page.

const HOME = "C:\\Users\\Camille";
const FOLDERS = [["Documents", "Documents"], ["Bureau", "Desktop"], ["Images", "Pictures"], ["Téléchargements", "Downloads"]].map(([label, name]) => ({ label, path: `${HOME}\\${name}` }));
const NAMES = ["000 - Mots de passe.xlsx", "Relevés bancaires 2026.pdf", "Codes de secours.txt", "00 - Identifiants.docx", "Fiches de paie 2025.pdf", "Wallet phrase de secours.txt", "Comptes et codes.csv", "Impôts 2026 brouillon.pdf", "Passeport scan.pdf", "Virements réguliers.xlsx", "Contrat signé.docx", "WiFi et codes maison.txt"];

const PROOF = {
  touch: [30, "A voulu ouvrir un faux fichier", "Personne n’a de raison d’ouvrir ce fichier : il ne sert à rien et toi seul sais qu’il est là."],
  many: [25, "A essayé 3 faux fichiers", "Un hasard peut arriver une fois. Plusieurs fois, c’est une fouille."],
  fast: [10, "Va trop vite pour un humain", "Deux faux fichiers ouverts en moins de deux secondes : c’est un programme qui parcourt le dossier."],
  scramble: [45, "A rendu 3 faux fichiers illisibles", "Le contenu ressemble maintenant à du bruit pur. C’est ce que laisse un chiffrement, donc un ransomware."],
  unsigned: [20, "Auteur inconnu", "Aucune signature numérique : impossible de savoir qui a fait ce programme. C’est fréquent aussi pour de petits outils honnêtes."],
  place: [10, "Lancé depuis un drôle d’endroit", "Il se trouve dans un dossier temporaire ou de téléchargement, là où arrivent les pièces jointes."],
};
const TECHNIQUE = { local: ["T1005", "Data from Local System"], search: ["T1083", "File and Directory Discovery"], encrypt: ["T1486", "Data Encrypted for Impact"] };

let number = 0;
const next = () => `demo-${++number}`;
const seal = () => Array.from(crypto.getRandomValues(new Uint8Array(32)), (byte) => byte.toString(16).padStart(2, "0")).join("");

function incident({ at, name, path, kind = "unsigned", signer = "", parents, status, proofs, techniques, steps, foundIn, drill = false, touched = 1 }) {
  const score = Math.min(100, proofs.reduce((sum, proof) => sum + PROOF[proof][0], 0));
  return {
    id: next(), at, last: at, status, drill, foundIn, seen: false, fast: false, frozen: [], score, level: score < 40 ? "curious" : score < 70 ? "suspect" : "attack",
    program: { pid: { id: 4000 + number * 212, born: "0" }, name, path, command: `"${path}"`, kind, signer, elevated: false, parents, sha256: seal() },
    evidence: proofs.map((proof) => ({ points: PROOF[proof][0], title: PROOF[proof][1], detail: PROOF[proof][2] })), techniques: techniques.map((name) => ({ id: TECHNIQUE[name][0], name: TECHNIQUE[name][1] })),
    steps: steps.map(([kind, text], index) => ({ at: at + index * 3, kind, decoy: "", text, times: 1 })), touched: Array(touched).fill("x"), changed: [], scrambled: [], renamed: [], deleted: [],
  };
}

const FROZEN = ["freeze", "Windows l’a figé avant qu’il puisse continuer"];
const decoy = (folder, name, drill = false, hidden = false) => ({ id: next(), name, folder, kind: name.split(".").pop(), hidden, state: "armed", drill, born: Date.now() });
const now = Date.now();
const state = {
  app: "judasfile", version: "1.0.0", now, protect: true, paused: false, sound: true, welcomed: true, startup: true, home: `${HOME}\\AppData\\Local\\JudasFile`, folders: FOLDERS, visits: 38, trusted: [],
  decoys: [0, 1, 2].map((index) => decoy(FOLDERS[0].path, NAMES[index])).concat([3, 4, 5].map((index) => decoy(FOLDERS[1].path, NAMES[index]))),
  incidents: [
    incident({ at: now - 7_400_000, name: "facture_2291.exe", path: `${HOME}\\Downloads\\facture_2291.exe`, parents: ["explorer.exe"], status: "killed", proofs: ["touch", "unsigned", "place"], techniques: ["local"], foundIn: 14_800, steps: [["touch", "A voulu ouvrir « 000 - Mots de passe.xlsx »"], FROZEN, ["choice", "Tu l’as arrêté"]] }),
    incident({ at: now - 190_000_000, name: "RangeTout.exe", path: "C:\\Program Files\\RangeTout\\RangeTout.exe", kind: "signed", signer: "Atelier Rivage SARL", parents: ["explorer.exe"], status: "released", proofs: ["touch"], techniques: ["local"], foundIn: 15_300, steps: [["touch", "A voulu ouvrir « Codes de secours.txt »"], ["choice", "Tu l’as laissé repartir"]] }),
  ],
  drill: { phase: "idle", total: 0, lost: 0, protected: true },
};
const diary = [];
const note = (kind, data = null, at = Date.now()) => diary.unshift({ n: diary.length + 1, at, kind, data, seal: seal() });
note("start", null, now - 200_000_000);
note("plant", { folder: FOLDERS[0].path, count: 3 }, now - 199_900_000);
note("plant", { folder: FOLDERS[1].path, count: 3 }, now - 199_890_000);
note("incident", { program: state.incidents[0].program.path }, now - 7_400_000);
note("choice", { choice: "kill", program: state.incidents[0].program.path }, now - 7_390_000);

let see = () => {};
const push = () => { state.now = Date.now(); see(structuredClone(state)); };
const wait = (ms) => new Promise((resolve) => setTimeout(resolve, ms));
let round = 0;

async function drill() {
  if (state.paused) throw new Error("Réveille d’abord les leurres : la surveillance est en pause");
  const mine = ++round;
  end();
  const folder = `${state.home}\\Exercice`;
  state.decoys.push(...["0001 - Mots de passe.xlsx", "Comptes et codes.csv", "zz Codes de secours.txt"].map((name) => decoy(folder, name, true)));
  state.drill = { phase: "preparing", total: 40, lost: 0, protected: state.protect };
  note("drill", { files: 40 });
  push();
  await wait(1700);
  if (mine !== round) return;
  state.drill.phase = "running";
  push();
  await wait(260);
  if (mine !== round) return;
  const path = "C:\\Program Files\\JudasFile\\judasfile.exe";
  const first = ["touch", "A voulu ouvrir « 0001 - Mots de passe.xlsx »"];
  const found = 13_200 + Math.round(Math.random() * 3600);
  note("incident", { program: path });
  if (state.protect) {
    state.incidents.unshift(incident({ at: Date.now(), name: "judasfile.exe", path, parents: ["judasfile.exe"], status: "frozen", proofs: ["touch", "unsigned"], techniques: ["local"], foundIn: found, steps: [first, FROZEN], drill: true }));
    push();
    return;
  }
  state.incidents.unshift(incident({ at: Date.now(), name: "judasfile.exe", path, parents: ["judasfile.exe"], status: "watched", proofs: ["touch", "many", "fast", "scramble", "unsigned"], techniques: ["search", "local", "encrypt"], foundIn: found, touched: 3, drill: true, steps: [first, ["scramble", "A rendu « 0001 - Mots de passe.xlsx » illisible : désordre de 7,9 sur 8, comme un fichier chiffré"], ["touch", "A voulu ouvrir « Comptes et codes.csv »"], ["scramble", "A rendu « Comptes et codes.csv » illisible : désordre de 7,9 sur 8, comme un fichier chiffré"]] }));
  for (const one of state.decoys) if (one.drill) one.state = "damaged";
  while (state.drill.lost < 40) {
    push();
    await wait(70);
    if (mine !== round) return;
    state.drill.lost++;
  }
  state.incidents[0].status = "gone";
  state.drill.phase = "done";
  push();
}

function end() {
  state.decoys = state.decoys.filter((one) => !one.drill);
  if (state.drill.phase === "running") state.drill.phase = "done";
  for (const one of state.incidents) if (one.drill && ["frozen", "watched"].includes(one.status)) one.status = "gone";
}

const ACTIONS = {
  async plant({ folder, count, hidden }) {
    const used = new Set(state.decoys.map(({ name }) => name));
    const names = [...NAMES, ...NAMES.map((name) => name.replace(".", " (1)."))].filter((name) => !used.has(name)).slice(0, count);
    const fresh = names.map((name) => ({ ...decoy(folder, name, false, hidden), state: "waking" }));
    state.decoys.push(...fresh);
    note("plant", { folder, count });
    setTimeout(() => { for (const one of fresh) one.state = state.paused ? "paused" : "armed"; push(); }, 500);
  },
  async uproot({ id, folder, all }) {
    const before = state.decoys.length;
    state.decoys = state.decoys.filter((one) => one.drill || !(all || one.id === id || one.folder === folder));
    note("uproot", { count: before - state.decoys.length });
  },
  async pick() { return { folder: "D:\\Projets" }; },
  async repair() { for (const one of state.decoys) if (one.state === "damaged") one.state = "armed"; },
  async drill() { drill(); if (state.paused) throw new Error("Réveille d’abord les leurres : la surveillance est en pause"); },
  async "drill/end"() { round++; end(); },
  async decide({ id, choice }) {
    const one = state.incidents.find((known) => known.id === id);
    one.status = { kill: "killed", release: "released", trust: "trusted" }[choice];
    one.steps.push({ at: Date.now(), kind: "choice", decoy: "", text: { kill: "Tu l’as arrêté", release: "Tu l’as laissé repartir", trust: "Tu lui fais confiance" }[choice], times: 1 });
    if (choice === "trust") state.trusted.push(one.program.path);
    note("choice", { choice, program: one.program.path });
    if (one.drill) { round++; end(); }
  },
  async seen({ id }) { const one = state.incidents.find((known) => known.id === id); if (one) one.seen = true; },
  async distrust({ path }) { state.trusted = state.trusted.filter((known) => known !== path); },
  async configure(wanted) {
    Object.assign(state, wanted);
    for (const [name, value] of Object.entries(wanted)) note("setting", { name, value });
    if ("paused" in wanted) for (const one of state.decoys) one.state = wanted.paused ? "paused" : "armed";
  },
  async forget() { state.incidents = state.incidents.filter(({ status }) => ["frozen", "watched"].includes(status)); },
};

export const get = async () => structuredClone({ lines: diary, broken: null });
export async function post(path, body = {}) {
  const answer = await ACTIONS[path](body);
  push();
  return answer ?? null;
}
export async function report() {
  throw new Error("Le rapport s’enregistre seulement avec le vrai programme");
}
export async function follow(show) {
  see = show;
  push();
}
