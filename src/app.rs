//! Remembers the decoys and the incidents, and carries out what the person decides.

use crate::{bait::{self, Decoy}, culprit::{Kind, Program, Registry}, drill, guard::{Fact, Guard, Judge, Meeting}, json::Json, map, store::Store, verdict::{self, Deeds}, win::{self, Pid, Snapshot}};
use std::{collections::HashMap, fs, path::{Path, PathBuf}, sync::{mpsc::Sender, Arc, Condvar, Mutex, MutexGuard, OnceLock}, time::Duration};

pub type Answer = Result<Json, String>;

#[derive(Clone, Copy, PartialEq)]
enum State {
    /// The trap is being set.
    Waking,
    Armed,
    /// Somebody has it open.
    Touched,
    /// Changed or renamed: still our file, at `Placed::at`.
    Damaged,
    /// Deleted, or no longer the file we made.
    Lost,
}

struct Placed {
    decoy: Decoy,
    at: PathBuf,
    state: State,
    drill: bool,
}

struct Step {
    at: i64,
    kind: &'static str,
    decoy: String,
    text: String,
    times: u32,
}

const STEPS: [&str; 8] = ["touch", "freeze", "write", "scramble", "rename", "delete", "choice", "refused"];

struct Incident {
    id: String,
    at: i64,
    last: i64,
    program: Program,
    status: String,
    frozen: Vec<Pid>,
    steps: Vec<Step>,
    drill: bool,
    /// How long it took to find the culprit, in microseconds.
    found_in: u32,
    seen: bool,
    // The identifiers of the decoys concerned by each deed.
    touched: Vec<String>,
    changed: Vec<String>,
    scrambled: Vec<String>,
    renamed: Vec<String>,
    deleted: Vec<String>,
    fast: bool,
}

/// Documents, Bureau and so on. The tests use throwaway folders with the same names instead.
fn folders() -> Vec<(&'static str, PathBuf)> {
    match std::env::var_os("JUDASFILE_DOSSIERS") {
        Some(root) => ["Documents", "Bureau", "Images", "Téléchargements"].map(|name| (name, Path::new(&root).join(name))).into(),
        None => win::personal_folders(),
    }
}

fn add(list: &mut Vec<String>, id: &str) -> bool {
    let new = !list.iter().any(|item| item == id);
    if new { list.push(id.into()); }
    new
}

fn pids(list: &[Pid]) -> Json {
    list.iter().map(|pid| map! { "id": pid.id, "born": pid.born.to_string() }).collect::<Vec<_>>().into()
}

impl Incident {
    fn new(program: Program, drill: bool) -> Self {
        let at = win::now();
        Self { id: format!("{at}-{}", program.pid.id), at, last: at, program, status: "watched".into(), frozen: vec![], steps: vec![], drill, found_in: 0, seen: false, touched: vec![], changed: vec![], scrambled: vec![], renamed: vec![], deleted: vec![], fast: false }
    }

    fn deeds(&self) -> Deeds {
        Deeds { touched: self.touched.len(), changed: self.changed.len(), scrambled: self.scrambled.len(), renamed: self.renamed.len(), deleted: self.deleted.len(), fast: self.fast }
    }

    fn open(&self) -> bool {
        matches!(self.status.as_str(), "watched" | "frozen" | "refused")
    }

    fn step(&mut self, kind: &'static str, decoy: &str, text: String) {
        self.last = win::now();
        if let Some(same) = self.steps.iter_mut().rev().take(6).find(|step| step.kind == kind && step.decoy == decoy) {
            same.times += 1;
        } else if self.steps.len() < 200 {
            self.steps.push(Step { at: self.last, kind, decoy: decoy.into(), text, times: 1 });
        }
    }

