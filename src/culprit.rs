//! Who is this program, and how much should we worry about it?

use crate::{json::Json, map, win::{self, Pid, Signature, Snapshot}};
use std::{collections::HashMap, path::{Path, PathBuf}, sync::Mutex, time::SystemTime};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    /// Parts of Windows that open every file for a good reason: search, antivirus, previews.
    Household,
    /// Signed by a company or a person.
    Signed,
    /// Honest by itself, but runs whatever it is told: a shell, a script engine.
    Interpreter,
    Unsigned,
    /// Its signature does not match its content any more.
    Tampered,
    /// Windows refuses to say more.
    Unknown,
}

impl Kind {
    pub const ALL: [(Kind, &'static str); 6] = [(Kind::Household, "household"), (Kind::Signed, "signed"), (Kind::Interpreter, "interpreter"), (Kind::Unsigned, "unsigned"), (Kind::Tampered, "tampered"), (Kind::Unknown, "unknown")];
    pub fn code(self) -> &'static str {
        Self::ALL.iter().find(|(kind, _)| *kind == self).expect("every kind is listed").1
    }
}

#[derive(Clone, Debug)]
pub struct Program {
    pub pid: Pid,
    pub name: String,
    pub path: String,
    pub command: String,
    pub kind: Kind,
    pub signer: String,
    pub elevated: bool,
    pub parents: Vec<String>,
    pub sha256: String,
}

impl Program {
    pub fn json(&self) -> Json {
        map! {
            "pid": self.pid.id, "born": self.pid.born.to_string(), "name": self.name.as_str(), "path": self.path.as_str(), "command": self.command.as_str(),
            "kind": self.kind.code(), "signer": self.signer.as_str(), "elevated": self.elevated, "parents": self.parents.clone(), "sha256": self.sha256.as_str(),
        }
    }
    pub fn read(json: &Json) -> Self {
        let text = |key: &str| json.get(key).text().to_string();
        Self {
            pid: Pid { id: json.get("pid").number() as u32, born: text("born").parse().unwrap_or(0) },
            name: text("name"), path: text("path"), command: text("command"), signer: text("signer"), sha256: text("sha256"),
            kind: Kind::ALL.iter().find(|(_, code)| *code == json.get("kind").text()).map_or(Kind::Unknown, |(kind, _)| *kind),
            elevated: json.get("elevated").truth(),
            parents: json.get("parents").list().iter().map(|item| item.text().to_string()).collect(),
        }
    }

    /// Runs from a place where downloads and attachments land.
    pub fn strange_place(&self) -> bool {
        let path = self.path.to_lowercase();
        [r"\temp\", r"\downloads\", r"\téléchargements\", r"\users\public\", r"\$recycle.bin\", r"\appdata\roaming\"].iter().any(|place| path.contains(place))
    }
}

const INTERPRETERS: [&str; 18] = ["powershell", "pwsh", "cmd", "wscript", "cscript", "mshta", "rundll32", "regsvr32", "python", "pythonw", "py", "node", "java", "javaw", "ruby", "perl", "bash", "wmic"];
const HOUSEHOLD: [&str; 12] = ["explorer", "searchindexer", "searchprotocolhost", "searchfilterhost", "svchost", "dllhost", "runtimebroker", "smartscreen", "taskhostw", "backgroundtaskhost", "prevhost", "msmpeng"];

type Known = HashMap<(PathBuf, SystemTime, u64), Signature>;

#[derive(Default)]
pub struct Registry {
    signatures: Mutex<Known>,
}

impl Registry {
    /// Checking a signature can take a tenth of a second. The answer is kept until the program changes.
    fn signature(&self, path: &Path) -> Option<Signature> {
        let about = std::fs::metadata(path).ok()?;
        let key = (path.to_path_buf(), about.modified().ok()?, about.len());
        if let Some(known) = self.signatures.lock().unwrap().get(&key) {
            return Some(known.clone());
        }
        let found = win::signature(path);
        self.signatures.lock().unwrap().insert(key, found.clone());
        Some(found)
    }

