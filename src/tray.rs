//! The small icon next to the clock, and the notifications of Windows.

use crate::{app::App, json::Json, map, server::Server, win::{self, wide, Raw}};
use std::{mem::{size_of, zeroed}, ptr::{null, null_mut}, sync::{mpsc::{channel, Receiver}, Arc, OnceLock}};

#[repr(C)]
struct Class {
    style: u32,
    procedure: extern "system" fn(Raw, u32, usize, isize) -> isize,
    extra: [i32; 2],
    instance: Raw,
    icon: Raw,
    cursor: Raw,
    background: Raw,
    menu: *const u16,
    name: *const u16,
}

#[repr(C)]
struct Message {
    window: Raw,
    message: u32,
    wparam: usize,
    lparam: isize,
    time: u32,
    point: [i32; 2],
}

#[repr(C)]
struct Icon {
    size: u32,
    window: Raw,
    id: u32,
    flags: u32,
    callback: u32,
    icon: Raw,
    tip: [u16; 128],
    state: [u32; 2],
    text: [u16; 256],
    version: u32,
    title: [u16; 64],
    kind: u32,
    guid: [u32; 4],
    large: Raw,
}

#[link(name = "user32")]
extern "system" {
    fn RegisterClassW(class: *const Class) -> u16;
    fn CreateWindowExW(extra: u32, class: *const u16, title: *const u16, style: u32, x: i32, y: i32, w: i32, h: i32, parent: Raw, menu: Raw, instance: Raw, data: Raw) -> Raw;
    fn DefWindowProcW(window: Raw, message: u32, wparam: usize, lparam: isize) -> isize;
    fn GetMessageW(message: *mut Message, window: Raw, first: u32, last: u32) -> i32;
    fn DispatchMessageW(message: *const Message) -> isize;
    fn PostQuitMessage(code: i32);
    fn SetTimer(window: Raw, id: usize, ms: u32, callback: Raw) -> usize;
    fn LoadImageW(instance: Raw, name: usize, kind: u32, w: i32, h: i32, flags: u32) -> Raw;
    fn RegisterWindowMessageW(name: *const u16) -> u32;
    fn CreatePopupMenu() -> Raw;
    fn AppendMenuW(menu: Raw, flags: u32, id: usize, text: *const u16) -> i32;
    fn TrackPopupMenu(menu: Raw, flags: u32, x: i32, y: i32, zero: i32, window: Raw, area: Raw) -> i32;
    fn DestroyMenu(menu: Raw) -> i32;
    fn SetForegroundWindow(window: Raw) -> i32;
    fn GetCursorPos(point: *mut [i32; 2]) -> i32;
}

#[link(name = "shell32")]
extern "system" {
    fn Shell_NotifyIconW(action: u32, icon: *const Icon) -> i32;
}

#[link(name = "kernel32")]
extern "system" {
    fn GetModuleHandleW(name: *const u16) -> Raw;
}

struct Shared {
    app: Arc<App>,
    server: Arc<Server>,
    notices: std::sync::Mutex<Receiver<(String, String)>>,
    /// Explorer sends this when it restarts: the icon must be added again.
    taskbar: u32,
}

static SHARED: OnceLock<Shared> = OnceLock::new();
const CALLBACK: u32 = 0x8001;

/// Shows our page as a window of its own.
pub fn show(address: &str) {
    let opened = win::edge().is_some_and(|edge| std::process::Command::new(edge).args([&format!("--app={address}"), "--window-size=1360,880"]).spawn().is_ok());
    if !opened { win::open(address); }
}

fn copy(text: &str, target: &mut [u16]) {
    let last = target.len() - 1;
    for (place, unit) in target[..last].iter_mut().zip(text.encode_utf16()) { *place = unit; }
}

