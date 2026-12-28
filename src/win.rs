//! The only file that talks to Windows. Everything unsafe lives here, behind small safe functions.

use std::{ffi::c_void, io, mem::size_of, os::windows::ffi::OsStrExt, path::{Path, PathBuf}, ptr::{null, null_mut}};

pub type Raw = *mut c_void;
type Guid = [u8; 16];

#[repr(C)]
pub struct Overlapped {
    internal: usize,
    internal_high: usize,
    offset: u64,
    event: Raw,
}

impl Default for Overlapped {
    fn default() -> Self {
        Self { internal: 0, internal_high: 0, offset: 0, event: null_mut() }
    }
}

#[repr(C)]
struct OplockInput {
    version: u16,
    length: u16,
    level: u32,
    flags: u32,
}

#[repr(C)]
#[derive(Default, Clone, Copy)]
pub struct OplockOutput {
    version: u16,
    length: u16,
    original: u32,
    new: u32,
    flags: u32,
    access: u32,
    share: u16,
}

#[repr(C)]
#[derive(Default, Clone, Copy)]
struct BasicInfo {
    created: i64,
    accessed: i64,
    written: i64,
    changed: i64,
    attributes: u32,
}

#[repr(C)]
#[derive(Default, Clone, Copy)]
struct StandardInfo {
    allocated: i64,
    size: i64,
    links: u32,
    delete_pending: u8,
    directory: u8,
}

#[repr(C)]
struct FileTrust {
    size: u32,
    path: *const u16,
    file: Raw,
    subject: *const Guid,
}

#[repr(C)]
struct CatalogTrust {
    size: u32,
    version: u32,
    catalog: *const u16,
    tag: *const u16,
    member: *const u16,
    file: Raw,
    hash: *const u8,
    hash_size: u32,
    context: Raw,
    admin: Raw,
}

#[repr(C)]
struct Trust {
    size: u32,
    policy: Raw,
    sip: Raw,
    ui: u32,
    revocation: u32,
    choice: u32,
    subject: *const c_void,
    action: u32,
    state: Raw,
    url: *const u16,
    flags: u32,
    context: u32,
    settings: Raw,
}

#[repr(C)]
struct CatalogInfo {
    size: u32,
    path: [u16; 260],
}

#[repr(C)]
struct BrowseInfo {
    owner: Raw,
    root: Raw,
    name: *mut u16,
    title: *const u16,
    flags: u32,
    callback: Raw,
    param: isize,
    image: i32,
}

#[link(name = "kernel32")]
extern "system" {
    fn CreateFileW(name: *const u16, access: u32, share: u32, security: *const c_void, creation: u32, flags: u32, template: Raw) -> Raw;
    fn CloseHandle(handle: Raw) -> i32;
    fn DeviceIoControl(file: Raw, code: u32, input: *const c_void, input_size: u32, output: *mut c_void, output_size: u32, returned: *mut u32, overlapped: *mut Overlapped) -> i32;
    fn CreateIoCompletionPort(file: Raw, port: Raw, key: usize, threads: u32) -> Raw;
    fn GetQueuedCompletionStatus(port: Raw, bytes: *mut u32, key: *mut usize, overlapped: *mut *mut Overlapped, wait: u32) -> i32;
    fn PostQueuedCompletionStatus(port: Raw, bytes: u32, key: usize, overlapped: *mut Overlapped) -> i32;
    fn GetFileInformationByHandleEx(file: Raw, class: u32, output: *mut c_void, size: u32) -> i32;
    fn SetFileInformationByHandle(file: Raw, class: u32, input: *const c_void, size: u32) -> i32;
    fn GetFinalPathNameByHandleW(file: Raw, path: *mut u16, size: u32, flags: u32) -> u32;
    fn SetFileAttributesW(path: *const u16, attributes: u32) -> i32;
    fn GetFileAttributesW(path: *const u16) -> u32;
    fn OpenProcess(access: u32, inherit: i32, pid: u32) -> Raw;
    fn OpenThread(access: u32, inherit: i32, tid: u32) -> Raw;
    fn TerminateProcess(process: Raw, code: u32) -> i32;
    fn GetExitCodeProcess(process: Raw, code: *mut u32) -> i32;
    fn GetProcessTimes(process: Raw, created: *mut i64, ended: *mut i64, kernel: *mut i64, user: *mut i64) -> i32;
    fn QueryFullProcessImageNameW(process: Raw, flags: u32, path: *mut u16, size: *mut u32) -> i32;
    fn CreateJobObjectW(security: *const c_void, name: *const u16) -> Raw;
    fn SetInformationJobObject(job: Raw, class: u32, input: *const c_void, size: u32) -> i32;
    fn AssignProcessToJobObject(job: Raw, process: Raw) -> i32;
    fn CreateMutexW(security: *const c_void, owner: i32, name: *const u16) -> Raw;
    fn GetSystemTimePreciseAsFileTime(time: *mut i64);
    fn FileTimeToLocalFileTime(utc: *const i64, local: *mut i64) -> i32;
    fn FileTimeToSystemTime(time: *const i64, parts: *mut [u16; 8]) -> i32;
    fn AttachConsole(pid: u32) -> i32;
    fn GetModuleHandleW(name: *const u16) -> Raw;
    fn GetProcAddress(module: Raw, name: *const u8) -> *const u8;
}