    fn json(&self) -> Json {
        let deeds = self.deeds();
        let evidence = verdict::evidence(&self.program, &deeds);
        let score = verdict::score(&evidence);
        map! {
            "id": self.id.as_str(), "at": self.at, "last": self.last, "program": self.program.json(), "status": self.status.as_str(), "drill": self.drill, "foundIn": self.found_in, "seen": self.seen,
            "score": score, "level": verdict::level(score), "fast": self.fast, "frozen": pids(&self.frozen),
            "evidence": evidence.into_iter().map(|item| map! { "points": item.points, "title": item.title, "detail": item.detail }).collect::<Vec<_>>(),
            "techniques": verdict::techniques(&self.program, &deeds),
            "steps": self.steps.iter().map(|step| map! { "at": step.at, "kind": step.kind, "decoy": step.decoy.as_str(), "text": step.text.as_str(), "times": step.times }).collect::<Vec<_>>(),
            "touched": self.touched.clone(), "changed": self.changed.clone(), "scrambled": self.scrambled.clone(), "renamed": self.renamed.clone(), "deleted": self.deleted.clone(),
        }
    }

    fn read(json: &Json) -> Option<Self> {
        let texts = |key: &str| json.get(key).list().iter().map(|item| item.text().to_string()).collect::<Vec<_>>();
        let id = json.get("id").text().to_string();
        (!id.is_empty()).then(|| Self {
            id, at: json.get("at").number() as i64, last: json.get("last").number() as i64, program: Program::read(json.get("program")), status: json.get("status").text().into(),
            drill: json.get("drill").truth(), found_in: json.get("foundIn").number() as u32, seen: json.get("seen").truth(), fast: json.get("fast").truth(),
            frozen: json.get("frozen").list().iter().map(|pid| Pid { id: pid.get("id").number() as u32, born: pid.get("born").text().parse().unwrap_or(0) }).collect(),
            steps: json.get("steps").list().iter().filter_map(|step| Some(Step { at: step.get("at").number() as i64, kind: STEPS.iter().find(|kind| **kind == step.get("kind").text())?, decoy: step.get("decoy").text().into(), text: step.get("text").text().into(), times: step.get("times").number() as u32 })).collect(),
            touched: texts("touched"), changed: texts("changed"), scrambled: texts("scrambled"), renamed: texts("renamed"), deleted: texts("deleted"),
        })
    }
}

#[derive(Default)]
struct Drill {
    phase: &'static str,
    total: usize,
    lost: usize,
    protected: bool,
    child: Option<std::process::Child>,
}

#[derive(Default)]
struct Inner {
    /// Freeze the culprits, or only watch them.
    protect: bool,
    paused: bool,
    sound: bool,
    welcomed: bool,
    placed: Vec<Placed>,
    incidents: Vec<Incident>,
    trusted: Vec<(String, String)>,
    programs: HashMap<Pid, Program>,
    visits: u64,
    drill: Drill,
    version: u64,
}

pub struct App {
    pub store: Store,
    inner: Mutex<Inner>,
    changed: Condvar,
    guard: OnceLock<Guard>,
    registry: Registry,
    notices: Mutex<Option<Sender<(String, String)>>>,
}

const FROZEN: &str = "Windows l’a figé avant qu’il puisse continuer";

impl App {
    pub fn start(store: Store) -> std::io::Result<Arc<Self>> {
        let settings = store.settings();
        let mut inner = Inner { protect: settings.get("protect") != &Json::Bool(false), paused: settings.get("paused").truth(), sound: settings.get("sound") != &Json::Bool(false), welcomed: settings.get("welcomed").truth(), ..Inner::default() };
        inner.drill.phase = "idle";
        inner.trusted = settings.get("trusted").list().iter().map(|item| (item.get("path").text().into(), item.get("sha256").text().into())).collect();
        inner.placed = settings.get("decoys").list().iter().map(|item| {
            let path = PathBuf::from(item.get("path").text());
            Placed { at: path.clone(), state: State::Waking, drill: false, decoy: Decoy { id: item.get("id").text().into(), path, hidden: item.get("hidden").truth(), sha256: item.get("sha256").text().into(), born: item.get("born").number() as i64 } }
        }).collect();
        inner.incidents = store.incidents().iter().filter_map(Incident::read).collect();
        inner.incidents.sort_by_key(|incident| incident.at);
        let app = Arc::new(Self { store, inner: Mutex::new(inner), changed: Condvar::new(), guard: OnceLock::new(), registry: Registry::default(), notices: Mutex::new(None) });
        drill::clean(&app.store.home);
        let guard = Guard::start(Arc::new(Eyes(app.clone())))?;
        let _ = app.guard.set(guard);
        app.store.note("start", map! { "version": env!("CARGO_PKG_VERSION") });
        app.hold_all();
        let ticking = app.clone();
        std::thread::spawn(move || loop { std::thread::sleep(Duration::from_millis(ticking.tick())); });
        Ok(app)
    }

