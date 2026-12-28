//! A tiny web server for our own window. It only listens on this computer, and every request that
//! says or does something needs a key that changes at each start: a web page cannot guess it.

use crate::{app::{Answer, App}, json::Json, map, report, win};
use std::{io::{self, BufRead, BufReader, Read, Write}, net::{Ipv4Addr, TcpListener, TcpStream}, path::Path, sync::{atomic::{AtomicUsize, Ordering}, Arc}, time::Duration};

include!(concat!(env!("OUT_DIR"), "/ui.rs"));

const LIMIT: u64 = 64 * 1024;
const POLICY: &str = "default-src 'none'; script-src 'self'; style-src 'self'; img-src 'self' data: blob:; font-src 'self'; connect-src 'self'; base-uri 'none'; form-action 'none'; frame-ancestors 'none'";

pub struct Server {
    pub port: u16,
    pub key: String,
    /// How many windows are looking.
    watching: AtomicUsize,
    app: Arc<App>,
}

struct Request {
    method: String,
    path: String,
    host: String,
    origin: Option<String>,
    key: String,
    body: String,
}

impl Server {
    pub fn start(app: Arc<App>) -> io::Result<Arc<Self>> {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?;
        let key = win::random::<24>().iter().map(|byte| format!("{byte:02x}")).collect();
        let server = Arc::new(Self { port: listener.local_addr()?.port(), key, watching: AtomicUsize::new(0), app });
        let serving = server.clone();
        std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let server = serving.clone();
                std::thread::spawn(move || { let _ = server.serve(stream); });
            }
        });
        Ok(server)
    }

    /// The key travels after the #, a part of the address that browsers never send anywhere.
    pub fn address(&self) -> String {
        format!("http://127.0.0.1:{}/#cle={}", self.port, self.key)
    }
    pub fn watched(&self) -> bool {
        self.watching.load(Ordering::Relaxed) > 0
    }

    fn serve(&self, stream: TcpStream) -> io::Result<()> {
        stream.set_read_timeout(Some(Duration::from_secs(5)))?;
        stream.set_write_timeout(Some(Duration::from_secs(5)))?;
        let _ = stream.set_nodelay(true);
        let mut out = stream.try_clone()?;
        let Some(request) = read(stream)? else { return send(&mut out, 400, "text/plain", b"") };
        // A hostile site can point its own name at 127.0.0.1. It cannot change these two headers.
        let own = format!("127.0.0.1:{}", self.port);
        if request.host != own || request.origin.as_ref().is_some_and(|origin| *origin != format!("http://{own}")) {
            return send(&mut out, 403, "text/plain", b"");
        }
        if !request.path.starts_with("/api/") {
            let name = if request.path == "/" { "index.html" } else { &request.path[1..] };
            return match FILES.iter().find(|(path, _, _)| *path == name) {
                Some((_, kind, data)) if request.method == "GET" => send(&mut out, 200, kind, data),
                _ => send(&mut out, 404, "text/plain", b""),
            };
        }
        // Compared through a hash, so that the time taken says nothing about the key.
        if win::sha256(request.key.as_bytes()) != win::sha256(self.key.as_bytes()) {
            return send(&mut out, 401, "application/json", br#"{"error":"Cette fenetre est perimee. Rouvre JudasFile"}"#);
        }
        if request.path == "/api/stream" { return self.stream(out); }
        let answer = if request.method == "GET" { self.look(&request.path[5..], &mut out)? } else { Some(self.act(&request.path[5..], &Json::parse(&request.body).unwrap_or_default())) };
        match answer {
            None => Ok(()),
            Some(Ok(json)) => send(&mut out, 200, "application/json", json.to_string().as_bytes()),
            Some(Err(error)) => send(&mut out, 409, "application/json", map! { "error": error }.to_string().as_bytes()),
        }
    }

    fn look(&self, path: &str, out: &mut TcpStream) -> io::Result<Option<Answer>> {
        if let Some(id) = path.strip_prefix("report/") {
            return match self.app.incident(id) {
                Some(incident) => send(out, 200, "text/html; charset=utf-8", report::page(&incident).as_bytes()).map(|()| None),
                None => Ok(Some(Err("Cette affaire n’existe plus".into()))),
            };
        }
        Ok(Some(match path {
            "state" => Ok(self.app.state().1),
            "diary" => {
                let (lines, broken) = self.app.store.diary(200);
                Ok(map! { "lines": lines, "broken": broken })
            }
            _ => Err("Adresse inconnue".into()),
        }))
    }

    fn act(&self, path: &str, body: &Json) -> Answer {
        let text = |key: &str| body.get(key).text().to_string();
        match path {
            "plant" => self.app.plant(Path::new(&text("folder")), body.get("count").number() as usize, body.get("hidden").truth()),
            "uproot" => {
                let (chosen, folder, all) = (text("id"), text("folder"), body.get("all").truth());
                self.app.uproot(|id, place| all || (!chosen.is_empty() && id == chosen) || (!folder.is_empty() && place == folder))
            }
            "pick" => Ok(map! { "folder": win::pick_folder("Où veux-tu poser des leurres ?").map(|path| path.to_string_lossy().into_owned()) }),
            "repair" => self.app.repair(),
            "drill" => self.app.start_drill(),
            "drill/end" => { self.app.end_drill(); Ok(Json::Null) }
            "decide" => self.app.decide(&text("id"), &text("choice")),
            "seen" => self.app.seen(&text("id")),
            "distrust" => self.app.distrust(&text("path")),
            "configure" => self.app.configure(body),
            "forget" => self.app.forget(),
            _ => Err("Adresse inconnue".into()),
        }
    }

    /// Sends the whole state again each time something changes. It is small, and never out of step.
    fn stream(&self, mut out: TcpStream) -> io::Result<()> {
        self.watching.fetch_add(1, Ordering::Relaxed);
        let result = (|| {
            write!(out, "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n")?;
            let mut last = None;
            loop {
                let (version, state) = self.app.state();
                if last == Some(version) { write!(out, ":\n\n")? } else { write!(out, "data: {state}\n\n")? }
                out.flush()?;
                last = Some(version);
                self.app.wait(version);
            }
        })();
        self.watching.fetch_sub(1, Ordering::Relaxed);
        result
    }
}