#[link(name = "ntdll")]
extern "system" {
    fn NtQuerySystemInformation(class: u32, output: *mut c_void, size: u32, needed: *mut u32) -> i32;
    fn NtQueryInformationProcess(process: Raw, class: u32, output: *mut c_void, size: u32, needed: *mut u32) -> i32;
    fn NtQueryInformationThread(thread: Raw, class: u32, output: *mut c_void, size: u32, needed: *mut u32) -> i32;
    fn NtSuspendProcess(process: Raw) -> i32;
    fn NtResumeProcess(process: Raw) -> i32;
}

#[link(name = "bcrypt")]
extern "system" {
    fn BCryptGenRandom(algorithm: Raw, output: *mut u8, size: u32, flags: u32) -> i32;
    fn BCryptHash(algorithm: Raw, secret: *const u8, secret_size: u32, input: *const u8, input_size: u32, output: *mut u8, output_size: u32) -> i32;
}

#[link(name = "advapi32")]
extern "system" {
    fn OpenProcessToken(process: Raw, access: u32, token: *mut Raw) -> i32;
    fn GetTokenInformation(token: Raw, class: u32, output: *mut c_void, size: u32, needed: *mut u32) -> i32;
    fn RegGetValueW(root: isize, key: *const u16, value: *const u16, flags: u32, kind: *mut u32, output: *mut c_void, size: *mut u32) -> i32;
    fn RegSetKeyValueW(root: isize, key: *const u16, value: *const u16, kind: u32, input: *const c_void, size: u32) -> i32;
    fn RegDeleteKeyValueW(root: isize, key: *const u16, value: *const u16) -> i32;
}

#[link(name = "wintrust")]
extern "system" {
    fn WinVerifyTrust(window: Raw, action: *const Guid, data: *mut Trust) -> i32;
    fn WTHelperProvDataFromStateData(state: Raw) -> Raw;
    fn WTHelperGetProvSignerFromChain(data: Raw, signer: u32, counter: i32, index: u32) -> *const u8;
    fn CryptCATAdminAcquireContext2(admin: *mut Raw, subsystem: *const Guid, algorithm: *const u16, policy: *const c_void, flags: u32) -> i32;
    fn CryptCATAdminReleaseContext(admin: Raw, flags: u32) -> i32;
    fn CryptCATAdminCalcHashFromFileHandle2(admin: Raw, file: Raw, size: *mut u32, hash: *mut u8, flags: u32) -> i32;
    fn CryptCATAdminEnumCatalogFromHash(admin: Raw, hash: *const u8, size: u32, flags: u32, previous: *mut Raw) -> Raw;
    fn CryptCATCatalogInfoFromContext(catalog: Raw, info: *mut CatalogInfo, flags: u32) -> i32;
    fn CryptCATAdminReleaseCatalogContext(admin: Raw, catalog: Raw, flags: u32) -> i32;
}

#[link(name = "crypt32")]
extern "system" {
    fn CertGetNameStringW(certificate: Raw, kind: u32, flags: u32, parameter: *const c_void, name: *mut u16, size: u32) -> u32;
}

#[link(name = "shell32")]
extern "system" {
    fn SHGetKnownFolderPath(id: *const Guid, flags: u32, token: Raw, path: *mut *mut u16) -> i32;
    fn SHBrowseForFolderW(info: *mut BrowseInfo) -> Raw;
    fn SHGetPathFromIDListW(list: Raw, path: *mut u16) -> i32;
    fn ShellExecuteW(window: Raw, verb: *const u16, file: *const u16, arguments: *const u16, folder: *const u16, show: i32) -> isize;
}

#[link(name = "ole32")]
extern "system" {
    fn CoTaskMemFree(memory: Raw);
    fn CoInitializeEx(reserved: Raw, kind: u32) -> i32;
    fn CoUninitialize();
}

pub fn wide(text: impl AsRef<std::ffi::OsStr>) -> Vec<u16> {
    text.as_ref().encode_wide().chain([0]).collect()
}

fn narrow(text: &[u16]) -> String {
    let end = text.iter().position(|&unit| unit == 0).unwrap_or(text.len());
    String::from_utf16_lossy(&text[..end])
}

/// A Windows handle that closes itself.
pub struct Handle(Raw);

