//! What the console mode does while the game runs: two keyboard keys that
//! open the launcher over it (F1 the whole launcher, F2 the quick menu), and
//! the game held still for as long as one of those menus is shown.
//!
//! The keys are system hot keys (`RegisterHotKey`): they are told to this
//! process whichever window has the keyboard, the game's included, and the
//! key's message never reaches that window. The engine sets no keyboard hook
//! and reads no raw keyboard input that would get ahead of them.
//!
//! The engine has no pause of its own (losing the keyboard only lets its
//! mouse go), so the game is held by suspending its process
//! (`NtSuspendProcess`), and resumed before anything else is asked of it.
#![allow(non_snake_case)]

use std::ffi::c_void;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};

type HANDLE = *mut c_void;

#[repr(C)]
struct Msg {
    window: HANDLE,
    message: u32,
    wparam: usize,
    lparam: isize,
    time: u32,
    x: i32,
    y: i32,
    private: u32,
}

#[link(name = "user32", kind = "raw-dylib")]
extern "system" {
    fn RegisterHotKey(window: HANDLE, id: i32, modifiers: u32, key: u32) -> i32;
    fn UnregisterHotKey(window: HANDLE, id: i32) -> i32;
    fn PeekMessageW(msg: *mut Msg, window: HANDLE, min: u32, max: u32, remove: u32) -> i32;
    fn MsgWaitForMultipleObjects(count: u32, handles: *const HANDLE, all: i32, ms: u32, wake: u32) -> u32;
    fn GetAsyncKeyState(key: i32) -> i16;
    fn ClipCursor(rect: *const c_void) -> i32;
    fn ShowCursor(show: i32) -> i32;
    fn GetClipCursor(rect: *mut Rect) -> i32;
    fn GetSystemMetrics(index: i32) -> i32;
    fn GetForegroundWindow() -> HANDLE;
    fn GetWindowThreadProcessId(window: HANDLE, process: *mut u32) -> u32;
    fn GetGUIThreadInfo(thread: u32, info: *mut GuiInfo) -> i32;
}

/// `GUITHREADINFO`: only whether a thread has one matters here (it has a message queue).
#[repr(C)]
struct GuiInfo {
    size: u32,
    flags: u32,
    windows: [HANDLE; 6],
    caret: Rect,
}

/// `THREADENTRY32`.
#[repr(C)]
struct ThreadEntry {
    size: u32,
    usage: u32,
    thread: u32,
    owner: u32,
    base_pri: i32,
    delta_pri: i32,
    flags: u32,
}

/// `MODULEENTRY32W`.
#[repr(C)]
struct ModuleEntry {
    size: u32,
    module_id: u32,
    process: u32,
    glbl_usage: u32,
    proc_usage: u32,
    base: *mut u8,
    base_size: u32,
    module: HANDLE,
    name: [u16; 256],
    path: [u16; 260],
}

/// A rectangle as Windows gives it.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Rect {
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
}

#[link(name = "kernel32", kind = "raw-dylib")]
extern "system" {
    fn OpenProcess(access: u32, inherit: i32, pid: u32) -> HANDLE;
    fn CloseHandle(handle: HANDLE) -> i32;
    fn CreateToolhelp32Snapshot(flags: u32, pid: u32) -> HANDLE;
    fn Thread32First(snapshot: HANDLE, entry: *mut ThreadEntry) -> i32;
    fn Thread32Next(snapshot: HANDLE, entry: *mut ThreadEntry) -> i32;
    fn Module32FirstW(snapshot: HANDLE, entry: *mut ModuleEntry) -> i32;
    fn Module32NextW(snapshot: HANDLE, entry: *mut ModuleEntry) -> i32;
    fn OpenThread(access: u32, inherit: i32, thread: u32) -> HANDLE;
    fn SuspendThread(thread: HANDLE) -> u32;
    fn ResumeThread(thread: HANDLE) -> u32;
}

#[link(name = "ntdll", kind = "raw-dylib")]
extern "system" {
    fn NtSuspendProcess(process: HANDLE) -> i32;
    fn NtResumeProcess(process: HANDLE) -> i32;
}

/// One of the launcher's keys over the game.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    /// F1: the whole launcher.
    Menu,
    /// F2: the quick menu.
    Quick,
    /// F4: a picture of the game.
    Shot,
}

