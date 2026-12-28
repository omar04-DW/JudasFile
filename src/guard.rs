//! The trap itself.
//!
//! Every decoy is held with an "oplock", a promise Windows makes to one program: before anybody else
//! opens this file, you will be told, and the other one waits until you answer. During that pause the
//! visitor is stuck inside its own system call. We look at which thread of the computer is blocked
//! while opening a file, and that is the culprit. Nothing has been read or changed yet.

use crate::{bait, win::{self, Held, Port, Signal, Snapshot, Stamp, Waiting}};
use std::{collections::VecDeque, fs, path::{Path, PathBuf}, sync::{mpsc::{channel, Sender}, Arc, Mutex}, time::{Duration, Instant}};

#[derive(Debug, Clone, PartialEq)]
pub enum Fact {
    /// Its first write, seen by the file system at the moment it happens.
    Writing,
    /// The content is not ours any more. `readable` is false when it became noise.
    Changed { readable: bool, noise: f64 },
    Renamed { to: PathBuf },
    Deleted,
    /// Everybody has closed it, and the trap is set again.
    Armed,
    /// It was changed or removed while JudasFile was not running.
    ChangedWhileAway,
}

/// How a visitor was met.
pub struct Meeting<'a> {
    /// There is a proof that it is this one.
    pub sure: bool,
    /// It is stopped right now.
    pub caught: bool,
    pub snapshot: &'a Snapshot,
    /// The time needed to find it.
    pub took: Duration,
}

/// Decides what to do with the visitors.
pub trait Judge: Send + Sync {
    /// False when the person only wants to watch: then no program is ever stopped, even for a moment.
    fn protects(&self) -> bool;
    /// True to keep the visitor stopped.
    fn touched(&self, decoy: &str, visitors: &[win::Pid], meeting: Meeting) -> bool;
    fn fact(&self, decoy: &str, fact: Fact, visitors: &[win::Pid]);
}

enum Order {
    Hold { id: String, path: PathBuf, sha256: String },
    Drop(Vec<String>, Sender<()>),
}

struct Shared {
    port: Port,
    orders: Mutex<VecDeque<Order>>,
}

#[derive(Clone)]
pub struct Guard(Arc<Shared>);

struct Slot {
    id: String,
    path: PathBuf,
    sha256: String,
    held: Option<Held>,
    known: Stamp,
    armed: bool,
    visitors: Vec<win::Pid>,
    /// The last ones to leave. A rename is sometimes noticed just after the door has closed.
    last: (Vec<win::Pid>, Instant),
    unsettled: Instant,
    /// The number of requests the kernel still holds for this slot.
    pending: u32,
    closed: bool,
}

impl Slot {
    fn who(&self) -> Vec<win::Pid> {
        if self.visitors.is_empty() && self.last.1.elapsed() < Duration::from_secs(2) { self.last.0.clone() } else { self.visitors.clone() }
    }
}

impl Guard {
    pub fn start(judge: Arc<dyn Judge>) -> std::io::Result<Self> {
        let guard = Self(Arc::new(Shared { port: Port::new()?, orders: Mutex::default() }));
        let shared = guard.0.clone();
        std::thread::Builder::new().name("guard".into()).spawn(move || watch(&shared, &*judge))?;
        Ok(guard)
    }

    fn order(&self, order: Order) {
        self.0.orders.lock().unwrap().push_back(order);
        self.0.port.wake();
    }
    pub fn hold(&self, decoy: &bait::Decoy) {
        self.order(Order::Hold { id: decoy.id.clone(), path: decoy.path.clone(), sha256: decoy.sha256.clone() });
    }
    /// Comes back once the files are free. Touching our own decoy before that would freeze us too,
    /// so this must never be called from the guard itself, nor with a lock that the judge needs.
    pub fn release(&self, ids: Vec<String>) {
        let (done, wait) = channel();
        self.order(Order::Drop(ids, done));
        let _ = wait.recv_timeout(Duration::from_secs(5));
    }
}