// SAFETY: a kernel handle is a number, valid from every thread of the process.
unsafe impl Send for Handle {}
unsafe impl Sync for Handle {}

impl Handle {
    fn new(raw: Raw) -> io::Result<Self> {
        if raw.is_null() || raw as isize == -1 { Err(io::Error::last_os_error()) } else { Ok(Self(raw)) }
    }
}

impl Drop for Handle {
    fn drop(&mut self) {
        // SAFETY: this value owns the handle.
        unsafe { CloseHandle(self.0) };
    }
}

// ---------------------------------------------------------------- time

const EPOCH: i64 = 116_444_736_000_000_000;

/// Milliseconds since 1970.
pub fn now() -> i64 {
    let mut time = 0;
    // SAFETY: writes one 64-bit value.
    unsafe { GetSystemTimePreciseAsFileTime(&mut time) };
    (time - EPOCH) / 10_000
}

/// Year, month, day, hour, minute, second, millisecond, where the person lives.
pub fn local(ms: i64) -> [u16; 7] {
    let (utc, mut local, mut parts) = (ms * 10_000 + EPOCH, 0, [0u16; 8]);
    // SAFETY: every pointer is a local variable of the right size.
    unsafe {
        FileTimeToLocalFileTime(&utc, &mut local);
        FileTimeToSystemTime(&local, &mut parts);
    }
    [parts[0], parts[1], parts[3], parts[4], parts[5], parts[6], parts[7]]
}

// ---------------------------------------------------------------- oplocks

pub const READ: u32 = 1;
pub const HANDLE: u32 = 2;
pub const WRITE: u32 = 4;
const REQUEST_OPLOCK: u32 = 0x90240;
const PENDING: i32 = 997;

/// One request waiting inside the kernel. It must not move until it comes back.
#[repr(C)]
pub struct Ticket {
    overlapped: Overlapped,
    output: OplockOutput,
    pub level: u32,
}

pub struct Break {
    pub key: usize,
    pub level: u32,
    /// The visitor waits for our answer, which may keep at most this level.
    pub waits: Option<u32>,
    /// Windows replaced this request with a newer one: nothing happened to the file.
    pub replaced: bool,
}

pub enum Signal {
    Break(Break),
    Wake,
    Quiet,
}

/// Where every held file reports.
pub struct Port(Handle);

impl Port {
    pub fn new() -> io::Result<Self> {
        // SAFETY: creates a port that belongs to no file yet.
        Handle::new(unsafe { CreateIoCompletionPort(-1isize as Raw, null_mut(), 0, 1) }).map(Self)
    }

    pub fn wake(&self) {
        // SAFETY: the port is alive as long as self.
        unsafe { PostQueuedCompletionStatus(self.0 .0, 0, 0, null_mut()) };
    }

    pub fn wait(&self, ms: u32) -> Signal {
        let (mut bytes, mut key, mut overlapped) = (0, 0, null_mut());
        // SAFETY: a returned pointer is always the first field of a Ticket leaked by `Held::ask`, given back once.
        unsafe {
            let ok = GetQueuedCompletionStatus(self.0 .0, &mut bytes, &mut key, &mut overlapped, ms);
            if overlapped.is_null() {
                return if ok != 0 { Signal::Wake } else { Signal::Quiet };
            }
            let ticket = Box::from_raw(overlapped as *mut Ticket);
            Signal::Break(Break { key, level: ticket.level, waits: (ok != 0 && ticket.output.flags & 1 != 0).then_some(ticket.output.new), replaced: ok == 0 || ticket.overlapped.internal != 0 })
        }
    }
}

/// What the file system says about a file.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Stamp {
    pub size: i64,
    pub written: i64,
    pub changed: i64,
    pub gone: bool,
}

/// A decoy we keep an eye on. The handle follows the file, even when somebody renames it.
pub struct Held(Handle);

impl Held {
    /// Asks only for attributes: nobody is ever refused because of us.
    pub fn open(path: &Path, port: &Port, key: usize) -> io::Result<Self> {
        // SAFETY: the path ends with a zero and the port is alive.
        unsafe {
            let file = Handle::new(CreateFileW(wide(path).as_ptr(), 0x80, 7, null(), 3, 0x4000_0000 | 0x0020_0000, null_mut()))?;
            if CreateIoCompletionPort(file.0, port.0 .0, key, 0).is_null() {
                return Err(io::Error::last_os_error());
            }
            Ok(Self(file))
        }
    }