/// The keys: which, its virtual key, its name on the keyboard.
const KEYS: [(Key, u32, &str); 3] = [(Key::Menu, 0x70, "F1"), (Key::Quick, 0x71, "F2"), (Key::Shot, 0x73, "F4")];
/// With Mandy, whose own menu is F1 (its online sessions are started there) and whose trainer is
/// F4: the launcher's are F9 and F11, the quick menu stays F2 (Mandy's keys are F1 and F3 to F8).
const KEYS_MANDY: [(Key, u32, &str); 3] = [(Key::Menu, 0x78, "F9"), (Key::Quick, 0x71, "F2"), (Key::Shot, 0x7A, "F11")];

/// The launcher's keys over a game: Mandy's (`mandy`) or every other engine's.
pub fn keys(mandy: bool) -> &'static [(Key, u32, &'static str); 3] {
    if mandy { &KEYS_MANDY } else { &KEYS }
}

/// Held down, a hot key is told once.
const MOD_NOREPEAT: u32 = 0x4000;
const WM_HOTKEY: u32 = 0x0312;

/// What a key shows from what is shown now: its own menu, or the game again
/// when that menu is the one shown.
pub fn next_overlay(key: Key, now: &str) -> &'static str {
    match (key, now) {
        (Key::Menu, "home") | (Key::Quick, "guide") => "none",
        (Key::Menu, _) => "home",
        (Key::Quick, _) => "guide",
        // A picture changes nothing of what is shown.
        (Key::Shot, "home") => "home",
        (Key::Shot, "guide") => "guide",
        (Key::Shot, _) => "none",
    }
}

/// A hot key of the calling thread, false when the system refuses it (another
/// program holds the key).
fn register(id: i32, modifiers: u32, key: u32) -> bool {
    // SAFETY: plain call; no window, the key's messages go to this thread.
    unsafe { RegisterHotKey(std::ptr::null_mut(), id, modifiers | MOD_NOREPEAT, key) != 0 }
}

fn unregister(id: i32) {
    // SAFETY: plain call.
    unsafe { UnregisterHotKey(std::ptr::null_mut(), id) };
}