fn watch(shared: &Shared, judge: &dyn Judge) {
    let calls = win::opening_calls();
    let mut slots: Vec<Slot> = vec![];
    loop {
        // While somebody is inside, a second visitor could follow without being stopped: set the trap
        // again as soon as possible. Otherwise, sleep: a break wakes us at once.
        let wait = slots.iter().filter(|slot| !slot.closed && !slot.armed).map(|slot| match slot.unsettled.elapsed().as_millis() { 0..=250 => 0, 251..=3_000 => 12, 3_001..=20_000 => 120, _ => 700 }).min().unwrap_or(2_000);
        let mut signal = shared.port.wait(wait);
        if wait == 0 && matches!(signal, Signal::Quiet) {
            // This sleep is precise. The one of the port can last fifteen times longer.
            std::thread::sleep(Duration::from_millis(1));
            signal = shared.port.wait(0);
        }
        match signal {
            Signal::Break(event) => {
                let slot = &mut slots[event.key];
                slot.pending -= 1;
                if !slot.closed && !event.replaced && slot.held.is_some() {
                    slot.unsettled = Instant::now();
                    slot.armed = false;
                    if event.level & win::WRITE != 0 {
                        meet(slot, event.key, &shared.port, event.waits.unwrap_or(0) & (win::READ | win::HANDLE), &calls, judge);
                    } else if let Some(level) = event.waits {
                        // It is about to rename or delete. The judge knows it already: let it show itself.
                        reply(slot, event.key, &shared.port, level);
                    } else if event.level != 0 {
                        judge.fact(&slot.id, Fact::Writing, &slot.who());
                    }
                }
            }
            Signal::Wake | Signal::Quiet => {}
        }
        while let Some(order) = { let next = shared.orders.lock().unwrap().pop_front(); next } {
            match order {
                Order::Hold { id, path, sha256 } => {
                    close(&mut slots, &id);
                    let slot = Slot { id, path, sha256, held: None, known: Stamp::default(), armed: false, visitors: vec![], last: (vec![], Instant::now()), unsettled: Instant::now(), pending: 0, closed: false };
                    // A place is used again only when the kernel has given back everything.
                    let key = slots.iter().position(|slot| slot.closed && slot.pending == 0).unwrap_or(slots.len());
                    if key == slots.len() { slots.push(slot) } else { slots[key] = slot }
                    begin(&mut slots[key], key, &shared.port, judge);
                }
                Order::Drop(ids, done) => {
                    for id in ids { close(&mut slots, &id); }
                    let _ = done.send(());
                }
            }
        }
        for (key, slot) in slots.iter_mut().enumerate().filter(|(_, slot)| !slot.closed && !slot.armed) {
            settle(slot, key, &shared.port, judge);
        }
    }
}

fn close(slots: &mut [Slot], id: &str) {
    for slot in slots.iter_mut().filter(|slot| slot.id == id && !slot.closed) {
        // Closing the handle also lets go of anybody who is waiting.
        slot.held = None;
        slot.closed = true;
    }
}

fn begin(slot: &mut Slot, key: usize, port: &Port, judge: &dyn Judge) {
    let intact = fs::read(&slot.path).is_ok_and(|data| win::sha256(&data) == slot.sha256);
    if !intact {
        judge.fact(&slot.id, Fact::ChangedWhileAway, &[]);
        slot.closed = true;
        return;
    }
    match Held::open(&slot.path, port, key) {
        Ok(held) => {
            slot.known = held.stamp().unwrap_or_default();
            slot.held = Some(held);
        }
        Err(_) => {
            slot.closed = true;
            judge.fact(&slot.id, Fact::ChangedWhileAway, &[]);
        }
    }
}

/// The threads that stay stuck while opening a file. Opening usually takes a few microseconds: an
/// innocent program seen in the first picture has moved before the second one.
fn stuck(calls: &[u16]) -> (Snapshot, Vec<Waiting>, Vec<Waiting>) {
    let first = win::snapshot(true);
    let second = win::snapshot(true);
    let still: Vec<Waiting> = second.waiting.iter().filter(|thread| first.waiting.contains(thread)).cloned().collect();
    let opening = still.iter().filter(|thread| thread.call.is_some_and(|call| calls.contains(&call))).cloned().collect();
    (second, opening, still.into_iter().filter(|thread| thread.call.is_none()).collect())
}

fn processes(threads: &[Waiting]) -> Vec<win::Pid> {
    let mut found = vec![];
    for thread in threads { if !found.contains(&thread.pid) { found.push(thread.pid); } }
    found
}

/// Every question of the kernel must have an answer, or the visitor would wait for ever. If Windows
/// refuses ours, closing the file is an answer that always works.
fn reply(slot: &mut Slot, key: usize, port: &Port, level: u32) {
    let Some(held) = &slot.held else { return };
    if held.answer(level) { slot.pending += 1; } else { swap(slot, key, port); }
}

/// Closes the file and holds it again. The new handle is taken before the old one is dropped, so that
/// a rename cannot slip in between. Asking for attributes only never disturbs our own promise.
fn swap(slot: &mut Slot, key: usize, port: &Port) {
    let fresh = (0..5).find_map(|_| Held::open(&slot.held.as_ref()?.path()?, port, key).ok());
    slot.held = fresh;
}