    fn ask(&self, level: u32, flags: u32) -> bool {
        let input = OplockInput { version: 1, length: size_of::<OplockInput>() as u16, level, flags };
        let ticket = Box::into_raw(Box::new(Ticket { overlapped: Overlapped::default(), output: OplockOutput::default(), level }));
        // SAFETY: the ticket is leaked, so it stays in place until `Port::wait` takes it back. When the
        // kernel refuses at once there is no completion, and it is freed here.
        unsafe {
            let done = DeviceIoControl(self.0 .0, REQUEST_OPLOCK, &input as *const _ as _, size_of::<OplockInput>() as u32, &mut (*ticket).output as *mut _ as _, size_of::<OplockOutput>() as u32, null_mut(), ticket as *mut Overlapped);
            if done == 0 && io::Error::last_os_error().raw_os_error() != Some(PENDING) {
                drop(Box::from_raw(ticket));
                return false;
            }
        }
        true
    }

    /// From now on, the next program that opens this file waits for our answer.
    /// Refused while somebody else still has the file open.
    pub fn arm(&self) -> bool {
        self.ask(READ | HANDLE | WRITE, 1)
    }

    /// Lets the waiting program go on, and asks to be told what it does next.
    pub fn answer(&self, level: u32) -> bool {
        self.ask(level, 2)
    }

    pub fn stamp(&self) -> io::Result<Stamp> {
        let (mut basic, mut standard) = (BasicInfo::default(), StandardInfo::default());
        // SAFETY: both structures have the size that is announced.
        unsafe {
            if GetFileInformationByHandleEx(self.0 .0, 0, &mut basic as *mut _ as _, size_of::<BasicInfo>() as u32) == 0 || GetFileInformationByHandleEx(self.0 .0, 1, &mut standard as *mut _ as _, size_of::<StandardInfo>() as u32) == 0 {
                return Err(io::Error::last_os_error());
            }
        }
        Ok(Stamp { size: standard.size, written: basic.written, changed: basic.changed, gone: standard.delete_pending != 0 })
    }

