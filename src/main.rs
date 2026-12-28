//! JudasFile: decoy files that freeze the program touching them, before it reads a single byte.
#![cfg_attr(not(test), windows_subsystem = "windows")]

mod app;
mod bait;
mod culprit;
mod drill;
mod guard;
mod json;
mod report;
mod server;
mod store;
mod tray;
mod verdict;
mod win;

use json::Json;
use std::{fs, process::ExitCode};
use store::Store;

const HELP: &str = "JudasFile, des faux fichiers qui figent le programme qui y touche.

  judasfile                 démarre et ouvre la fenêtre
  judasfile --discret       démarre sans ouvrir la fenêtre
  judasfile --sans-icone    démarre sans fenêtre ni icône, jusqu’à ce qu’on l’arrête
  judasfile --journal       vérifie que le journal n’a pas été modifié
  judasfile --version       affiche la version";

fn main() -> ExitCode {
    let argument = std::env::args().nth(1).unwrap_or_default();
    let home = store::home();
    if !matches!(argument.as_str(), "" | "--discret" | "--intrus") { win::attach_console(); }
    match argument.as_str() {
        "" | "--discret" | "--sans-icone" => {}
        "--intrus" => return if drill::attack(&home).is_ok() { ExitCode::SUCCESS } else { ExitCode::FAILURE },
        "--version" => { println!("{}", env!("CARGO_PKG_VERSION")); return ExitCode::SUCCESS; }
        "--journal" => {
            let (lines, broken) = match Store::open(home) { Ok(store) => store.diary(usize::MAX), Err(error) => { eprintln!("{error}"); return ExitCode::FAILURE; } };
            return match broken {
                None => { println!("Journal intact, {} lignes", lines.len()); ExitCode::SUCCESS }
                Some(line) => { println!("Journal modifié à partir de la ligne {line}"); ExitCode::FAILURE }
            };
        }
        "--aide" | "--help" | "-h" => { println!("{HELP}"); return ExitCode::SUCCESS; }
        _ => { eprintln!("{HELP}"); return ExitCode::FAILURE; }
    }
    match run(&argument, home) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => { eprintln!("JudasFile n’a pas pu démarrer : {error}"); ExitCode::FAILURE }
    }
}

fn run(argument: &str, home: std::path::PathBuf) -> std::io::Result<()> {
    let session = home.join("session.json");
    if !win::first_instance(&win::sha256(home.to_string_lossy().to_lowercase().as_bytes())[..16]) {
        // Already running: show its window instead of starting a second guard.
        if let Some(address) = fs::read_to_string(&session).ok().and_then(|text| Json::parse(&text)).map(|json| json.get("address").text().to_string()).filter(|address| address.starts_with("http://127.0.0.1:")) {
            if argument.is_empty() { tray::show(&address); }
        }
        return Ok(());
    }
    let app = app::App::start(Store::open(home)?)?;
    let server = server::Server::start(app.clone())?;
    store::save(&session, &map! { "address": server.address(), "pid": std::process::id() }.to_string())?;
    if argument == "--sans-icone" {
        loop { std::thread::park(); }
    }
    if argument.is_empty() { tray::show(&server.address()); }
    tray::run(app.clone(), server);
    app.end_drill();
    app.store.note("stop", Json::Null);
    let _ = fs::remove_file(session);
    Ok(())
}