    pub fn notify(&self, channel: Sender<(String, String)>) {
        *self.notices.lock().unwrap() = Some(channel);
    }
    fn tell(&self, title: String, text: String) {
        if let Some(channel) = &*self.notices.lock().unwrap() { let _ = channel.send((title, text)); }
    }

    fn lock(&self) -> MutexGuard<'_, Inner> {
        self.inner.lock().unwrap()
    }
    fn publish(&self, inner: &mut Inner) {
        inner.version += 1;
        self.changed.notify_all();
    }
    fn save(&self, inner: &Inner) {
        let decoys: Vec<Json> = inner.placed.iter().filter(|placed| !placed.drill).map(|placed| map! { "id": placed.decoy.id.as_str(), "path": placed.decoy.path.to_string_lossy().into_owned(), "hidden": placed.decoy.hidden, "sha256": placed.decoy.sha256.as_str(), "born": placed.decoy.born }).collect();
        let trusted: Vec<Json> = inner.trusted.iter().map(|(path, sha256)| map! { "path": path.as_str(), "sha256": sha256.as_str() }).collect();
        let _ = self.store.save_settings(&map! { "protect": inner.protect, "paused": inner.paused, "sound": inner.sound, "welcomed": inner.welcomed, "decoys": decoys, "trusted": trusted });
    }
    fn keep(&self, incident: &Incident) {
        let _ = self.store.save_incident(&incident.id, &incident.json());
    }
    fn guard(&self) -> &Guard {
        self.guard.get().expect("set by start, before anything else runs")
    }

    fn hold_all(&self) {
        let inner = self.lock();
        if !inner.paused { for placed in inner.placed.iter().filter(|placed| placed.state == State::Waking) { self.guard().hold(&placed.decoy); } }
    }

    // ------------------------------------------------------------ what the interface shows

    pub fn state(&self) -> (u64, Json) {
        let inner = self.lock();
        let folders: Vec<Json> = folders().into_iter().filter(|(_, path)| path.is_dir()).map(|(label, path)| map! { "label": label, "path": path.to_string_lossy().into_owned() }).collect();
        let decoys: Vec<Json> = inner.placed.iter().map(|placed| {
            let state = match placed.state { _ if inner.paused && !placed.drill => "paused", State::Waking => "waking", State::Armed => "armed", State::Touched => "touched", State::Damaged => "damaged", State::Lost => "lost" };
            map! { "id": placed.decoy.id.as_str(), "name": placed.decoy.name(), "folder": placed.decoy.folder(), "kind": placed.decoy.extension(), "hidden": placed.decoy.hidden, "state": state, "drill": placed.drill, "born": placed.decoy.born }
        }).collect();
        let json = map! {
            "app": "judasfile", "version": env!("CARGO_PKG_VERSION"), "now": win::now(), "protect": inner.protect, "paused": inner.paused, "sound": inner.sound, "welcomed": inner.welcomed, "startup": win::starts_with_windows(), "home": self.store.home.to_string_lossy().into_owned(),
            "folders": folders, "decoys": decoys, "visits": inner.visits,
            "incidents": inner.incidents.iter().rev().take(60).map(Incident::json).collect::<Vec<_>>(),
            "trusted": inner.trusted.iter().map(|(path, _)| path.as_str()).collect::<Vec<_>>(),
            "drill": map! { "phase": inner.drill.phase, "total": inner.drill.total, "lost": inner.drill.lost, "protected": inner.drill.protected },
        };
        (inner.version, json)
    }

    /// Waits for something new, at most a few seconds.
    pub fn wait(&self, version: u64) -> bool {
        let inner = self.lock();
        let (inner, _) = self.changed.wait_timeout_while(inner, Duration::from_secs(10), |inner| inner.version == version).unwrap();
        inner.version != version
    }

    pub fn incident(&self, id: &str) -> Option<Json> {
        self.lock().incidents.iter().find(|incident| incident.id == id).map(Incident::json)
    }

    pub fn summary(&self) -> (usize, usize, bool) {
        let inner = self.lock();
        (inner.placed.iter().filter(|placed| placed.state == State::Armed).count(), inner.incidents.iter().filter(|incident| incident.status == "frozen").count(), inner.paused)
    }

    // ------------------------------------------------------------ what the person decides

    pub fn plant(&self, folder: &Path, count: usize, hidden: bool) -> Answer {
        let folder = fs::canonicalize(folder).map_err(|_| "Ce dossier n’existe pas")?;
        let folder = PathBuf::from(folder.to_string_lossy().trim_start_matches(r"\\?\"));
        let place = folder.to_string_lossy().to_lowercase();
        let system = ["SystemRoot", "ProgramFiles", "ProgramFiles(x86)", "ProgramData"].iter().filter_map(|name| std::env::var(name).ok()).any(|root| place.starts_with(&root.to_lowercase()));
        if system || folder.parent().is_none() { return Err("Ce dossier appartient à Windows. Choisis un dossier où tu ranges tes propres fichiers".into()); }
        if folder.starts_with(&self.store.home) { return Err("Ce dossier appartient à JudasFile".into()); }
        if self.lock().placed.len() + count > 300 { return Err("300 leurres au maximum".into()); }
        let planted = bait::plant(&folder, count.clamp(1, 12), hidden).map_err(|error| format!("Impossible d’écrire dans ce dossier : {error}"))?;
        self.store.note("plant", map! { "folder": folder.to_string_lossy().into_owned(), "count": planted.len() });
        let mut inner = self.lock();
        for decoy in planted {
            if !inner.paused { self.guard().hold(&decoy); }
            inner.placed.push(Placed { at: decoy.path.clone(), decoy, state: State::Waking, drill: false });
        }
        inner.welcomed = true;
        self.save(&inner);
        self.publish(&mut inner);
        Ok(Json::Null)
    }

    /// Takes the decoys away, and leaves everything else in the folder alone.
    pub fn uproot(&self, chosen: impl Fn(&str, &str) -> bool) -> Answer {
        let mut taken = vec![];
        {
            let mut inner = self.lock();
            let all = std::mem::take(&mut inner.placed);
            for placed in all { if !placed.drill && chosen(&placed.decoy.id, &placed.decoy.folder()) { taken.push(placed) } else { inner.placed.push(placed) } }
            self.save(&inner);
            self.publish(&mut inner);
        }
        self.guard().release(taken.iter().map(|placed| placed.decoy.id.clone()).collect());
        let mut stuck = 0;
        for placed in taken.iter().filter(|placed| placed.state != State::Lost) {
            // Without the guard, make sure that this is still the file we wrote.
            let ours = placed.state == State::Damaged || fs::read(&placed.at).map_or(true, |data| win::sha256(&data) == placed.decoy.sha256);
            if ours && bait::remove(&placed.at).is_err() { stuck += 1; }
        }
        self.store.note("uproot", map! { "count": taken.len() });
        if stuck > 0 { Err(format!("{stuck} leurre(s) encore ouverts par un programme. Supprime-les à la main plus tard")) } else { Ok(Json::Null) }
    }

    /// Replaces every damaged decoy.
    pub fn repair(&self) -> Answer {
        let broken: Vec<(Decoy, Option<PathBuf>)> = self.lock().placed.iter().filter(|placed| !placed.drill && matches!(placed.state, State::Damaged | State::Lost)).map(|placed| (placed.decoy.clone(), (placed.state == State::Damaged).then(|| placed.at.clone()))).collect();
        self.guard().release(broken.iter().map(|(decoy, _)| decoy.id.clone()).collect());
        let mut problem = None;
        for (decoy, at) in broken {
            let fresh = at.map_or(Ok(()), |at| bait::remove(&at)).and_then(|()| bait::rebuild(&decoy));
            let mut inner = self.lock();
            let Some(placed) = inner.placed.iter_mut().find(|placed| placed.decoy.id == decoy.id) else { continue };
            match fresh {
                Ok(fresh) => {
                    *placed = Placed { at: fresh.path.clone(), decoy: fresh, state: State::Waking, drill: false };
                    if !inner.paused { self.guard().hold(&inner.placed.iter().find(|placed| placed.decoy.id == decoy.id).expect("just written").decoy); }
                }
                Err(error) => problem = Some(format!("Un leurre n’a pas pu être refait : {error}")),
            }
            self.save(&inner);
            self.publish(&mut inner);
        }
        problem.map_or(Ok(Json::Null), Err)
    }

    pub fn decide(&self, id: &str, choice: &str) -> Answer {
        let (frozen, program, drill) = {
            let inner = self.lock();
            let incident = inner.incidents.iter().find(|incident| incident.id == id).ok_or("Cette affaire n’existe plus")?;
            (incident.frozen.clone(), incident.program.clone(), incident.drill)
        };
        let (status, text) = match choice {
            "kill" => {
                let all = if frozen.is_empty() { vec![program.pid] } else { frozen.clone() };
                for pid in all { win::kill(pid).or_else(|error| if win::alive(pid) { Err(format!("Windows refuse d’arrêter ce programme : {error}")) } else { Ok(()) })?; }
                ("killed", "Tu l’as arrêté")
            }
            "release" => {
                for pid in &frozen { win::resume(*pid).or_else(|_| if win::alive(*pid) { Err("Windows refuse de relancer ce programme".to_string()) } else { Ok(()) })?; }
                ("released", "Tu l’as laissé repartir")
            }
            "trust" => {
                if program.kind == Kind::Interpreter { return Err("Ce programme peut lancer n’importe quel script : lui faire confiance ouvrirait la porte à tous".into()); }
                let data = fs::read(&program.path).map_err(|_| "Le programme n’est plus à sa place")?;
                self.lock().trusted.push((program.path.clone(), win::sha256(&data)));
                for pid in &frozen { let _ = win::resume(*pid); }
                ("trusted", "Tu lui fais confiance")
            }
            _ => return Err("Choix inconnu".into()),
        };
        {
            let mut inner = self.lock();
            if let Some(incident) = inner.incidents.iter_mut().find(|incident| incident.id == id) {
                incident.status = status.into();
                incident.frozen.clear();
                incident.seen = true;
                incident.step("choice", "", text.into());
                self.keep(incident);
            }
            self.save(&inner);
            self.publish(&mut inner);
        }
        self.store.note("choice", map! { "incident": id, "choice": choice, "program": program.path.as_str() });
        if drill { self.end_drill(); return Ok(Json::Null); }
        // Give a stopped program the time to let go of the files.
        std::thread::sleep(Duration::from_millis(150));
        if choice == "kill" { self.repair() } else { Ok(Json::Null) }
    }

    pub fn distrust(&self, path: &str) -> Answer {
        let mut inner = self.lock();
        inner.trusted.retain(|(known, _)| known != path);
        self.save(&inner);
        self.publish(&mut inner);
        Ok(Json::Null)
    }

    pub fn configure(&self, wanted: &Json) -> Answer {
        let mut let_go = vec![];
        let mut hold = false;
        {
            let mut inner = self.lock();
            for (key, change) in [("protect", 0), ("sound", 1), ("welcomed", 2), ("paused", 3), ("startup", 4)] {
                let Json::Bool(value) = *wanted.get(key) else { continue };
                match change {
                    0 => inner.protect = value,
                    1 => inner.sound = value,
                    2 => inner.welcomed = value,
                    3 if value != inner.paused => {
                        inner.paused = value;
                        for placed in inner.placed.iter_mut().filter(|placed| !placed.drill && matches!(placed.state, State::Armed | State::Touched | State::Waking)) {
                            placed.state = State::Waking;
                            let_go.push(placed.decoy.id.clone());
                        }
                        hold = !value;
                    }
                    4 => win::start_with_windows(value).map_err(|error| format!("Windows a refusé : {error}"))?,
                    _ => {}
                }
                if key != "welcomed" { self.store.note("setting", map! { "name": key, "value": value }); }
            }
            self.save(&inner);
            self.publish(&mut inner);
        }
        if hold { self.hold_all(); } else if !let_go.is_empty() { self.guard().release(let_go); }
        Ok(Json::Null)
    }

    pub fn seen(&self, id: &str) -> Answer {
        let mut inner = self.lock();
        if let Some(incident) = inner.incidents.iter_mut().find(|incident| incident.id == id && !incident.seen) {
            incident.seen = true;
            self.keep(incident);
            self.publish(&mut inner);
        }
        Ok(Json::Null)
    }

    /// Closed incidents only: a frozen program must not be forgotten.
    pub fn forget(&self) -> Answer {
        let mut inner = self.lock();
        inner.incidents.retain(|incident| incident.open() || self.store.forget_incident(&incident.id).is_err());
        self.publish(&mut inner);
        Ok(Json::Null)
    }

    // ------------------------------------------------------------ the fake attack

    pub fn start_drill(self: &Arc<Self>) -> Answer {
        if matches!(self.lock().drill.phase, "preparing" | "running") { return Err("Une fausse attaque est déjà en cours".into()); }
        if self.lock().paused { return Err("Réveille d’abord les leurres : la surveillance est en pause".into()); }
        self.end_drill();
        let (folder, total) = drill::prepare(&self.store.home).map_err(|error| format!("Impossible de préparer l’exercice : {error}"))?;
        let decoys = bait::plant(&folder, 3, false).map_err(|error| error.to_string())?;
        {
            let mut inner = self.lock();
            inner.drill = Drill { phase: "preparing", total, lost: 0, protected: inner.protect, child: None };
            for decoy in decoys {
                self.guard().hold(&decoy);
                inner.placed.push(Placed { at: decoy.path.clone(), decoy, state: State::Waking, drill: true });
            }
            self.publish(&mut inner);
        }
        let app = self.clone();
        std::thread::spawn(move || {
            let ready = |app: &Self| app.lock().placed.iter().filter(|placed| placed.drill).all(|placed| placed.state == State::Armed);
            for _ in 0..100 { if ready(&app) { break; } std::thread::sleep(Duration::from_millis(50)); }
            // Time to look at the decoys before the show.
            std::thread::sleep(Duration::from_millis(900));
            let child = std::env::current_exe().and_then(|program| drill::intruder(&program, &app.store.home));
            let mut inner = app.lock();
            inner.drill.phase = if child.is_ok() { "running" } else { "idle" };
            inner.drill.child = child.ok();
            app.store.note("drill", map! { "files": total, "protect": inner.protect });
            app.publish(&mut inner);
        });
        Ok(Json::Null)
    }

    pub fn end_drill(&self) {
        let ids: Vec<String> = {
            let mut inner = self.lock();
            if let Some(mut child) = inner.drill.child.take() { let _ = child.kill(); let _ = child.wait(); }
            let ids = inner.placed.iter().filter(|placed| placed.drill).map(|placed| placed.decoy.id.clone()).collect();
            inner.placed.retain(|placed| !placed.drill);
            if inner.drill.phase == "running" { inner.drill.phase = "done"; }
            for incident in inner.incidents.iter_mut().filter(|incident| incident.drill && incident.open()) {
                incident.status = "gone".into();
                incident.frozen.clear();
                self.keep(incident);
            }
            self.publish(&mut inner);
            ids
        };
        self.guard().release(ids);
        drill::clean(&self.store.home);
    }

    // ------------------------------------------------------------ the clock

    /// Notices the programs that ended by themselves. Returns the time to sleep.
    fn tick(&self) -> u64 {
        let mut inner = self.lock();
        let running = inner.drill.phase == "running";
        let mut news = false;
        if running {
            let lost = drill::lost(&self.store.home);
            news |= lost != inner.drill.lost;
            inner.drill.lost = lost;
            if inner.drill.child.as_mut().is_some_and(|child| matches!(child.try_wait(), Ok(Some(_)))) {
                inner.drill.phase = "done";
                news = true;
            }
        }
        for incident in inner.incidents.iter_mut().filter(|incident| incident.open() && incident.program.pid.id != 0) {
            if !win::alive(incident.program.pid) && win::now() - incident.last > 400 {
                incident.status = "gone".into();
                incident.frozen.clear();
                self.keep(incident);
                news = true;
            }
        }
        if news { self.publish(&mut inner); }
        if running { 80 } else { 1_000 }
    }

    // ------------------------------------------------------------ helpers of the judge

    fn trusted(&self, program: &Program) -> bool {
        let known: Vec<String> = self.lock().trusted.iter().filter(|(path, _)| path.eq_ignore_ascii_case(&program.path)).map(|(_, sha256)| sha256.clone()).collect();
        !known.is_empty() && fs::read(&program.path).is_ok_and(|data| known.contains(&win::sha256(&data)))
    }

    /// Stops the program and everything it has started. `caught` means that it is stopped already.
    fn freeze(incident: &mut Incident, snapshot: &Snapshot, caught: bool) {
        let mut family = vec![incident.program.pid];
        let mut index = 0;
        while index < family.len() {
            let parent = family[index];
            family.extend(snapshot.running.iter().filter(|process| process.parent == parent.id && process.pid.born >= parent.born && process.pid.id != std::process::id() && process.pid != parent).map(|process| process.pid));
            index += 1;
        }
        for pid in family { if !incident.frozen.contains(&pid) && (caught && pid == incident.program.pid || win::suspend(pid).is_ok()) { incident.frozen.push(pid); } }
        let caught = incident.frozen.contains(&incident.program.pid);
        incident.status = if caught { "frozen" } else { "refused" }.into();
        if caught { incident.step("freeze", "", FROZEN.into()) } else { incident.step("refused", "", "Windows a refusé de le figer : il a plus de droits que JudasFile".into()) }
    }

    /// The incident of this program, or a new one. An incident that was closed stays closed.
    fn case<'a>(inner: &'a mut Inner, program: &Program, drill: bool) -> &'a mut Incident {
        let index = inner.incidents.iter().rposition(|incident| incident.program.pid == program.pid && (incident.open() || win::now() - incident.last < 1_500)).unwrap_or_else(|| {
            inner.incidents.push(Incident::new(program.clone(), drill));
            inner.incidents.len() - 1
        });
        &mut inner.incidents[index]
    }

    fn after(self: &Arc<Self>, id: String, first: bool) {
        // Slow work, done once the visitor has been answered.
        let app = self.clone();
        std::thread::spawn(move || {
            let path = app.lock().incidents.iter().find(|incident| incident.id == id).filter(|incident| incident.program.sha256.is_empty()).map(|incident| incident.program.path.clone());
            let sha256 = path.and_then(|path| fs::read(path).ok()).map(|data| win::sha256(&data));
            let mut inner = app.lock();
            let Some(incident) = inner.incidents.iter_mut().find(|incident| incident.id == id) else { return };
            if let Some(sha256) = sha256 { incident.program.sha256 = sha256; }
            app.keep(incident);
            if first {
                let (frozen, drill) = (incident.status == "frozen", incident.drill);
                let name = if drill { "Faux ransomware".into() } else { incident.program.name.clone() };
                app.store.note("incident", map! { "incident": id.as_str(), "program": incident.program.path.as_str(), "command": incident.program.command.as_str(), "status": incident.status.as_str() });
                let title = if drill { "Exercice : l’intrus a mordu" } else if frozen { "Un programme a mordu, il est figé" } else { "Un programme a touché un faux fichier" };
                app.tell(title.into(), format!("{name}. {}", if frozen { "Il ne peut plus rien faire. Ouvre JudasFile pour décider." } else { "Ouvre JudasFile pour voir ce qu’il a fait." }));
            }
            app.publish(&mut inner);
        });
    }
}