    /// Where the file is now.
    pub fn path(&self) -> Option<PathBuf> {
        let mut buffer = vec![0u16; 1024];
        // SAFETY: the size of the buffer is announced.
        let size = unsafe { GetFinalPathNameByHandleW(self.0 .0, buffer.as_mut_ptr(), buffer.len() as u32, 0) } as usize;
        if size == 0 || size >= buffer.len() {
            return None;
        }
        let path = String::from_utf16_lossy(&buffer[..size]);
        Some(PathBuf::from(path.strip_prefix(r"\\?\").unwrap_or(&path)))
    }
}

// ---------------------------------------------------------------- processes

/// A process that cannot be confused with another one, even if Windows reuses its number.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Pid {
    pub id: u32,
    pub born: i64,
}

#[derive(Clone, Debug)]
pub struct Running {
    pub pid: Pid,
    pub parent: u32,
    pub name: String,
}

/// A thread waiting inside the kernel, and the system call it is waiting in.
#[derive(Clone, PartialEq, Debug)]
pub struct Waiting {
    pub pid: Pid,
    pub thread: u32,
    /// How many times it has run. The same number later means that it has not moved at all.
    pub turns: u32,
    /// None when Windows does not let us ask, which happens with administrator programs.
    pub call: Option<u16>,
}

pub struct Snapshot {
    pub running: Vec<Running>,
    pub waiting: Vec<Waiting>,
}

/// Every process, and every thread blocked in the kernel. Takes about four milliseconds.
pub fn snapshot(threads: bool) -> Snapshot {
    let mut buffer: Vec<u64> = vec![0; 1 << 17];
    let mut needed = 0;
    let mut result = Snapshot { running: vec![], waiting: vec![] };
    // SAFETY: the buffer is 8-byte aligned. Offsets are those of SYSTEM_PROCESS_INFORMATION on 64-bit
    // Windows, and the list is walked with the sizes written by the kernel itself.
    unsafe {
        loop {
            let status = NtQuerySystemInformation(5, buffer.as_mut_ptr() as _, (buffer.len() * 8) as u32, &mut needed);
            if status == 0 {
                break;
            }
            if status != 0xC000_0004_u32 as i32 || buffer.len() > 1 << 24 {
                return result;
            }
            buffer = vec![0; (needed as usize / 8 + 8192).max(buffer.len() * 2)];
        }
        let own = std::process::id();
        let mut at = buffer.as_ptr() as *const u8;
        loop {
            let read32 = |offset: usize| (at.add(offset) as *const u32).read();
            let read64 = |offset: usize| (at.add(offset) as *const u64).read();
            let pid = Pid { id: read64(0x50) as u32, born: read64(0x20) as i64 };
            let (length, text) = ((at.add(0x38) as *const u16).read() as usize / 2, read64(0x40) as *const u16);
            let name = if text.is_null() { String::new() } else { String::from_utf16_lossy(std::slice::from_raw_parts(text, length)) };
            result.running.push(Running { pid, parent: read64(0x58) as u32, name });
            if threads && pid.id != own && pid.id > 4 {
                for index in 0..read32(4) as usize {
                    let thread = at.add(0x100 + index * 0x50);
                    let (tid, state, reason) = ((thread.add(0x30) as *const u64).read() as u32, (thread.add(0x44) as *const u32).read(), (thread.add(0x48) as *const u32).read());
                    // State 5 is "waiting", reason 0 is "Executive": a wait started by the kernel itself.
                    if state == 5 && reason == 0 {
                        result.waiting.push(Waiting { pid, thread: tid, turns: (thread.add(0x40) as *const u32).read(), call: last_call(tid) });
                    }
                }
            }
            match read32(0) {
                0 => break,
                next => at = at.add(next as usize),
            }
        }
    }
    result
}

fn last_call(tid: u32) -> Option<u16> {
    #[repr(C, align(8))]
    struct LastCall {
        argument: u64,
        number: u16,
        rest: [u16; 3],
    }
    let mut call = LastCall { argument: 0, number: 0, rest: [0; 3] };
    // SAFETY: the structure is the one of ThreadLastSystemCall, 16 bytes on 64-bit Windows.
    unsafe {
        let thread = Handle::new(OpenThread(0x0008 | 0x0040, 0, tid)).ok()?;
        (NtQueryInformationThread(thread.0, 21, &mut call as *mut _ as _, 16, null_mut()) >= 0).then_some(call.number)
    }
}

/// The numbers of the system calls that open, rename or delete a file. They change between versions of
/// Windows, so they are read from the first instructions of ntdll: `mov r10, rcx; mov eax, number`.
pub fn opening_calls() -> Vec<u16> {
    let mut calls = vec![];
    for (name, usual) in [(&b"NtCreateFile\0"[..], 0x55), (b"NtOpenFile\0", 0x33), (b"NtSetInformationFile\0", 0x27), (b"NtDeleteFile\0", 0)] {
        // SAFETY: ntdll is always loaded, and each of its functions is longer than 8 bytes.
        let code = unsafe {
            let address = GetProcAddress(GetModuleHandleW(wide("ntdll.dll").as_ptr()), name.as_ptr());
            if address.is_null() { [0u8; 8] } else { (address as *const [u8; 8]).read_unaligned() }
        };
        if code[..4] == [0x4C, 0x8B, 0xD1, 0xB8] {
            calls.push(u16::from_le_bytes([code[4], code[5]]));
        } else if usual != 0 {
            calls.push(usual);
        }
    }
    calls
}

fn process(pid: Pid, access: u32) -> io::Result<Handle> {
    // SAFETY: plain call. The birth date is compared, because Windows reuses process numbers.
    let handle = Handle::new(unsafe { OpenProcess(access | 0x1000, 0, pid.id) })?;
    if born(&handle) == Some(pid.born) { Ok(handle) } else { Err(io::ErrorKind::NotFound.into()) }
}

fn born(process: &Handle) -> Option<i64> {
    let [mut created, mut ended, mut kernel, mut user] = [0i64; 4];
    // SAFETY: four local variables of 64 bits.
    (unsafe { GetProcessTimes(process.0, &mut created, &mut ended, &mut kernel, &mut user) } != 0).then_some(created)
}

pub fn alive(pid: Pid) -> bool {
    let mut code = 0;
    // SAFETY: one local variable.
    process(pid, 0).is_ok_and(|handle| unsafe { GetExitCodeProcess(handle.0, &mut code) } != 0 && code == 259)
}

pub fn image(pid: Pid) -> Option<PathBuf> {
    let handle = process(pid, 0).ok()?;
    let (mut buffer, mut size) = (vec![0u16; 32_768], 32_768);
    // SAFETY: the size of the buffer is announced.
    (unsafe { QueryFullProcessImageNameW(handle.0, 0, buffer.as_mut_ptr(), &mut size) } != 0).then(|| PathBuf::from(String::from_utf16_lossy(&buffer[..size as usize])))
}

pub fn command_line(pid: Pid) -> Option<String> {
    let handle = process(pid, 0).ok()?;
    let mut buffer = vec![0u64; 8_200];
    // SAFETY: the answer is a UNICODE_STRING followed by its text, both inside the buffer.
    unsafe {
        if NtQueryInformationProcess(handle.0, 60, buffer.as_mut_ptr() as _, (buffer.len() * 8) as u32, null_mut()) < 0 {
            return None;
        }
        let length = (buffer.as_ptr() as *const u16).read() as usize / 2;
        let text = buffer[1] as *const u16;
        (!text.is_null()).then(|| String::from_utf16_lossy(std::slice::from_raw_parts(text, length)))
    }
}

/// Does it run with administrator rights?
pub fn elevated(pid: Pid) -> Option<bool> {
    let handle = process(pid, 0).ok()?;
    let (mut token, mut value, mut size) = (null_mut(), 0u32, 0);
    // SAFETY: TokenElevation is one 32-bit value.
    unsafe {
        if OpenProcessToken(handle.0, 8, &mut token) == 0 {
            return None;
        }
        let token = Handle(token);
        (GetTokenInformation(token.0, 20, &mut value as *mut _ as _, 4, &mut size) != 0).then_some(value != 0)
    }
}

pub fn suspend(pid: Pid) -> io::Result<()> {
    let handle = process(pid, 0x0800)?;
    // SAFETY: the handle has the right to suspend.
    match unsafe { NtSuspendProcess(handle.0) } { 0.. => Ok(()), _ => Err(io::ErrorKind::PermissionDenied.into()) }
}

pub fn resume(pid: Pid) -> io::Result<()> {
    let handle = process(pid, 0x0800)?;
    // SAFETY: the handle has the right to resume.
    match unsafe { NtResumeProcess(handle.0) } { 0.. => Ok(()), _ => Err(io::ErrorKind::PermissionDenied.into()) }
}

pub fn kill(pid: Pid) -> io::Result<()> {
    let handle = process(pid, 0x0001)?;
    // SAFETY: the handle has the right to end the process.
    if unsafe { TerminateProcess(handle.0, 1) } != 0 { Ok(()) } else { Err(io::Error::last_os_error()) }
}

/// Ties a child to our own life: however we end, even killed, Windows ends the child too. Without
/// this, a frozen child would stay in memory for ever.
pub fn bind(child: &std::process::Child) -> io::Result<()> {
    static JOB: std::sync::OnceLock<Handle> = std::sync::OnceLock::new();
    if JOB.get().is_none() {
        // SAFETY: plain call. Nobody else has this handle, so Windows closes it when we end.
        let job = Handle::new(unsafe { CreateJobObjectW(null(), null()) })?;
        // The 144 bytes of the extended limits. The flags are the third number: end with the last handle.
        let mut limits = [0u64; 18];
        limits[2] = 0x2000;
        // SAFETY: class 9 expects exactly this size.
        if unsafe { SetInformationJobObject(job.0, 9, limits.as_ptr() as _, 144) } == 0 { return Err(io::Error::last_os_error()); }
        let _ = JOB.set(job);
    }
    let job = JOB.get().expect("just set");
    // SAFETY: both handles are open.
    if unsafe { AssignProcessToJobObject(job.0, std::os::windows::io::AsRawHandle::as_raw_handle(child) as Raw) } != 0 { Ok(()) } else { Err(io::Error::last_os_error()) }
}

// ---------------------------------------------------------------- signatures

#[derive(Clone, PartialEq, Debug)]
pub enum Signature {
    Valid(String),
    Broken,
    Missing,
}

const VERIFY: Guid = [0x6B, 0xC5, 0xAA, 0x00, 0x44, 0xCD, 0xD0, 0x11, 0x8C, 0xC2, 0x00, 0xC0, 0x4F, 0xC2, 0x95, 0xEE];

/// Who signed this program. Never uses the network. Windows signs its own programs in separate
/// catalogs, so those are searched too.
pub fn signature(path: &Path) -> Signature {
    let name = wide(path);
    let file = FileTrust { size: size_of::<FileTrust>() as u32, path: name.as_ptr(), file: null_mut(), subject: null() };
    match verify(1, &file as *const _ as _) {
        (0, signer) => Signature::Valid(signer),
        // No signature inside the file.
        (0x800B_0100, _) => catalog_signature(&name).map_or(Signature::Missing, Signature::Valid),
        _ => Signature::Broken,
    }
}

fn verify(choice: u32, subject: *const c_void) -> (u32, String) {
    // Flag 0x1000: only what is already on this computer.
    let mut trust = Trust { size: size_of::<Trust>() as u32, policy: null_mut(), sip: null_mut(), ui: 2, revocation: 0, choice, subject, action: 1, state: null_mut(), url: null(), flags: 0x1000, context: 0, settings: null_mut() };
    // SAFETY: the structures have the layout of wintrust.h, and the state is always closed.
    unsafe {
        let status = WinVerifyTrust(-1isize as Raw, &VERIFY, &mut trust) as u32;
        let mut signer = String::new();
        let data = WTHelperProvDataFromStateData(trust.state);
        if status == 0 && !data.is_null() {
            let chain = WTHelperGetProvSignerFromChain(data, 0, 0, 0);
            if !chain.is_null() && (chain.add(12) as *const u32).read() > 0 {
                let first = (chain.add(16) as *const *const u8).read();
                let certificate = (first.add(8) as *const Raw).read();
                let mut text = [0u16; 256];
                CertGetNameStringW(certificate, 4, 0, null(), text.as_mut_ptr(), 256);
                signer = narrow(&text);
            }
        }
        trust.action = 2;
        WinVerifyTrust(-1isize as Raw, &VERIFY, &mut trust);
        (status, signer)
    }
}

fn catalog_signature(name: &[u16]) -> Option<String> {
    let mut found = None;
    // SAFETY: everything that is acquired is released, on every path.
    unsafe {
        let file = Handle::new(CreateFileW(name.as_ptr(), 0x8000_0000, 7, null(), 3, 0, null_mut())).ok()?;
        for algorithm in ["SHA256", "SHA1"] {
            let mut admin = null_mut();
            if CryptCATAdminAcquireContext2(&mut admin, null(), wide(algorithm).as_ptr(), null(), 0) == 0 {
                continue;
            }
            let (mut hash, mut size) = ([0u8; 64], 64);
            if CryptCATAdminCalcHashFromFileHandle2(admin, file.0, &mut size, hash.as_mut_ptr(), 0) != 0 {
                let catalog = CryptCATAdminEnumCatalogFromHash(admin, hash.as_ptr(), size, 0, null_mut());
                if !catalog.is_null() {
                    let mut info = CatalogInfo { size: size_of::<CatalogInfo>() as u32, path: [0; 260] };
                    if CryptCATCatalogInfoFromContext(catalog, &mut info, 0) != 0 {
                        let tag = wide(hash[..size as usize].iter().map(|byte| format!("{byte:02X}")).collect::<String>());
                        let subject = CatalogTrust { size: size_of::<CatalogTrust>() as u32, version: 0, catalog: info.path.as_ptr(), tag: tag.as_ptr(), member: name.as_ptr(), file: file.0, hash: hash.as_ptr(), hash_size: size, context: null_mut(), admin };
                        if let (0, signer) = verify(2, &subject as *const _ as _) {
                            found = Some(signer);
                        }
                    }
                    CryptCATAdminReleaseCatalogContext(admin, catalog, 0);
                }
            }
            CryptCATAdminReleaseContext(admin, 0);
            if found.is_some() {
                break;
            }
        }
    }
    found
}

// ---------------------------------------------------------------- files, registry, shell

pub fn sha256(data: &[u8]) -> String {
    let mut hash = [0u8; 32];
    // SAFETY: 0x41 is the built-in SHA-256 provider, available since Windows 10.
    unsafe { BCryptHash(0x41 as Raw, null(), 0, data.as_ptr(), data.len() as u32, hash.as_mut_ptr(), 32) };
    hash.iter().map(|byte| format!("{byte:02x}")).collect()
}

pub fn random<const N: usize>() -> [u8; N] {
    let mut bytes = [0u8; N];
    // SAFETY: the size is the one of the array. Flag 2 uses the generator of the system.
    let status = unsafe { BCryptGenRandom(null_mut(), bytes.as_mut_ptr(), N as u32, 2) };
    assert!(status == 0, "Windows gave no random numbers");
    bytes
}

/// A number from 0 to `limit` - 1.
pub fn roll(limit: usize) -> usize {
    (u64::from_le_bytes(random()) % limit.max(1) as u64) as usize
}

/// Pretends that a file is as old as we want.
pub fn set_age(path: &Path, created: i64, written: i64) -> io::Result<()> {
    let info = BasicInfo { created: created * 10_000 + EPOCH, accessed: 0, written: written * 10_000 + EPOCH, changed: 0, attributes: 0 };
    // SAFETY: the structure has the size that is announced. Zero means "leave as it is".
    unsafe {
        let file = Handle::new(CreateFileW(wide(path).as_ptr(), 0x100, 7, null(), 3, 0, null_mut()))?;
        if SetFileInformationByHandle(file.0, 0, &info as *const _ as _, size_of::<BasicInfo>() as u32) == 0 { Err(io::Error::last_os_error()) } else { Ok(()) }
    }
}

/// Hidden from people, not from programs. Also keeps the file out of the Windows search index.
pub fn set_hidden(path: &Path, hidden: bool) -> io::Result<()> {
    let name = wide(path);
    // SAFETY: the path ends with a zero.
    unsafe {
        let now = GetFileAttributesW(name.as_ptr());
        let wanted = 0x2000 | if hidden { now | 2 } else { now & !2 };
        if now == u32::MAX || SetFileAttributesW(name.as_ptr(), wanted) == 0 { Err(io::Error::last_os_error()) } else { Ok(()) }
    }
}

const DESKTOP: Guid = [0x3A, 0xCC, 0xBF, 0xB4, 0x2C, 0xDB, 0x4C, 0x42, 0xB0, 0x29, 0x7F, 0xE9, 0x9A, 0x87, 0xC6, 0x41];
const DOCUMENTS: Guid = [0xD0, 0x9A, 0xD3, 0xFD, 0x8F, 0x23, 0xAF, 0x46, 0xAD, 0xB4, 0x6C, 0x85, 0x48, 0x03, 0x69, 0xC7];
const PICTURES: Guid = [0x30, 0x81, 0xE2, 0x33, 0x1E, 0x4E, 0x76, 0x46, 0x83, 0x5A, 0x98, 0x39, 0x5C, 0x3B, 0xC3, 0xBB];
const DOWNLOADS: Guid = [0x90, 0xE2, 0x4D, 0x37, 0x3F, 0x12, 0x65, 0x45, 0x91, 0x64, 0x39, 0xC4, 0x92, 0x5E, 0x46, 0x7B];

/// The folders where people keep what matters, wherever Windows or OneDrive has put them.
pub fn personal_folders() -> Vec<(&'static str, PathBuf)> {
    [("Documents", DOCUMENTS), ("Bureau", DESKTOP), ("Images", PICTURES), ("Téléchargements", DOWNLOADS)].into_iter().filter_map(|(label, id)| {
        let mut text = null_mut();
        // SAFETY: Windows allocates the text, and it is freed after being copied.
        unsafe {
            let status = SHGetKnownFolderPath(&id, 0, null_mut(), &mut text);
            let path = (status == 0 && !text.is_null()).then(|| {
                let length = (0..).take_while(|&index| *text.add(index) != 0).count();
                PathBuf::from(String::from_utf16_lossy(std::slice::from_raw_parts(text, length)))
            });
            CoTaskMemFree(text as Raw);
            path.map(|path| (label, path))
        }
    }).collect()
}

/// The folder picker of Windows.
pub fn pick_folder(title: &str) -> Option<PathBuf> {
    let (title, mut name, mut path) = (wide(title), [0u16; 260], [0u16; 260]);
    // SAFETY: both buffers have the 260 characters that these old functions expect.
    unsafe {
        let started = CoInitializeEx(null_mut(), 2) >= 0;
        let mut info = BrowseInfo { owner: null_mut(), root: null_mut(), name: name.as_mut_ptr(), title: title.as_ptr(), flags: 0x1 | 0x40, callback: null_mut(), param: 0, image: 0 };
        let list = SHBrowseForFolderW(&mut info);
        let found = !list.is_null() && SHGetPathFromIDListW(list, path.as_mut_ptr()) != 0;
        CoTaskMemFree(list);
        if started {
            CoUninitialize();
        }
        found.then(|| PathBuf::from(narrow(&path)))
    }
}

const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const USER: isize = 0x8000_0001_u32 as i32 as isize;
const MACHINE: isize = 0x8000_0002_u32 as i32 as isize;

fn registry(root: isize, key: &str, value: &str) -> Option<String> {
    let (mut buffer, mut size) = ([0u16; 1024], 2048);
    // SAFETY: the size is given in bytes. Flag 2 accepts only text.
    (unsafe { RegGetValueW(root, wide(key).as_ptr(), wide(value).as_ptr(), 2, null_mut(), buffer.as_mut_ptr() as _, &mut size) } == 0).then(|| narrow(&buffer))
}

pub fn starts_with_windows() -> bool {
    registry(USER, RUN, "JudasFile").is_some()
}

pub fn start_with_windows(wanted: bool) -> io::Result<()> {
    let (key, value) = (wide(RUN), wide("JudasFile"));
    // SAFETY: the size of the text is given in bytes, with its final zero.
    let status = unsafe {
        if wanted {
            let command = wide(format!("\"{}\" --discret", std::env::current_exe()?.display()));
            RegSetKeyValueW(USER, key.as_ptr(), value.as_ptr(), 1, command.as_ptr() as _, (command.len() * 2) as u32)
        } else {
            RegDeleteKeyValueW(USER, key.as_ptr(), value.as_ptr())
        }
    };
    if status == 0 || (!wanted && status == 2) { Ok(()) } else { Err(io::Error::from_raw_os_error(status)) }
}

/// Edge is part of Windows, and can show a page as a real window.
pub fn edge() -> Option<PathBuf> {
    [USER, MACHINE].iter().find_map(|&root| registry(root, r"SOFTWARE\Microsoft\Windows\CurrentVersion\App Paths\msedge.exe", "")).map(PathBuf::from).filter(|path| path.is_file())
}

pub fn open(target: &str) {
    // SAFETY: opens the address with the default program of the person.
    unsafe { ShellExecuteW(null_mut(), wide("open").as_ptr(), wide(target).as_ptr(), null(), null(), 1) };
}

/// True for the first guard of this folder. The lock lasts as long as the process.
pub fn first_instance(name: &str) -> bool {
    // SAFETY: the handle is kept open on purpose.
    unsafe {
        let mutex = CreateMutexW(null(), 1, wide(format!("Local\\JudasFile-{name}")).as_ptr());
        !mutex.is_null() && io::Error::last_os_error().raw_os_error() != Some(183)
    }
}

/// Commands typed in a terminal answer in that terminal.
pub fn attach_console() {
    // SAFETY: plain call, which fails without harm when there is no terminal.
    unsafe { AttachConsole(u32::MAX) };
}