    pub fn identify(&self, pid: Pid, snapshot: &Snapshot) -> Program {
        let find = |id: u32| snapshot.running.iter().find(|process| process.pid.id == id);
        let path = win::image(pid);
        let name = path.as_ref().and_then(|path| path.file_name()).map(|name| name.to_string_lossy().into_owned())
            .or_else(|| find(pid.id).map(|process| process.name.clone())).unwrap_or_else(|| "programme inconnu".into());
        let (kind, signer) = match path.as_deref().and_then(|path| self.signature(path).map(|signature| (path, signature))) {
            Some((path, Signature::Valid(signer))) => (kind(path, &signer), signer),
            Some((_, Signature::Broken)) => (Kind::Tampered, String::new()),
            Some((_, Signature::Missing)) => (if interpreter(&name) { Kind::Interpreter } else { Kind::Unsigned }, String::new()),
            None => (Kind::Unknown, String::new()),
        };
        // A parent must be older than its child, otherwise its number was given to somebody else.
        let (mut parents, mut child) = (vec![], find(pid.id));
        while let Some(parent) = child.and_then(|child| find(child.parent).filter(|parent| parent.pid.born <= child.pid.born && parent.pid.id != child.pid.id && parent.pid.id > 4)) {
            parents.push(parent.name.clone());
            if parents.len() == 8 { break; }
            child = Some(parent);
        }
        Program { pid, name, path: path.map(|path| path.to_string_lossy().into_owned()).unwrap_or_default(), command: win::command_line(pid).unwrap_or_default(), kind, signer, elevated: win::elevated(pid).unwrap_or(false), parents, sha256: String::new() }
    }
}

fn stem(name: &str) -> String {
    name.to_lowercase().trim_end_matches(".exe").to_string()
}

fn interpreter(name: &str) -> bool {
    let name = stem(name);
    INTERPRETERS.contains(&name.as_str()) || INTERPRETERS.contains(&name.trim_end_matches(|letter: char| letter.is_ascii_digit() || letter == '.'))
}

/// The name alone proves nothing. A part of Windows must be signed by Microsoft and live in a folder
/// that only administrators can change.
fn kind(path: &Path, signer: &str) -> Kind {
    let name = stem(&path.file_name().unwrap_or_default().to_string_lossy());
    if interpreter(&name) {
        return Kind::Interpreter;
    }
    let place = path.to_string_lossy().to_lowercase();
    let windows = std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".into()).to_lowercase();
    let data = std::env::var("ProgramData").unwrap_or_else(|_| r"C:\ProgramData".into()).to_lowercase();
    let guarded = [format!(r"{windows}\system32\"), format!(r"{windows}\explorer.exe"), format!(r"{data}\microsoft\windows defender\platform\")].iter().any(|folder| place.starts_with(folder.as_str()));
    let microsoft = signer.starts_with("Microsoft ");
    if microsoft && (guarded && HOUSEHOLD.contains(&name.as_str()) || name == "onedrive") { Kind::Household } else { Kind::Signed }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_programs_are_recognised_by_their_catalog() {
        let system = PathBuf::from(std::env::var("SystemRoot").unwrap()).join("System32");
        for (name, expected) in [("dllhost.exe", Kind::Household), ("cmd.exe", Kind::Interpreter), ("where.exe", Kind::Signed)] {
            let Signature::Valid(signer) = win::signature(&system.join(name)) else { panic!("{name} should be signed") };
            assert_eq!(kind(&system.join(name), &signer), expected, "{name} {signer}");
        }
    }

    #[test]
    fn a_borrowed_name_fools_nobody() {
        assert_eq!(kind(Path::new(r"C:\Users\x\Downloads\explorer.exe"), "Microsoft Windows"), Kind::Signed);
        assert_eq!(kind(Path::new(r"C:\Windows\explorer.exe"), "Acme"), Kind::Signed);
        assert_eq!(win::signature(&std::env::current_exe().unwrap()), Signature::Missing);
        assert!(interpreter("python3.14.exe") && interpreter("CMD.EXE") && interpreter("regsvr32.exe") && !interpreter("wordpad.exe"));
    }
}