/// What the guard calls.
struct Eyes(Arc<App>);

impl Judge for Eyes {
    fn protects(&self) -> bool {
        self.0.lock().protect
    }
    fn touched(&self, decoy: &str, visitors: &[Pid], meeting: Meeting) -> bool {
        self.0.touched(decoy, visitors, &meeting)
    }
    fn fact(&self, decoy: &str, fact: Fact, visitors: &[Pid]) {
        self.0.fact(decoy, fact, visitors);
    }
}

impl App {
    fn touched(self: &Arc<Self>, id: &str, visitors: &[Pid], meeting: &Meeting) -> bool {
        let mut keep = false;
        // An invisible visitor is almost always the antivirus. Its visit is only counted, but if the
        // file changes afterwards, `fact` opens an incident without a name.
        if visitors.is_empty() { self.lock().visits += 1; }
        for pid in visitors {
            let program = self.registry.identify(*pid, meeting.snapshot);
            let welcome = program.kind == Kind::Household || self.trusted(&program);
            let mut inner = self.lock();
            if inner.programs.len() > 256 { inner.programs.clear(); }
            inner.programs.insert(program.pid, program.clone());
            let protect = inner.protect;
            let Some(placed) = inner.placed.iter_mut().find(|placed| placed.decoy.id == id) else { return false };
            if placed.state == State::Armed { placed.state = State::Touched; }
            let (name, drill) = (placed.decoy.name(), placed.drill);
            if welcome || !meeting.sure {
                inner.visits += 1;
                continue;
            }
            let incident = Self::case(&mut inner, &program, drill);
            let first = incident.touched.is_empty();
            let new = add(&mut incident.touched, id);
            incident.fast |= new && !first && win::now() - incident.last < 2_000;
            incident.step("touch", &name, format!("A voulu ouvrir « {name} »"));
            if first { incident.found_in = meeting.took.as_micros() as u32; }
            if protect && incident.status == "watched" && verdict::must_freeze(&program, &incident.deeds()) {
                Self::freeze(incident, meeting.snapshot, meeting.caught);
                keep = meeting.caught;
            }
            let incident = incident.id.clone();
            self.publish(&mut inner);
            drop(inner);
            self.after(incident, first);
        }
        keep
    }

