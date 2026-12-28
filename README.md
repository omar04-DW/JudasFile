# JudasFile

**Des faux fichiers posés parmi les vrais. Le programme suspect qui en ouvre un est figé avant d'avoir lu une seule lettre.**

Gratuit, sans compte, sans serveur, sans droit d'administrateur. Un seul fichier de moins de 1 Mo.

**[Essayer la démonstration](https://omar04-dw.github.io/JudasFile/demo/)** · **[Feuilleter le guide](https://omar04-dw.github.io/JudasFile/)** · *English: [below](#in-english)*

![Un programme s'approche du faux document, les mâchoires du poisson se ferment sur lui](docs/images/morsure.webp)

## Le problème

Un ransomware et un voleur de données font la même chose : ils ouvrent tes fichiers, un par un. Souvent, on s'en rend compte quand tout est déjà chiffré ou copié.

## L'idée

La baudroie est un poisson des profondeurs qui attire ses proies avec une petite lumière. JudasFile fait pareil. La lumière, ce sont de faux documents comme « Mots de passe.xlsx », avec un contenu inventé. Toi, tu ne les ouvres jamais. Si un programme le fait, il se trahit.

1. **Le leurre attend.** Windows prévient JudasFile avant que quelqu'un ouvre le faux fichier.
2. **Un programme s'approche.** Windows le fait patienter. Il n'a encore rien lu.
3. **JudasFile cherche qui c'est.** Il trouve le bon programme en 15 millisecondes environ.
4. **Il est figé.** S'il est suspect, il est mis en pause avec tous les programmes qu'il a lancés. Tu décides de la suite.

## Ce que fait le programme

| Fonction | En simple |
| --- | --- |
| **Poser des leurres** | Des documents Excel, Word, PDF ou texte crédibles, dans les dossiers de ton choix. |
| **Figer le coupable** | Mis en pause, il ne lit, n'écrit et n'envoie plus rien. Tu peux encore le relancer. |
| **Expliquer** | Un score de 0 à 100, avec une phrase claire pour chaque point. |
| **Montrer qui il est** | Son emplacement, sa signature, sa commande, et le programme qui l'a lancé. |
| **S'entraîner** | Une fausse attaque sans danger : un faux ransomware contre 40 fichiers d'exercice. |
| **Garder la trace** | Un journal scellé : si quelqu'un change une ligne, ça se voit. Et un rapport à imprimer. |

![La veille : 6 leurres à l'affût](docs/images/veille.webp)

![Une affaire, vue par le judas de la porte](docs/images/affaire.webp)

<details>
<summary>Autres captures : les leurres et la fausse attaque</summary>

![La liste des leurres](docs/images/leurres.webp)

![Le faux ransomware est figé, 0 fichier abîmé sur 40](docs/images/exercice.webp)

</details>

Les captures viennent de la démonstration : les programmes, les dossiers et les attaques y sont inventés.

## Guide d'utilisation

Un livre de 12 pages : à quoi sert JudasFile, où poser les leurres, quoi faire le jour où ça mord, et comment en profiter au maximum.

<p align="center">
  <a href="https://omar04-dw.github.io/JudasFile/"><img src="docs/images/livre.webp" width="760" alt="Le guide s'ouvre comme un livre et ses pages se tournent"></a>
</p>

- **[Feuilleter le livre](https://omar04-dw.github.io/JudasFile/)** avec la souris, le doigt ou les flèches du clavier.
- **[Ouvrir le PDF](docs/guide-utilisation.pdf)** pour le lire hors ligne ou l'imprimer.

## Installation

Il faut Windows 10 ou 11, en 64 bits.

1. Télécharge `judasfile.exe` dans les [Releases](https://github.com/omar04-DW/JudasFile/releases).
2. Range-le dans un dossier où il restera, puis lance-le.
3. Windows affiche sans doute « Windows a protégé votre ordinateur » : le programme n'a pas de signature payante. Si le fichier vient bien de cette page, clique sur **Informations complémentaires**, puis **Exécuter quand même**.
4. Choisis tes dossiers et pose tes leurres.

La fenêtre peut être fermée : JudasFile continue à côté de l'horloge.

Tu peux aussi le construire toi-même avec [Rust](https://rustup.rs) : `cargo build --release`.

**Pour le supprimer :** dans les réglages, coupe « Démarrer avec Windows », clique sur « Retirer tous les leurres », quitte, puis efface le programme.

## Vie privée et sécurité

- **Rien ne sort de ton ordinateur.** Aucune connexion à Internet.
- **Les leurres ne contiennent aucune vraie donnée.** Tout est inventé au hasard.
- **Tes documents ne sont jamais lus.** JudasFile surveille seulement les fichiers qu'il a écrits, et n'efface que ceux-là.
- **La fausse attaque ne peut pas s'échapper.** Son dossier est calculé, pas choisi, et elle ne touche que les fichiers de sa liste.

## Limites à connaître

- **Ce n'est pas un antivirus, ni une sauvegarde.** C'est une alarme en plus.
- **Un ransomware qui commence par un dossier sans leurre** abîmera des fichiers avant d'être pris.
- **Un programme lancé en administrateur a plus de droits que JudasFile.** Il ne peut pas être figé, et tu es prévenu seulement s'il abîme un leurre. Même chose pour un pilote malveillant.
- **Un programme signé a droit au doute.** Il est figé au troisième leurre, ou dès qu'il en abîme un.
- **Un antivirus peut se méfier de JudasFile**, car il met des programmes en pause. Ne coupe jamais ton antivirus pour lui.
- L'interface est en français.

## Comment ça marche

```text
Un programme ouvre un leurre
   ▼
Windows le fait patienter et prévient JudasFile
   ▼
guard.rs      cherche qui attend, et le prouve
   ▼
culprit.rs    signature, commande, parents
   ▼
verdict.rs    score et preuves
   ▼
app.rs        fige, relance ou arrête selon ta décision
   ├── store.rs     affaires et journal scellé
   ├── tray.rs      icône et notifications
   └── server.rs    fenêtre 3D, visible seulement sur cet ordinateur
```

Quelques choix techniques, expliqués simplement :

- **Comment arrêter un programme avant qu'il lise ?** Windows a une fonction appelée *oplock* : « préviens-moi avant de laisser quelqu'un d'autre ouvrir ce fichier ». Pendant ce temps, l'autre programme attend. JudasFile s'en sert comme d'un piège.
- **Comment savoir qui attend ?** Windows ne le dit pas. JudasFile regarde donc tous les programmes et garde ceux qui sont bloqués en train d'ouvrir un fichier.
- **Et si deux programmes attendent en même temps ?** Il les met en pause, répond à Windows, puis regarde lequel cette réponse a libéré. C'est lui. L'autre repart aussitôt, sans être accusé à tort.
- **Comment reconnaître un fichier chiffré ?** Un texte a des répétitions, un fichier chiffré ressemble à du hasard pur. Il suffit de mesurer ce désordre.
- **Une vraie scène 3D, sans bibliothèque ni modèle.** Le poisson, l'eau, la lumière et même les sons sont calculés par le code. Sans carte graphique, l'image est plus simple et fixe.
- **Presque gratuit pour l'ordinateur.** Au repos, 9 Mo de mémoire, et aucun travail du processeur mesuré pendant 20 secondes : c'est Windows qui le réveille.

## Développement et tests

```sh
cargo build --release
cargo test --release              # leurres, score, journal, exercice
python tests/attack.py            # de vrais programmes attaquent les leurres

pip install -r tests/requirements.txt
playwright install chromium
python tests/window.py            # la fenêtre, avec le vrai programme
python tests/book.py              # le livre

python tools/icons.py             # les icônes, dessinées par la scène 3D
python tools/demo.py              # la démonstration en ligne
python tools/pictures.py          # les images et le film
python tools/guide.py             # le PDF, le livre et son animation
```

Tous les tests travaillent dans des dossiers jetables. Ils ne touchent jamais à Documents ou au Bureau.

---

## In English

JudasFile plants decoy documents among your real ones and catches the process that opens them **before its `CreateFile` call returns**, in user mode, without a driver, without administrator rights and without polling. The UI, a WebGL anglerfish whose lure is the decoy, is in French. So is the illustrated guide ([flip book](https://omar04-dw.github.io/JudasFile/), [PDF](docs/guide-utilisation.pdf)). A [simulated demo](https://omar04-dw.github.io/JudasFile/demo/) runs in the browser.

### How a process is caught

1. **Oplock as a tripwire.** Each decoy is held through an attribute-only handle with a read-write-handle opportunistic lock (`FSCTL_REQUEST_OPLOCK`) on an I/O completion port. Any other open breaks it, and the kernel parks the opener inside its own system call until the break is acknowledged.
2. **Attribution without a driver.** The break notification does not say who caused it. JudasFile snapshots every thread (`NtQuerySystemInformation`) and keeps those whose last system call (`ThreadLastSystemCall`) is `NtCreateFile`, `NtOpenFile`, `NtSetInformationFile` or `NtDeleteFile`, with no context switch between two snapshots. System call numbers are read from `ntdll` at run time.
3. **Causal proof.** Being parked is not guilt. Suspects are suspended, the break is acknowledged, and the thread released by that very acknowledgement is the visitor. Innocent bystanders are resumed.
4. **Containment.** The visitor and its descendants stay suspended, still without having read a byte. The median from break to attribution was 15 ms over six runs of the built-in exercise on the development machine.

### Technical highlights

- **Rust, zero dependency.** Win32 and NT bindings are written by hand. The build script produces the resource section and embeds the UI.
- **Explainable verdict.** Additive evidence with a sentence for each point: burst access, entropy of the noisiest 2 KB block (which catches intermittent encryption), Authenticode status including catalogs, script hosts, launch location. Mapped to MITRE ATT&CK.
- **PID reuse is handled.** A process is always identified by its PID and creation time.
- **Tamper-evident diary.** Append-only, hash-chained with SHA-256. `judasfile --journal` verifies it and sets the exit code.
- **Hardened local UI.** Loopback only, random key passed in the URL fragment, `Host` and `Origin` checks against DNS rebinding, strict CSP, text nodes only.
- **Hand-written WebGL 2 renderer.** Procedural meshes, GPU skinning, the lure as a shadow-casting point light, analytic in-scattering, HDR with bloom, lens-distorting peephole, adaptive resolution, `prefers-reduced-motion`, and a still picture on software renderers.
- **A drill that cannot escape.** The simulated ransomware computes its only folder and refuses any file that is not on the list created for it. It writes random bytes and contains no encryption.
- **Real-attack tests.** 18 scenarios run real processes against real decoys, including scrambling, renaming, deleting, child processes and innocent bystanders.

### Threat model, in short

| Threat | Outcome |
| --- | --- |
| Ransomware or stealer running as the user | Suspended on the first decoy, or on the third one if it is validly signed and has done no harm yet |
| Script host such as PowerShell | Suspended on the first decoy, and can never be marked as trusted |
| Trusted program replaced on disk | Trust is tied to its SHA-256 and stops |
| A web page calling the local UI | Rejected without the key |
| Elevated process | Cannot be suspended. Reported only if it damages a decoy |
| Kernel malware, or malware running as the user that kills JudasFile | Out of scope. Decoys changed while it was stopped are reported at the next start |

## Licence

[MIT](LICENSE)
