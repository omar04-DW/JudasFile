//! What stays on the disk: the settings, the incidents, and a diary where each line seals the
//! previous one, so that a line changed or removed later is noticed.

use crate::{json::Json, map, win};
use std::{fs, io::{self, Write}, path::{Path, PathBuf}, sync::Mutex};

pub struct Store {
    pub home: PathBuf,
    last: Mutex<(u64, String)>,
}

/// Where everything is kept. `JUDASFILE_HOME` lets the tests live somewhere else.
pub fn home() -> PathBuf {
    std::env::var_os("JUDASFILE_HOME").map(PathBuf::from).unwrap_or_else(|| PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap_or_default()).join("JudasFile"))
}

/// Written next to the old file, then swapped: a power cut leaves one of the two, never half of one.
pub fn save(path: &Path, text: &str) -> io::Result<()> {
    let draft = path.with_extension("nouveau");
    fs::write(&draft, text)?;
    fs::rename(&draft, path)
}

fn seal(number: u64, previous: &str, at: f64, kind: &str, data: &Json) -> String {
    win::sha256(format!("{number}\n{previous}\n{at}\n{kind}\n{data}").as_bytes())
}

fn files(folder: &Path) -> Vec<PathBuf> {
    fs::read_dir(folder).map(|entries| entries.flatten().map(|entry| entry.path()).filter(|path| path.extension().is_some_and(|kind| kind == "json")).collect()).unwrap_or_default()
}

impl Store {
    pub fn open(home: PathBuf) -> io::Result<Self> {
        fs::create_dir_all(home.join("affaires"))?;
        let last = fs::read_to_string(home.join("journal.jsonl")).ok().and_then(|text| {
            let line = Json::parse(text.lines().last()?)?;
            Some((line.get("n").number() as u64, line.get("seal").text().to_string()))
        }).unwrap_or_default();
        Ok(Self { home, last: Mutex::new(last) })
    }

    pub fn settings(&self) -> Json {
        fs::read_to_string(self.home.join("reglages.json")).ok().and_then(|text| Json::parse(&text)).unwrap_or_default()
    }
    pub fn save_settings(&self, settings: &Json) -> io::Result<()> {
        save(&self.home.join("reglages.json"), &settings.to_string())
    }

    pub fn incidents(&self) -> Vec<Json> {
        files(&self.home.join("affaires")).iter().filter_map(|path| Json::parse(&fs::read_to_string(path).ok()?)).collect()
    }
    pub fn save_incident(&self, id: &str, incident: &Json) -> io::Result<()> {
        save(&self.home.join("affaires").join(format!("{id}.json")), &incident.to_string())
    }
    pub fn forget_incident(&self, id: &str) -> io::Result<()> {
        fs::remove_file(self.home.join("affaires").join(format!("{id}.json")))
    }

    pub fn note(&self, kind: &str, data: Json) {
        let mut last = self.last.lock().unwrap();
        let (number, at) = (last.0 + 1, win::now() as f64);
        let seal = seal(number, &last.1, at, kind, &data);
        let line = map! { "n": number, "at": at, "kind": kind, "data": data, "previous": last.1.as_str(), "seal": seal.as_str() };
        let written = fs::OpenOptions::new().create(true).append(true).open(self.home.join("journal.jsonl")).and_then(|mut file| writeln!(file, "{line}"));
        if written.is_ok() { *last = (number, seal); }
    }

    /// The last lines, most recent first, and the number of the first line that does not hold.
    pub fn diary(&self, limit: usize) -> (Vec<Json>, Option<usize>) {
        let _writing = self.last.lock().unwrap();
        let text = fs::read_to_string(self.home.join("journal.jsonl")).unwrap_or_default();
        let broken = check(&text);
        (text.lines().rev().take(limit).filter_map(Json::parse).collect(), broken)
    }
}

fn check(text: &str) -> Option<usize> {
    let mut previous = String::new();
    for (index, line) in text.lines().enumerate() {
        let line = Json::parse(line).unwrap_or_default();
        let expected = seal(index as u64 + 1, &previous, line.get("at").number(), line.get("kind").text(), line.get("data"));
        if line.get("n").number() as usize != index + 1 || line.get("previous").text() != previous || line.get("seal").text() != expected { return Some(index + 1); }
        previous = expected;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_changed_diary_is_noticed() {
        let home = std::env::temp_dir().join(format!("judasfile-{:x}", u64::from_le_bytes(win::random())));
        let store = Store::open(home.clone()).unwrap();
        for number in 0..5 { store.note("essai", map! { "valeur": number }); }
        drop(store);
        // Opened again, it goes on from the last line.
        Store::open(home.clone()).unwrap().note("suite", Json::Null);
        let text = fs::read_to_string(home.join("journal.jsonl")).unwrap();
        assert_eq!((text.lines().count(), check(&text)), (6, None));
        assert_eq!(check(&text.replace("\"valeur\":2", "\"valeur\":7")), Some(3));
        let without: String = text.lines().enumerate().filter(|(index, _)| *index != 1).map(|(_, line)| format!("{line}\n")).collect();
        assert_eq!(check(&without), Some(2));
        fs::remove_dir_all(home).unwrap();
    }
}