/// Somebody is standing in front of the file. Being stuck is not a proof: another program may be
/// waiting for something else at the same moment, and the real visitor may be a part of Windows that
/// we cannot see. So hold the suspects still, answer the kernel, and look at which one this answer
/// has freed. That one is the visitor, and it still has not run a single instruction.
fn meet(slot: &mut Slot, key: usize, port: &Port, level: u32, calls: &[u16], judge: &dyn Judge) {
    let since = Instant::now();
    let (mut before, mut suspects, mut silent) = stuck(calls);
    // The news can reach us before the visitor has really stopped: look again if nobody is there.
    for _ in 0..3 { if suspects.is_empty() { (before, suspects, silent) = stuck(calls); } }
    let mut still = vec![];
    if judge.protects() && !suspects.is_empty() {
        still = processes(&suspects).into_iter().filter(|pid| win::suspend(*pid).is_ok()).collect();
    }
    // Time is on our side. Those who wait for something else get it and leave this list by
    // themselves, but the visitor cannot leave before our answer.
    let mut looks = still.len().min(1);
    while looks > 0 || processes(&suspects).len() > 1 && since.elapsed().as_millis() < 250 {
        looks = 0;
        before = win::snapshot(true);
        suspects.retain(|thread| before.waiting.contains(thread));
        silent.retain(|thread| before.waiting.contains(thread));
    }
    reply(slot, key, port, level);
    let answered = Instant::now();
    let (mut moved, mut shy) = (vec![], vec![]);
    while moved.is_empty() && answered.elapsed().as_millis() < if suspects.is_empty() { 1 } else { 40 } {
        let after = win::snapshot(true);
        let gone = |threads: &[Waiting]| processes(&threads.iter().filter(|thread| !after.waiting.contains(thread)).cloned().collect::<Vec<_>>());
        moved = gone(&suspects);
        if shy.is_empty() { shy = gone(&silent); }
    }
    for pid in still.iter().filter(|pid| !moved.contains(pid)) { let _ = win::resume(*pid); }
    let sure = moved.len() == 1;
    // Nobody visible has moved: perhaps a program with more rights than us, if a single one did.
    let visitors = if moved.is_empty() && shy.len() == 1 { shy } else { moved };
    let caught = sure && still.contains(&visitors[0]);
    let keep = judge.touched(&slot.id, &visitors, Meeting { sure, caught, snapshot: &before, took: since.elapsed() });
    if !keep { for pid in visitors.iter().filter(|pid| still.contains(pid)) { let _ = win::resume(*pid); } }
    if visitors.len() == 1 && !slot.visitors.contains(&visitors[0]) { slot.visitors.push(visitors[0]); }
}

/// Looks at what the visitors did, and sets the trap again once they have left.
fn settle(slot: &mut Slot, key: usize, port: &Port, judge: &dyn Judge) {
    let visitors = slot.who();
    if slot.held.is_none() { slot.held = Held::open(&slot.path, port, key).ok(); }
    let Some(held) = &slot.held else {
        // It was there a moment ago: whoever came in has taken it away.
        judge.fact(&slot.id, Fact::Deleted, &visitors);
        slot.closed = true;
        return;
    };
    let stamp = held.stamp().unwrap_or(Stamp { gone: true, ..slot.known });
    if stamp.gone {
        judge.fact(&slot.id, Fact::Deleted, &visitors);
        slot.held = None;
        slot.closed = true;
        return;
    }
    if let Some(path) = held.path().filter(|path| !same(path, &slot.path)) {
        slot.path = path.clone();
        judge.fact(&slot.id, Fact::Renamed { to: path }, &visitors);
    }
    if stamp != slot.known {
        // Reading does not disturb our own request, because we do not ask for the exclusive one here.
        if let Ok(data) = fs::read(&slot.path) {
            slot.known = stamp;
            let sha256 = win::sha256(&data);
            if sha256 != slot.sha256 {
                slot.sha256 = sha256;
                let extension = slot.path.extension().unwrap_or_default().to_string_lossy().to_lowercase();
                let kind = KINDS.iter().find(|kind| slot.path.to_string_lossy().to_lowercase().contains(&format!(".{kind}"))).copied().unwrap_or(&extension);
                judge.fact(&slot.id, Fact::Changed { readable: bait::readable(kind, &data), noise: bait::noise(&data) }, &visitors);
            }
        }
        return;
    }
    if held.arm() {
        // Something may have happened between the last look and the new promise. Reading the file now
        // would make us wait for ourselves, so start again with a new handle.
        if held.stamp().ok() != Some(slot.known) {
            slot.pending += 1;
            swap(slot, key, port);
            return;
        }
        slot.pending += 1;
        slot.armed = true;
        if !slot.visitors.is_empty() { slot.last = (std::mem::take(&mut slot.visitors), Instant::now()); }
        judge.fact(&slot.id, Fact::Armed, &visitors);
    }
}

const KINDS: [&str; 5] = ["xlsx", "docx", "pdf", "csv", "txt"];

fn same(a: &Path, b: &Path) -> bool {
    a.to_string_lossy().to_lowercase() == b.to_string_lossy().to_lowercase()
}
