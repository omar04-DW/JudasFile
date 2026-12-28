//! The fake attack. A second process behaves like a ransomware, but only inside a folder that
//! JudasFile has just made for it, and only on files listed when that folder was made.
//!
//! It cannot be pointed at another folder: the place is computed, never received. It does not encrypt
//! anything either, it writes random bytes over files that contain nothing.

use crate::win;
use std::{fs, io, os::windows::process::CommandExt, path::{Path, PathBuf}, process::{Child, Command}, time::Duration};

const LIST: &str = "exercice.txt";
const HEADER: &str = "Fichier d’exercice de JudasFile. Il ne contient rien.";
const SUBJECTS: [&str; 8] = ["Cours", "Facture", "Lettre", "Notes", "Photo", "Projet", "Recette", "Voyage"];

fn folder(home: &Path) -> PathBuf {
    home.join("Exercice")
}

/// Makes the folder and its worthless files.
pub fn prepare(home: &Path) -> io::Result<(PathBuf, usize)> {
    clean(home);
    let folder = folder(home);
    fs::create_dir_all(&folder)?;
    let names: Vec<String> = SUBJECTS.iter().flat_map(|subject| (1..=5).map(move |number| format!("{subject} {number}.txt"))).collect();
    for name in &names { fs::write(folder.join(name), format!("{HEADER}\r\n").repeat(40))?; }
    fs::write(home.join(LIST), names.join("\n"))?;
    Ok((folder, names.len()))
}

fn listed(home: &Path) -> Vec<String> {
    fs::read_to_string(home.join(LIST)).map(|text| text.lines().filter(|name| !name.contains(['\\', '/', ':'])).map(String::from).collect()).unwrap_or_default()
}

pub fn lost(home: &Path) -> usize {
    listed(home).iter().filter(|name| !folder(home).join(name).exists()).count()
}

/// Removes the folder, if it is really the one of the exercise.
pub fn clean(home: &Path) {
    if home.join(LIST).is_file() {
        let _ = fs::remove_dir_all(folder(home));
        let _ = fs::remove_file(home.join(LIST));
    }
}

pub fn intruder(program: &Path, home: &Path) -> io::Result<Child> {
    // 0x08000000: no console window.
    let mut child = Command::new(program).arg("--intrus").env("JUDASFILE_HOME", home).creation_flags(0x0800_0000).spawn()?;
    // It must never outlive JudasFile.
    if let Err(error) = win::bind(&child) {
        let _ = child.kill();
        return Err(error);
    }
    Ok(child)
}

/// The life of the intruder: open each file in alphabetical order, spoil it, rename it.
pub fn attack(home: &Path) -> io::Result<()> {
    let (folder, listed) = (folder(home), listed(home));
    if listed.is_empty() { return Err(io::Error::new(io::ErrorKind::PermissionDenied, "aucun exercice en cours")); }
    let mut names: Vec<String> = fs::read_dir(&folder)?.flatten().map(|entry| entry.file_name().to_string_lossy().into_owned()).collect();
    names.sort_by_key(|name| name.to_lowercase());
    for name in names {
        let path = folder.join(&name);
        let text = fs::read(&path)?;
        // Our own worthless files, or the decoys of the exercise, which live in the same folder.
        if listed.contains(&name) && !text.starts_with(HEADER.as_bytes()) { continue; }
        fs::write(&path, win::random::<4096>())?;
        fs::rename(&path, folder.join(format!("{name}.verrou")))?;
        std::thread::sleep(Duration::from_millis(45));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_intruder_stays_in_its_folder() {
        let home = std::env::temp_dir().join(format!("judasfile-{:x}", u64::from_le_bytes(win::random())));
        fs::create_dir_all(home.join("Exercice")).unwrap();
        fs::write(home.join("précieux.txt"), "intact").unwrap();
        fs::write(home.join("Exercice").join("à moi.txt"), "intact").unwrap();
        // Without an exercise in progress, it refuses to start and nothing is cleaned.
        assert!(attack(&home).is_err());
        clean(&home);
        assert_eq!(fs::read_to_string(home.join("Exercice").join("à moi.txt")).unwrap(), "intact");
        fs::remove_dir_all(home.join("Exercice")).unwrap();

        let (folder, total) = prepare(&home).unwrap();
        assert_eq!((total, lost(&home)), (40, 0));
        attack(&home).unwrap();
        assert_eq!(lost(&home), 40);
        assert_eq!(fs::read_to_string(home.join("précieux.txt")).unwrap(), "intact");
        clean(&home);
        assert!(!folder.exists());
        fs::remove_dir_all(home).unwrap();
    }
}
