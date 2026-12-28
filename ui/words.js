// The words shared by several pages.

export const STATUS = { frozen: "Figé, à toi de décider", watched: "Surveillé, il tourne encore", refused: "Windows a refusé de le figer", killed: "Arrêté par toi", released: "Reparti avec ton accord", trusted: "Programme de confiance", gone: "Il s’est terminé" };
export const LEVEL = { curious: "Curieux", suspect: "Suspect", attack: "Attaque" };
export const STATE = { waking: "S’installe", armed: "À l’affût", touched: "Quelqu’un l’ouvre", damaged: "Abîmé", lost: "Disparu", paused: "En pause" };
export const KIND = { signed: "Signé par", interpreter: "Lanceur de scripts, signé par", unsigned: "Auteur inconnu, sans signature", tampered: "Signature cassée", unknown: "Windows refuse d’en dire plus", household: "Fait partie de Windows" };
export const DIARY = {
  start: () => "JudasFile a démarré", stop: () => "JudasFile s’est arrêté",
  plant: ({ folder, count }) => `${count} leurres posés dans ${folder}`, uproot: ({ count }) => `${count} leurres retirés`,
  incident: ({ program }) => `Un programme a mordu : ${program || "inconnu"}`,
  choice: ({ choice, program }) => `${{ kill: "Arrêté", release: "Laissé repartir", trust: "Déclaré de confiance" }[choice]} : ${program}`,
  setting: ({ name, value }) => `${{ protect: "Figer les programmes", sound: "Sons", paused: "Pause", startup: "Démarrer avec Windows" }[name]} : ${value ? "oui" : "non"}`,
  drill: ({ files }) => `Fausse attaque sur ${files} fichiers d’exercice`, away: ({ decoy }) => `« ${decoy} » a changé pendant que JudasFile était arrêté`,
};
/** During the exercise, the intruder is JudasFile itself: its own name would be misleading. */
export const nameOf = ({ drill, program }) => (drill ? "Faux ransomware" : program.name);
export const folderName = (path) => path.split("\\").filter(Boolean).at(-1) ?? path;
export const signature = ({ kind, signer }) => (["signed", "interpreter"].includes(kind) && signer ? `${KIND[kind]} ${signer}` : kind === "interpreter" ? "Lanceur de scripts" : KIND[kind]);
