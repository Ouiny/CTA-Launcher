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
}

#[link(name = "kernel32", kind = "raw-dylib")]
extern "system" {
    fn OpenProcess(access: u32, inherit: i32, pid: u32) -> HANDLE;
    fn CloseHandle(handle: HANDLE) -> i32;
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
    tell: impl Fn(Key) + Send + 'static,
    taken: impl Fn(Vec<&'static str>) + Send + 'static,
) {
    std::thread::spawn(move || {
        let mut held = false;
        loop {
            match (running(), held) {
                (true, false) => {
                    let refused: Vec<_> = KEYS.iter().enumerate().filter(|(i, k)| !register(*i as i32 + 1, 0, k.1)).map(|(_, k)| k.2).collect();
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
                        if let Some(k) = KEYS.get(msg.wparam.wrapping_sub(1)) {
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
    // Backspace, Enter, Escape, Space, F1, F2.
    const CLOSING: [i32; 6] = [0x08, 0x0D, 0x1B, 0x20, 0x70, 0x71];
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
        if NtSuspendProcess(process) < 0 {
            CloseHandle(process);
            return false;
        }
        *held = Some(Held { pid, process: process as usize });
    }
    true
}

fn resume_in(held: &mut Option<Held>) {
    if let Some(h) = held.take() {
        // SAFETY: the handle `pause_in` opened, used and closed once.
        unsafe {
            NtResumeProcess(h.process as HANDLE);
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