/// Tells every press of F1 and F2 for as long as `running` says a game runs:
/// the keys are taken from the system when it starts and given back when it
/// ends, so they are any program's own the rest of the time. `taken` is told
/// the keys the system refused (held by another program), at each start.
pub fn watch_keys(
    running: impl Fn() -> bool + Send + 'static,
    mandy: impl Fn() -> bool + Send + 'static,
    tell: impl Fn(Key) + Send + 'static,
    taken: impl Fn(Vec<&'static str>) + Send + 'static,
) {
    std::thread::spawn(move || {
        let mut held = false;
        let mut set = &KEYS;
        loop {
            match (running(), held) {
                (true, false) => {
                    set = keys(mandy());
                    let refused: Vec<_> = set.iter().enumerate().filter(|(i, k)| !register(*i as i32 + 1, 0, k.1)).map(|(_, k)| k.2).collect();
                    if !refused.is_empty() {
                        taken(refused);
                    }
                    held = true;
                }
                (false, true) => {
                    (1..=KEYS.len() as i32).for_each(unregister);
                    held = false;
                }
                _ => {}
            }
            // SAFETY: no handle waited on, a message of ours to read into.
            unsafe {
                // Until a message comes, and every tenth of a second to see the game start or end.
                MsgWaitForMultipleObjects(0, std::ptr::null(), 0, 100, 0x04FF);
                let mut msg = std::mem::zeroed::<Msg>();
                while PeekMessageW(&mut msg, std::ptr::null_mut(), 0, 0, 1) != 0 {
                    if msg.message == WM_HOTKEY && held && running() {
                        if let Some(k) = set.get(msg.wparam.wrapping_sub(1)) {
                            tell(k.0);
                        }
                    }
                }
            }
        }
    });
}

/// Waits (half a second at most) until the keys that close a menu are let go:
/// the game reads the keys held while its window is in front, and would take
/// the end of that press for one of its own.
pub fn keys_up() {
    // Backspace, Enter, Escape, Space, F1, F2, F9.
    const CLOSING: [i32; 7] = [0x08, 0x0D, 0x1B, 0x20, 0x70, 0x71, 0x78];
    let since = Instant::now();
    // SAFETY: plain queries.
    while CLOSING.iter().any(|&k| unsafe { GetAsyncKeyState(k) } < 0) && since.elapsed() < Duration::from_millis(500) {
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// The mouse let go anywhere on the screen. The game keeps the pointer inside
/// its window while it has the keyboard (`ClipCursor`, one rectangle for the
/// whole system, not undone when its window loses the front), and the menus
/// shown over it would be hard to reach with it there: asked when one opens,
/// and again once the game is held still, in case it clipped it meanwhile.
pub fn free_cursor() {
    // SAFETY: plain call; a null rectangle lets the pointer go anywhere.
    unsafe { ClipCursor(std::ptr::null()) };
}

/// Whether a menu is shown over the running game ([`keep_cursor_free`]).
static MENU_SHOWN: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// Whether the thread of [`keep_cursor_free`] runs.
static FREEING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// While a menu is shown over the game (`on`), the mouse is let go again five
/// times a second: a game left running behind the menu, or one not yet held
/// still, puts its clip back (one point at the middle of its window while it
/// reads the mouse), and the pointer then shows but does not move.
pub fn keep_cursor_free(on: bool) {
    MENU_SHOWN.store(on, Ordering::SeqCst);
    if on && !FREEING.swap(true, Ordering::SeqCst) {
        std::thread::spawn(|| {
            while MENU_SHOWN.load(Ordering::SeqCst) {
                free_cursor();
                std::thread::sleep(Duration::from_millis(200));
            }
            FREEING.store(false, Ordering::SeqCst);
        });
    }
}

/// Whether a clip `clip` keeps the pointer inside less than the whole of
/// `screens` (every screen together): the pointer cannot reach all of them.
fn confines(clip: Rect, screens: Rect) -> bool {
    clip.left > screens.left || clip.top > screens.top || clip.right < screens.right || clip.bottom < screens.bottom
}

/// Whether the pointer is kept inside a part of the screens now.
fn confined() -> bool {
    const SM_XVIRTUALSCREEN: i32 = 76;
    const SM_YVIRTUALSCREEN: i32 = 77;
    const SM_CXVIRTUALSCREEN: i32 = 78;
    const SM_CYVIRTUALSCREEN: i32 = 79;
    let mut clip = Rect::default();
    // SAFETY: plain queries; `clip` outlives the call.
    unsafe {
        if GetClipCursor(&mut clip) == 0 {
            return false;
        }
        let (x, y) = (GetSystemMetrics(SM_XVIRTUALSCREEN), GetSystemMetrics(SM_YVIRTUALSCREEN));
        let screens = Rect { left: x, top: y, right: x + GetSystemMetrics(SM_CXVIRTUALSCREEN), bottom: y + GetSystemMetrics(SM_CYVIRTUALSCREEN) };
        confines(clip, screens)
    }
}

/// Whether the window in front (the one with the keyboard) is one of this
/// process's: the launcher's, never the game's.
fn launcher_in_front() -> bool {
    let mut pid = 0u32;
    // SAFETY: plain queries; `pid` outlives the call.
    unsafe {
        let front = GetForegroundWindow();
        if front.is_null() {
            return false;
        }
        GetWindowThreadProcessId(front, &mut pid);
    }
    pid == std::process::id()
}

/// For as long as the launcher runs, the pointer is never left kept inside a
/// part of the screens while the launcher's window is the one in front. The
/// launcher never clips it itself; a clip there is the game's (made while it
/// had the keyboard, one point at the middle of its window while it reads
/// the mouse, and not undone when it loses the front, nor when it ends or
/// crashes): with the launcher over the whole of one screen, the pointer then
/// shows over it but cannot move, or cannot reach the other screen and come
/// back. Looked at five times a second; the clip is only undone when there
/// is one, since undoing it moves the pointer for every window.
pub fn watch_cursor() {
    std::thread::spawn(|| loop {
        std::thread::sleep(Duration::from_millis(200));
        if launcher_in_front() && confined() {
            free_cursor();
        }
    });
}

/// The pointer shown again for the calling thread (the window's): `ShowCursor`
/// counts per thread and the pointer is hidden while that count is negative.
/// Brought back to 0 exactly, never left above it.
pub fn show_cursor() {
    // SAFETY: plain calls, each returning the new count.
    unsafe {
        let mut n = ShowCursor(1);
        for _ in 0..64 {
            if n >= 0 {
                break;
            }
            n = ShowCursor(1);
        }
        if n > 0 {
            ShowCursor(0);
        }
    }
}

/// The process held still (every thread of it suspended, once however many
/// times a pause is asked): its id and the handle it is resumed through.
struct Held {
    pid: u32,
    process: usize,
    /// The threads held one by one, when the ones with a message queue were left to run ([`HOOKS`]).
    threads: Vec<usize>,
}

/// Files a mod loader brings into the game that listen to the mouse for all of Windows (a low-level
/// hook): Windows asks the listener at every move of the mouse and waits for its answer, so a process
/// held whole makes the pointer of the whole PC jump (about three moves a second) until the game ends.
/// With one of them in the game, its threads that have a message queue (its window's, a listener's)
/// are left to run and every other one is held.
const HOOKS: [&str; 1] = ["vise_core.dll"];

const INVALID: HANDLE = -1isize as HANDLE;

/// Whether process `pid` has one of [`HOOKS`] loaded.
fn listens(pid: u32) -> bool {
    // SAFETY: a snapshot of ours, read through the system's own structure and closed here.
    unsafe {
        // TH32CS_SNAPMODULE | TH32CS_SNAPMODULE32.
        let snap = CreateToolhelp32Snapshot(0x8 | 0x10, pid);
        if snap == INVALID || snap.is_null() {
            return false;
        }
        let mut e: ModuleEntry = std::mem::zeroed();
        e.size = std::mem::size_of::<ModuleEntry>() as u32;
        let mut found = false;
        let mut more = Module32FirstW(snap, &mut e) != 0;
        while more && !found {
            let n = e.name.iter().position(|c| *c == 0).unwrap_or(e.name.len());
            let name = String::from_utf16_lossy(&e.name[..n]);
            found = HOOKS.iter().any(|h| h.eq_ignore_ascii_case(&name));
            more = Module32NextW(snap, &mut e) != 0;
        }
        CloseHandle(snap);
        found
    }
}

/// The threads of process `pid`, each with whether it has a message queue.
fn threads_of(pid: u32) -> Vec<(u32, bool)> {
    let mut all = Vec::new();
    // SAFETY: as in `listens`.
    unsafe {
        // TH32CS_SNAPTHREAD.
        let snap = CreateToolhelp32Snapshot(0x4, 0);
        if snap == INVALID || snap.is_null() {
            return all;
        }
        let mut e: ThreadEntry = std::mem::zeroed();
        e.size = std::mem::size_of::<ThreadEntry>() as u32;
        let mut more = Thread32First(snap, &mut e) != 0;
        while more {
            if e.owner == pid {
                let mut g: GuiInfo = std::mem::zeroed();
                g.size = std::mem::size_of::<GuiInfo>() as u32;
                all.push((e.thread, GetGUIThreadInfo(e.thread, &mut g) != 0));
            }
            more = Thread32Next(snap, &mut e) != 0;
        }
        CloseHandle(snap);
    }
    all
}

/// Holds every thread of `pid` that has no message queue; their handles, or nothing when none could be held.
fn hold_threads(pid: u32) -> Option<Vec<usize>> {
    let all = threads_of(pid);
    let mut held = Vec::new();
    for (id, queue) in &all {
        if *queue {
            continue;
        }
        // SAFETY: a handle of ours, kept to resume the thread and closed then.
        unsafe {
            // THREAD_SUSPEND_RESUME.
            let t = OpenThread(0x0002, 0, *id);
            if t.is_null() {
                continue;
            }
            if SuspendThread(t) == u32::MAX {
                CloseHandle(t);
                continue;
            }
            held.push(t as usize);
        }
    }
    note(&format!("pid {pid}: {} threads, {} with a message queue left to run, {} held", all.len(), all.iter().filter(|t| t.1).count(), held.len()));
    (!held.is_empty()).then_some(held)
}

#[link(name = "iphlpapi", kind = "raw-dylib")]
extern "system" {
    fn GetExtendedUdpTable(table: *mut c_void, size: *mut u32, order: i32, family: u32, class: u32, reserved: u32) -> u32;
}

/// The UDP ports process `pid` holds open now (IPv4 and IPv6, a port counted once), the ones an
/// online mod only listens on for games of the same network apart ([`QUIET`]).
fn udp_ports(pid: u32) -> Vec<u16> {
    /// Menyoo's (and Mandy's, which took its code) search for hosts on the local network: open
    /// from the first look at its online menu, session or not. And 3074, the console's own network
    /// port: Mandy opens it a few seconds after every start, alone or not (seen 30/12/2026).
    const QUIET: [u16; 2] = [27016, 3074];
    let mut ports = Vec::new();
    // (family, bytes of a row, where its port is, where its owner is): MIB_UDPROW_OWNER_PID, MIB_UDP6ROW_OWNER_PID.
    for (family, row, port_at, pid_at) in [(2u32, 12usize, 4usize, 8usize), (23, 28, 20, 24)] {
        let mut size = 0u32;
        // SAFETY: asked for the size first, then read into a buffer of that size (and a little more).
        unsafe {
            GetExtendedUdpTable(std::ptr::null_mut(), &mut size, 0, family, 1, 0);
            let mut buf = vec![0u8; size as usize + 1024];
            let mut size = buf.len() as u32;
            if GetExtendedUdpTable(buf.as_mut_ptr().cast(), &mut size, 0, family, 1, 0) != 0 {
                continue;
            }
            let count = u32::from_ne_bytes([buf[0], buf[1], buf[2], buf[3]]) as usize;
            for i in 0..count {
                let at = 4 + i * row;
                let Some(r) = buf.get(at..at + row) else { break };
                let owner = u32::from_ne_bytes([r[pid_at], r[pid_at + 1], r[pid_at + 2], r[pid_at + 3]]);
                // The port is in network order in the low two bytes.
                let port = u16::from_be_bytes([r[port_at], r[port_at + 1]]);
                if owner == pid && !QUIET.contains(&port) && !ports.contains(&port) {
                    ports.push(port);
                }
            }
        }
    }
    ports
}

/// What is known of the running game's UDP ports: its process, the fewest it held at once since it
/// started, how many it holds now.
static UDP: Mutex<(u32, usize, usize)> = Mutex::new((0, 0, 0));

/// Whether `now` ports, against the fewest held since the game started, are an online session's:
/// a session (Mandy's "Play together", Menyoo Online) opens one more for as long as it lasts.
fn more_ports(fewest: usize, now: usize) -> bool {
    now > fewest
}

/// Looks every two seconds at the UDP ports the game of `pid()` holds, for [`online`].
pub fn watch_online(pid: impl Fn() -> u32 + Send + 'static) {
    std::thread::spawn(move || loop {
        let p = pid();
        if p == 0 {
            *UDP.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = (0, 0, 0);
        } else {
            let ports = udp_ports(p);
            let mut u = UDP.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
            let fewest = if u.0 == p { u.1.min(ports.len()) } else { ports.len() };
            if u.0 != p || more_ports(u.1, u.2) != more_ports(fewest, ports.len()) {
                note(&format!("pid {p}: udp ports {ports:?}, fewest {fewest}: {}", if more_ports(fewest, ports.len()) { "online session, the game is not held" } else { "no online session" }));
            }
            *u = (p, fewest, ports.len());
        }
        std::thread::sleep(Duration::from_secs(2));
    });
}

/// Whether the running game is in an online session with other players: held still, it would stop
/// answering them and be dropped from the session, so a menu over it leaves it running.
pub fn online() -> bool {
    let u = UDP.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    u.0 != 0 && more_ports(u.1, u.2)
}

/// Where what a hold by threads did is written, set once by the launcher.
static JOURNAL: Mutex<Option<std::path::PathBuf>> = Mutex::new(None);

/// Sets the file [`hold_threads`] notes its counts in.
pub fn journal(file: std::path::PathBuf) {
    *JOURNAL.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = Some(file);
}

fn note(line: &str) {
    use std::io::Write;
    if let Some(f) = JOURNAL.lock().unwrap_or_else(std::sync::PoisonError::into_inner).as_ref() {
        if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(f) {
            let at = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
            let _ = writeln!(f, "{at} {line}");
        }
    }
}

static HELD: Mutex<Option<Held>> = Mutex::new(None);
/// Counts what was asked last (a pause to come, a resume): a pause that waits
/// its turn goes ahead only if nothing was asked since.
static ASKED: AtomicU64 = AtomicU64::new(0);

/// How long the game is left to see that it lost the keyboard (it lets the
/// mouse go and leaves the top of the screen) before it is held.
const SETTLE: Duration = Duration::from_millis(150);

fn held() -> std::sync::MutexGuard<'static, Option<Held>> {
    HELD.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

fn pause_in(held: &mut Option<Held>, pid: u32) -> bool {
    if held.as_ref().is_some_and(|h| h.pid == pid) {
        return true;
    }
    resume_in(held);
    // SAFETY: the handle is ours, closed when the process is resumed (or here).
    unsafe {
        // PROCESS_SUSPEND_RESUME.
        let process = OpenProcess(0x0800, 0, pid);
        if process.is_null() {
            return false;
        }
        let threads = if listens(pid) { hold_threads(pid) } else { None };
        if threads.is_none() && NtSuspendProcess(process) < 0 {
            CloseHandle(process);
            return false;
        }
        *held = Some(Held { pid, process: process as usize, threads: threads.unwrap_or_default() });
    }
    true
}

fn resume_in(held: &mut Option<Held>) {
    if let Some(h) = held.take() {
        // SAFETY: the handle `pause_in` opened, used and closed once.
        unsafe {
            if h.threads.is_empty() {
                NtResumeProcess(h.process as HANDLE);
            }
            for t in &h.threads {
                ResumeThread(*t as HANDLE);
                CloseHandle(*t as HANDLE);
            }
            CloseHandle(h.process as HANDLE);
        }
    }
}

/// Holds process `pid` still in a moment ([`SETTLE`]), unless [`resume`] or
/// another pause is asked meanwhile or `still` then says no (the game ended).
/// `failed` is called when the system refuses.
pub fn pause_soon(pid: u32, still: impl Fn() -> bool + Send + 'static, failed: impl FnOnce() + Send + 'static) {
    let turn = {
        let _held = held();
        ASKED.fetch_add(1, Ordering::SeqCst) + 1
    };
    std::thread::spawn(move || {
        std::thread::sleep(SETTLE);
        let mut held = held();
        if ASKED.load(Ordering::SeqCst) == turn && still() {
            if pause_in(&mut held, pid) {
                // Held as it was: a clip it made in the moment it was left is undone.
                free_cursor();
            } else {
                drop(held);
                failed();
            }
        }
    });
}

/// Lets the held process run again, and calls off a pause still to come.
/// Nothing when none is held: asked before the game is given the keyboard
/// back or closed, when it ends, and whenever the launcher goes.
pub fn resume() {
    let mut held = held();
    ASKED.fetch_add(1, Ordering::SeqCst);
    resume_in(&mut held);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{BufRead, BufReader};
    use std::os::windows::process::CommandExt;
    use std::sync::mpsc;

    #[test]
    fn a_key_shows_its_menu_or_the_game_again() {
        assert_eq!(next_overlay(Key::Menu, "none"), "home");
        assert_eq!(next_overlay(Key::Menu, "guide"), "home");
        assert_eq!(next_overlay(Key::Menu, "home"), "none");
        assert_eq!(next_overlay(Key::Quick, "none"), "guide");
        assert_eq!(next_overlay(Key::Quick, "home"), "guide");
        assert_eq!(next_overlay(Key::Quick, "guide"), "none");
    }

    #[test]
    fn mandy_keeps_its_own_keys_and_a_session_is_one_more_udp_port() {
        // F1 and F4 are Mandy's own (its menu, its trainer): the launcher's are F9 and F11 there, F2 stays.
        assert_eq!(keys(false).map(|k| k.2), ["F1", "F2", "F4"]);
        assert_eq!(keys(true).map(|k| (k.0, k.1, k.2)), [(Key::Menu, 0x78, "F9"), (Key::Quick, 0x71, "F2"), (Key::Shot, 0x7A, "F11")]);
        // A port of this process is seen, the local search's port is not counted, another process's is not ours.
        let me = std::process::id();
        let before = udp_ports(me).len();
        let s = std::net::UdpSocket::bind("0.0.0.0:0").unwrap();
        let port = s.local_addr().unwrap().port();
        assert!(udp_ports(me).contains(&port) && udp_ports(me).len() == before + 1 && !udp_ports(4).contains(&port));
        let six = std::net::UdpSocket::bind("[::]:0").ok();
        if let Some(p) = six.as_ref().and_then(|s| s.local_addr().ok()).map(|a| a.port()) {
            assert!(udp_ports(me).contains(&p));
        }
        for q in [27016u16, 3074] {
            if let Ok(quiet) = std::net::UdpSocket::bind(("0.0.0.0", q)) {
                assert!(!udp_ports(me).contains(&q));
                drop(quiet);
            }
        }
        drop((s, six));
        assert_eq!(udp_ports(me).len(), before);
        // One more than the fewest the game held: a session. The same, or fewer: none.
        assert!(more_ports(0, 1) && more_ports(2, 3) && !more_ports(0, 0) && !more_ports(2, 2));
    }

    #[test]
    fn a_clip_smaller_than_every_screen_together_confines_the_pointer() {
        // The LG ultrawide, a 1920x1080 screen to its left.
        let screens = Rect { left: -1920, top: 0, right: 3440, bottom: 1440 };
        // Nothing kept: the clip Windows reports is every screen together.
        assert!(!confines(screens, screens));
        // The game's window over the whole LG: the other screen out of reach.
        assert!(confines(Rect { left: 0, top: 0, right: 3440, bottom: 1440 }, screens));
        // One point at the middle of its window: the pointer does not move.
        assert!(confines(Rect { left: 1720, top: 720, right: 1721, bottom: 721 }, screens));
        // Wider than the screens (a screen taken away since): nothing kept.
        assert!(!confines(Rect { left: -3840, top: -100, right: 3440, bottom: 2160 }, screens));
    }

    #[test]
    fn the_pointer_is_not_confined_while_nothing_clips_it() {
        // Nothing in the test clips the pointer; another program could, so only a free one is checked.
        if confined() {
            return;
        }
        free_cursor();
        assert!(!confined());
    }

    #[test]
    fn a_key_held_already_is_refused() {
        // A key nobody has (Ctrl+Alt+Shift+Win+F24), taken twice: the second is refused, as one another program holds.
        let (all, f24) = (0x1 | 0x2 | 0x4 | 0x8, 0x87);
        if !register(0x5A01, all, f24) {
            return;
        }
        assert!(!register(0x5A02, all, f24));
        unregister(0x5A01);
        assert!(register(0x5A02, all, f24));
        unregister(0x5A02);
    }

    /// A process of the test's own that writes a line every second, held and resumed.
    #[test]
    fn a_process_is_held_still_then_runs_again() {
        let mut child = std::process::Command::new("ping")
            .args(["-n", "60", "127.0.0.1"])
            .stdout(std::process::Stdio::piped())
            .creation_flags(0x0800_0000)
            .spawn()
            .unwrap();
        let pid = child.id();
        let out = child.stdout.take().unwrap();
        let (tx, lines) = mpsc::channel();
        std::thread::spawn(move || {
            for line in BufReader::new(out).split(b'\n') {
                if line.is_err() || tx.send(()).is_err() {
                    break;
                }
            }
        });
        let line_within = |ms: u64| lines.recv_timeout(Duration::from_millis(ms)).is_ok();
        let quiet = || {
            // What it wrote before it stopped, then two and a half seconds without a line.
            std::thread::sleep(Duration::from_millis(300));
            while lines.try_recv().is_ok() {}
            !line_within(2500)
        };
        let check = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            assert!(line_within(5000) && line_within(5000), "ping writes");
            // Asked twice, held once: one resume is enough.
            assert!(pause_in(&mut held(), pid) && pause_in(&mut held(), pid));
            assert!(quiet(), "held still");
            resume();
            assert!(line_within(3000), "runs again");
            // By its threads, as with a mod loader that listens to the mouse: held, then running again.
            assert!(!listens(pid), "ping has no such file");
            let threads = hold_threads(pid).expect("threads held");
            // SAFETY: a handle of the test's, closed by `resume`.
            *held() = Some(Held { pid, process: unsafe { OpenProcess(0x0800, 0, pid) } as usize, threads });
            assert!(quiet(), "held still by its threads");
            resume();
            assert!(line_within(3000), "runs again after a hold by threads");
            // A pause to come is called off by a resume, and by the game's end.
            pause_soon(pid, || true, || {});
            resume();
            pause_soon(pid, || false, || {});
            std::thread::sleep(SETTLE * 3);
            assert!(held().is_none() && line_within(3000), "not held after all");
            // One that waits its turn goes ahead.
            pause_soon(pid, || true, || {});
            std::thread::sleep(SETTLE * 3);
            assert!(held().is_some() && quiet(), "held in its turn");
            resume();
            assert!(line_within(3000), "runs again after its turn");
            // A process that is not there: refused, and told.
            let (told, refused) = mpsc::channel();
            pause_soon(0, || true, move || told.send(()).unwrap());
            assert!(refused.recv_timeout(Duration::from_secs(3)).is_ok() && held().is_none());
        }));
        resume();
        let _ = child.kill();
        let _ = child.wait();
        if let Err(e) = check {
            std::panic::resume_unwind(e);
        }
    }
}