    fn fact(self: &Arc<Self>, id: &str, fact: Fact, visitors: &[Pid]) {
        let mut inner = self.lock();
        let programs: Vec<Program> = visitors.iter().filter_map(|pid| inner.programs.get(pid).cloned()).collect();
        let protect = inner.protect;
        let Some(placed) = inner.placed.iter_mut().find(|placed| placed.decoy.id == id) else { return };
        let (name, drill) = (placed.decoy.name(), placed.drill);
        match &fact {
            Fact::Armed => if matches!(placed.state, State::Waking | State::Touched) { placed.state = State::Armed },
            Fact::Writing => {}
            Fact::Changed { .. } => placed.state = State::Damaged,
            Fact::Renamed { to } => { placed.at = to.clone(); placed.state = State::Damaged; }
            Fact::Deleted | Fact::ChangedWhileAway => placed.state = State::Lost,
        }
        if fact == Fact::ChangedWhileAway {
            self.store.note("away", map! { "decoy": name.as_str() });
            self.tell("Un leurre a changé pendant ton absence".into(), format!("« {name} » n’est plus celui que JudasFile avait posé."));
        }
        if matches!(fact, Fact::Armed | Fact::ChangedWhileAway) { self.publish(&mut inner); return; }
        let mut touched = vec![];
        for program in if programs.is_empty() { vec![hidden()] } else { programs } {
            let incident = Self::case(&mut inner, &program, drill);
            let first = incident.steps.is_empty();
            let (kind, text) = match &fact {
                Fact::Writing => ("write", format!("Écrit dans « {name} »")),
                Fact::Changed { readable, noise } => {
                    add(&mut incident.changed, id);
                    if !readable { add(&mut incident.scrambled, id); }
                    if *readable { ("write", format!("A changé le contenu de « {name} »")) } else { ("scramble", format!("A rendu « {name} » illisible : désordre de {} sur 8, comme un fichier chiffré", format!("{noise:.1}").replace('.', ","))) }
                }
                Fact::Renamed { to } => { add(&mut incident.renamed, id); ("rename", format!("A renommé « {name} » en « {} »", to.file_name().unwrap_or_default().to_string_lossy())) }
                _ => { add(&mut incident.deleted, id); ("delete", format!("A supprimé « {name} »")) }
            };
            incident.step(kind, &name, text);
            if protect && program.pid.id != 0 && incident.status == "watched" && verdict::must_freeze(&program, &incident.deeds()) { Self::freeze(incident, &win::snapshot(false), false); }
            touched.push((incident.id.clone(), first));
        }
        self.publish(&mut inner);
        drop(inner);
        for (id, first) in touched { self.after(id, first); }
    }
}

fn hidden() -> Program {
    Program { pid: Pid { id: 0, born: 0 }, name: "Programme caché".into(), path: String::new(), command: String::new(), kind: Kind::Unknown, signer: String::new(), elevated: true, parents: vec![], sha256: String::new() }
}