fn update(window: Raw, action: u32, notice: Option<(String, String)>) {
    let shared = SHARED.get().expect("set before the window exists");
    let (armed, frozen, paused) = shared.app.summary();
    // SAFETY: an all-zero structure is valid here, and its size is announced.
    let mut icon: Icon = unsafe { zeroed() };
    icon.size = size_of::<Icon>() as u32;
    icon.window = window;
    icon.id = 1;
    icon.flags = 1 | 2 | 4;
    icon.callback = CALLBACK;
    // SAFETY: loads an icon stored in our own program. Flag 0x8000 shares it, so it is never freed.
    icon.icon = unsafe { LoadImageW(GetModuleHandleW(null()), if frozen > 0 { 2 } else { 1 }, 1, 0, 0, 0x8000 | 0x40) };
    let tip = if frozen > 0 { "JudasFile : un programme est figé, à toi de décider".into() } else if paused { "JudasFile : en pause".into() } else if armed == 0 { "JudasFile : aucun leurre posé".into() } else { format!("JudasFile : {armed} leurres à l’affût") };
    copy(&tip, &mut icon.tip);
    if let Some((title, text)) = notice {
        icon.flags |= 0x10;
        icon.kind = 2;
        copy(&title, &mut icon.title);
        copy(&text, &mut icon.text);
    }
    // SAFETY: the structure is complete.
    unsafe { Shell_NotifyIconW(action, &icon) };
}

fn menu(window: Raw) {
    let shared = SHARED.get().expect("set before the window exists");
    let paused = shared.app.summary().2;
    // SAFETY: the menu is destroyed after use. The window must be in front, or the menu would stay open.
    let choice = unsafe {
        let menu = CreatePopupMenu();
        for (id, text) in [(1, "Ouvrir JudasFile"), (2, if paused { "Reprendre la surveillance" } else { "Mettre en pause" }), (3, "Quitter")] { AppendMenuW(menu, 0, id, wide(text).as_ptr()); }
        let mut point = [0; 2];
        GetCursorPos(&mut point);
        SetForegroundWindow(window);
        let choice = TrackPopupMenu(menu, 0x100 | 0x2, point[0], point[1], 0, window, null_mut());
        DestroyMenu(menu);
        choice
    };
    match choice {
        1 => show(&shared.server.address()),
        2 => { let _ = shared.app.configure(&map! { "paused": Json::Bool(!paused) }); }
        // SAFETY: ends the loop of this thread.
        3 => unsafe { PostQuitMessage(0) },
        _ => {}
    }
}

extern "system" fn receive(window: Raw, message: u32, wparam: usize, lparam: isize) -> isize {
    let Some(shared) = SHARED.get() else {
        // SAFETY: messages that are not for us go to Windows.
        return unsafe { DefWindowProcW(window, message, wparam, lparam) };
    };
    match message {
        // A click on the icon, or on a notification.
        CALLBACK if matches!(lparam as u32 & 0xFFFF, 0x202 | 0x405) => show(&shared.server.address()),
        CALLBACK if lparam as u32 & 0xFFFF == 0x205 => menu(window),
        // The timer.
        0x113 => {
            let notice = shared.notices.lock().unwrap().try_iter().last();
            // A frozen program waits for an answer: do not let it go unnoticed.
            let urgent = notice.is_some() && shared.app.summary().1 > 0 && !shared.server.watched();
            update(window, 1, notice);
            if urgent { show(&shared.server.address()); }
        }
        // Windows is closing, or somebody asks us to leave.
        0x10 | 0x16 => unsafe { PostQuitMessage(0) },
        _ if message == shared.taskbar => update(window, 0, None),
        // SAFETY: messages that are not for us go to Windows.
        _ => return unsafe { DefWindowProcW(window, message, wparam, lparam) },
    }
    0
}

/// Runs until the person chooses to quit.
pub fn run(app: Arc<App>, server: Arc<Server>) {
    let (sender, notices) = channel();
    app.notify(sender);
    // SAFETY: standard creation of a hidden window, on the thread that reads its messages.
    unsafe {
        let _ = SHARED.set(Shared { app, server, notices: notices.into(), taskbar: RegisterWindowMessageW(wide("TaskbarCreated").as_ptr()) });
        let (name, instance) = (wide("JudasFile"), GetModuleHandleW(null()));
        let class = Class { style: 0, procedure: receive, extra: [0; 2], instance, icon: null_mut(), cursor: null_mut(), background: null_mut(), menu: null(), name: name.as_ptr() };
        RegisterClassW(&class);
        let window = CreateWindowExW(0, name.as_ptr(), name.as_ptr(), 0, 0, 0, 0, 0, null_mut(), null_mut(), instance, null_mut());
        update(window, 0, None);
        SetTimer(window, 1, 400, null_mut());
        let mut message: Message = zeroed();
        while GetMessageW(&mut message, null_mut(), 0, 0) > 0 { DispatchMessageW(&message); }
        update(window, 2, None);
    }
}