fn read(stream: TcpStream) -> io::Result<Option<Request>> {
    let mut reader = BufReader::new(stream.take(LIMIT));
    let mut line = String::new();
    reader.read_line(&mut line)?;
    let mut parts = line.split_whitespace();
    let (Some(method), Some(path)) = (parts.next(), parts.next()) else { return Ok(None) };
    if !path.starts_with('/') { return Ok(None); }
    let mut request = Request { method: method.into(), path: path.split('?').next().unwrap_or("/").into(), host: String::new(), origin: None, key: String::new(), body: String::new() };
    let mut length = 0;
    loop {
        let mut line = String::new();
        if reader.read_line(&mut line)? == 0 { return Ok(None); }
        let line = line.trim_end();
        if line.is_empty() { break; }
        let Some((name, value)) = line.split_once(':') else { return Ok(None) };
        let value = value.trim();
        match name.to_ascii_lowercase().as_str() {
            "host" => request.host = value.into(),
            "origin" => request.origin = Some(value.into()),
            "x-judas" => request.key = value.into(),
            "content-length" => length = value.parse().unwrap_or(LIMIT + 1),
            _ => {}
        }
    }
    if length > LIMIT / 2 { return Ok(None); }
    let mut body = vec![0; length as usize];
    reader.read_exact(&mut body)?;
    request.body = String::from_utf8(body).unwrap_or_default();
    Ok(Some(request))
}

fn send(out: &mut TcpStream, status: u16, kind: &str, body: &[u8]) -> io::Result<()> {
    let reason = match status { 200 => "OK", 400 => "Bad Request", 401 => "Unauthorized", 403 => "Forbidden", 404 => "Not Found", _ => "Conflict" };
    write!(out, "HTTP/1.1 {status} {reason}\r\nContent-Type: {kind}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nContent-Security-Policy: {POLICY}\r\nX-Content-Type-Options: nosniff\r\nReferrer-Policy: no-referrer\r\nCross-Origin-Resource-Policy: same-origin\r\nConnection: close\r\n\r\n", body.len())?;
    out.write_all(body)?;
    out.flush()
}
