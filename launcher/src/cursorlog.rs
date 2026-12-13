//! A small log of the mouse pointer around the launcher, kept to tell, the
//! next time the pointer "freezes" over the launcher after a visit to another
//! screen, which of these it is:
//!
//! - the pointer really held by Windows (a clip, or the position not moving
//!   while the player moves the mouse);
//! - the pointer moving but the launcher no longer told (its event loop or its
//!   page silent);
//! - the pointer moving and the launcher told, the screen not showing it (the
//!   picture of that screen no longer drawn).
//!
//! Written to `logs/launcher/cursor.log` (and `cursor.old.log`, the one
//! before, once it passes 512 KB): a line when the pointer changes screens,
//! when a clip starts or ends, when the window in front changes owner, and for
//! 20 seconds after the pointer comes back onto the launcher's screen, one
//! line a second with everything at once.
#![allow(non_snake_case)]

use std::ffi::c_void;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
use std::sync::atomic::{AtomicI32, AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

type HANDLE = *mut c_void;

#[repr(C)]
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
struct Point {
    x: i32,
    y: i32,
}

#[repr(C)]
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
struct Rect {
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
}

// GetMonitorInfoW is also declared in capture.rs, with its own (shorter, MONITORINFO) structure.
#[allow(clashing_extern_declarations)]
#[link(name = "user32", kind = "raw-dylib")]
extern "system" {
    fn GetCursorPos(at: *mut Point) -> i32;
    fn GetClipCursor(rect: *mut Rect) -> i32;
    fn GetSystemMetrics(index: i32) -> i32;
    fn GetForegroundWindow() -> HANDLE;
    fn GetWindowThreadProcessId(window: HANDLE, process: *mut u32) -> u32;
    fn MonitorFromPoint(at: Point, flags: u32) -> HANDLE;
    fn MonitorFromWindow(window: HANDLE, flags: u32) -> HANDLE;
    fn GetCursorInfo(info: *mut CursorInfo) -> i32;
    fn GetClassNameW(window: HANDLE, name: *mut u16, max: i32) -> i32;
    fn GetMonitorInfoW(monitor: HANDLE, info: *mut MonitorInfo) -> i32;
    fn SetCursorPos(x: i32, y: i32) -> i32;
}

/// `MONITORINFOEXW`: a screen's place and its device's name.
#[repr(C)]
struct MonitorInfo {
    size: u32,
    monitor: Rect,
    work: Rect,
    flags: u32,
    device: [u16; 32],
}

/// The device name of screen `monitor` (`\\.\DISPLAY1`), "?" when Windows does not tell.
fn screen_name(monitor: HANDLE) -> String {
    let mut info = MonitorInfo { size: std::mem::size_of::<MonitorInfo>() as u32, monitor: Rect::default(), work: Rect::default(), flags: 0, device: [0; 32] };
    // SAFETY: a plain query into `info`, sized as its first field says.
    if monitor.is_null() || unsafe { GetMonitorInfoW(monitor, &mut info) } == 0 {
        return "?".into();
    }
    let end = info.device.iter().position(|&c| c == 0).unwrap_or(info.device.len());
    String::from_utf16_lossy(&info.device[..end])
}

#[link(name = "kernel32", kind = "raw-dylib")]
extern "system" {
    fn OpenProcess(access: u32, inherit: i32, pid: u32) -> HANDLE;
    fn CloseHandle(handle: HANDLE) -> i32;
    fn QueryFullProcessImageNameW(process: HANDLE, flags: u32, name: *mut u16, size: *mut u32) -> i32;
}

/// The file name of process `pid`'s program, "?" when Windows does not tell.
fn program(pid: u32) -> String {
    let mut name = [0u16; 520];
    let mut size = name.len() as u32;
    // SAFETY: plain calls; the handle is closed; `name` outlives the call.
    let got = unsafe {
        // PROCESS_QUERY_LIMITED_INFORMATION.
        let process = OpenProcess(0x1000, 0, pid);
        if process.is_null() {
            return "?".into();
        }
        let ok = QueryFullProcessImageNameW(process, 0, name.as_mut_ptr(), &mut size) != 0;
        CloseHandle(process);
        ok
    };
    if !got {
        return "?".into();
    }
    let full = String::from_utf16_lossy(&name[..size as usize]);
    full.rsplit('\\').next().unwrap_or(&full).to_string()
}

/// The class of window `window`.
fn class(window: HANDLE) -> String {
    let mut name = [0u16; 128];
    // SAFETY: a plain query into `name`, which outlives it.
    let n = unsafe { GetClassNameW(window, name.as_mut_ptr(), name.len() as i32) };
    String::from_utf16_lossy(&name[..n.max(0) as usize])
}

#[repr(C)]
struct CursorInfo {
    size: u32,
    flags: u32,
    cursor: HANDLE,
    at: Point,
}

/// The log's file, set once at the start.
static FILE: OnceLock<PathBuf> = OnceLock::new();
static WRITING: Mutex<()> = Mutex::new(());
/// When the launcher started: every time in the log counts from it.
static START: OnceLock<Instant> = OnceLock::new();
/// The last time (ms since the start) the event loop answered a ping.
static LOOP_SEEN: AtomicU64 = AtomicU64::new(0);
/// The last time (ms since the start) the page told it saw the mouse move, and where.
static PAGE_SEEN: AtomicU64 = AtomicU64::new(0);
static PAGE_X: AtomicI32 = AtomicI32::new(i32::MIN);
static PAGE_Y: AtomicI32 = AtomicI32::new(i32::MIN);
/// The page draws its own pointer (`display.own_pointer`), as it last told.
static OWN_POINTER: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// The launcher's window, for [`refresh_pointer`].
static WINDOW: std::sync::atomic::AtomicIsize = std::sync::atomic::AtomicIsize::new(0);

const LIMIT: u64 = 512 * 1024;

fn ms() -> u64 {
    START.get_or_init(Instant::now).elapsed().as_millis() as u64
}

/// One line in the log, with the time since the start and the wall clock.
pub fn line(text: &str) {
    let Some(file) = FILE.get() else { return };
    let _w = WRITING.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    if fs::metadata(file).is_ok_and(|m| m.len() > LIMIT) {
        let _ = fs::rename(file, file.with_file_name("cursor.old.log"));
    }
    if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(file) {
        let _ = writeln!(f, "{} +{:.1}s {text}", chrono::Local::now().format("%Y-%m-%d %H:%M:%S%.3f"), ms() as f64 / 1000.0);
    }
}

/// Windows asked to draw the pointer again where it is: moved one pixel and
/// back, so the window under it is asked for its pointer again (Chromium sets
/// its own, or none where the page draws its own) and the screen's driver is
/// given a new position. A picture of the arrow left on the launcher's screen
/// by the driver after a trip to another screen (seen by the player: the arrow
/// stays at one place while the pointer still moves) is meant to be replaced.
/// Asked only on a change (the launcher taking the front, the pointer coming
/// back onto its screen), never in a loop; only when the pointer is over the
/// launcher's screen.
pub fn refresh_pointer(why: &str) {
    let window = WINDOW.load(Ordering::SeqCst) as HANDLE;
    let mut at = Point::default();
    // SAFETY: plain queries and moves of the pointer; `at` outlives the call.
    unsafe {
        if window.is_null() || GetCursorPos(&mut at) == 0 || MonitorFromPoint(at, 2) != MonitorFromWindow(window, 2) {
            return;
        }
        let (x, y) = nudge(at);
        SetCursorPos(x, y);
        SetCursorPos(at.x, at.y);
    }
    line(&format!("pointer drawn again ({why}) at {},{}", at.x, at.y));
}

/// The place one pixel away the pointer is moved to: up, or down at the top.
fn nudge(at: Point) -> (i32, i32) {
    (at.x, if at.y > 0 { at.y - 1 } else { at.y + 1 })
}

/// The event loop answered a ping.
pub fn loop_seen() {
    LOOP_SEEN.store(ms(), Ordering::SeqCst);
}

/// The page saw the mouse move, at this place of the screen (its screenX/Y).
pub fn page_saw(x: i32, y: i32, own: bool) {
    OWN_POINTER.store(own, Ordering::SeqCst);
    PAGE_SEEN.store(ms(), Ordering::SeqCst);
    PAGE_X.store(x, Ordering::SeqCst);
    PAGE_Y.store(y, Ordering::SeqCst);
}

/// What Windows says of the pointer at one moment.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
struct Look {
    at: Point,
    /// The clip, when it keeps the pointer inside less than every screen together.
    clip: Option<Rect>,
    /// The window in front is one of the launcher's.
    front: bool,
    /// The pointer is over the launcher's screen.
    on_launcher: bool,
    /// The pointer is shown (CURSOR_SHOWING).
    showing: bool,
    /// The window in front: its process and that process's program, its class.
    front_pid: u32,
    front_program: String,
    front_class: String,
    /// The game held still (its process id), 0 when none.
    held: u32,
    /// What `GetCursorInfo` says: its flags (1 shown, 2 suppressed) and the pointer's picture.
    cursor_flags: u32,
    cursor: usize,
    /// The device names of the screen the pointer is on and the launcher's.
    pointer_screen: String,
    launcher_screen: String,
}

fn look(window: HANDLE) -> Look {
    let mut l = Look::default();
    // SAFETY: plain queries; every structure outlives its call.
    unsafe {
        GetCursorPos(&mut l.at);
        let mut clip = Rect::default();
        if GetClipCursor(&mut clip) != 0 {
            let (x, y) = (GetSystemMetrics(76), GetSystemMetrics(77));
            let all = Rect { left: x, top: y, right: x + GetSystemMetrics(78), bottom: y + GetSystemMetrics(79) };
            if clip.left > all.left || clip.top > all.top || clip.right < all.right || clip.bottom < all.bottom {
                l.clip = Some(clip);
            }
        }
        let front = GetForegroundWindow();
        let mut pid = 0u32;
        if !front.is_null() {
            GetWindowThreadProcessId(front, &mut pid);
        }
        l.front = pid == std::process::id();
        l.front_pid = pid;
        if !front.is_null() {
            l.front_class = class(front);
        }
        // MONITOR_DEFAULTTONEAREST.
        let (under, ours) = (MonitorFromPoint(l.at, 2), MonitorFromWindow(window, 2));
        l.on_launcher = under == ours;
        l.pointer_screen = screen_name(under);
        l.launcher_screen = screen_name(ours);
        let mut info = CursorInfo { size: std::mem::size_of::<CursorInfo>() as u32, flags: 0, cursor: std::ptr::null_mut(), at: Point::default() };
        if GetCursorInfo(&mut info) != 0 {
            l.showing = info.flags & 1 != 0;
            l.cursor_flags = info.flags;
            l.cursor = info.cursor as usize;
        }
    }
    l
}

fn describe(l: &Look) -> String {
    let clip = l.clip.map_or("none".to_string(), |c| format!("{},{}-{},{}", c.left, c.top, c.right, c.bottom));
    let now = ms();
    let age = |t: u64| if t == 0 { "never".to_string() } else { format!("{:.1}s ago", now.saturating_sub(t) as f64 / 1000.0) };
    format!(
        "pointer {},{} showing={} clip={} launcher_in_front={} on_launcher_screen={} loop_answered={} page_saw_mouse={} at {},{} front=pid {} {} class {} game_held={} cursor_flags={} cursor=0x{:x} pointer_screen={} launcher_screen={} own_pointer={}",
        l.at.x,
        l.at.y,
        l.showing,
        clip,
        l.front,
        l.on_launcher,
        age(LOOP_SEEN.load(Ordering::SeqCst)),
        age(PAGE_SEEN.load(Ordering::SeqCst)),
        PAGE_X.load(Ordering::SeqCst),
        PAGE_Y.load(Ordering::SeqCst),
        l.front_pid,
        l.front_program,
        l.front_class,
        l.held,
        l.cursor_flags,
        l.cursor,
        l.pointer_screen,
        l.launcher_screen,
        OWN_POINTER.load(Ordering::SeqCst),
    )
}

/// Starts the log: the file under `dir`, a look ten times a second at the
/// pointer, and `ping` called once a second (it asks the event loop to call
/// [`loop_seen`]). `window` is the launcher's window.
pub fn start(dir: PathBuf, window: isize, ping: impl Fn() + Send + 'static) {
    let _ = START.get_or_init(Instant::now);
    let _ = FILE.set(dir.join("cursor.log"));
    WINDOW.store(window, Ordering::SeqCst);
    line(&format!("launcher started (pid {})", std::process::id()));
    std::thread::spawn(move || {
        let window = window as HANDLE;
        let mut was = look(window);
        was.front_program = program(was.front_pid);
        line(&format!("first look: {}", describe(&was)));
        let mut close_until: Option<Instant> = None;
        let (mut last_ping, mut last_detail) = (Instant::now(), Instant::now());
        loop {
            std::thread::sleep(Duration::from_millis(100));
            if last_ping.elapsed() >= Duration::from_secs(1) {
                last_ping = Instant::now();
                ping();
            }
            let mut now = look(window);
            now.held = crate::ingame::held_pid();
            // The program's name read again only when the window in front changed process.
            now.front_program = if now.front_pid == was.front_pid { was.front_program.clone() } else { program(now.front_pid) };
            if now.on_launcher != was.on_launcher {
                line(&format!("{}: {}", if now.on_launcher { "back onto the launcher's screen" } else { "left the launcher's screen" }, describe(&now)));
                if now.on_launcher {
                    refresh_pointer("back onto the launcher's screen");
                    close_until = Some(Instant::now() + Duration::from_secs(20));
                    last_detail = Instant::now();
                }
            }
            if now.clip != was.clip {
                line(&format!("clip changed: {}", describe(&now)));
            }
            if now.front_pid != was.front_pid || now.front_class != was.front_class {
                line(&format!("window in front changed: {}", describe(&now)));
            }
            if now.held != was.held {
                line(&format!("game {}: {}", if now.held != 0 { "held" } else { "let run" }, describe(&now)));
            }
            if now.front != was.front {
                line(&format!("launcher {} the front: {}", if now.front { "took" } else { "lost" }, describe(&now)));
            }
            if now.showing != was.showing {
                line(&format!("pointer {}: {}", if now.showing { "shown" } else { "hidden" }, describe(&now)));
            }
            if close_until.is_some_and(|t| Instant::now() < t) && last_detail.elapsed() >= Duration::from_secs(1) {
                last_detail = Instant::now();
                line(&format!("  watch: {}", describe(&now)));
            }
            was = now;
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_nudge_stays_on_the_screen() {
        assert_eq!(nudge(Point { x: 5, y: 0 }), (5, 1));
        assert_eq!(nudge(Point { x: 5, y: 900 }), (5, 899));
        assert_eq!(nudge(Point { x: -1920, y: -10 }), (-1920, -9));
    }

    #[test]
    fn the_program_of_this_process_is_named() {
        assert!(program(std::process::id()).to_lowercase().ends_with(".exe"));
    }

    #[test]
    fn a_line_says_every_part() {
        let l = Look {
            at: Point { x: 3439, y: 10 },
            clip: Some(Rect { left: 0, top: 0, right: 3440, bottom: 1440 }),
            front: true,
            on_launcher: true,
            showing: true,
            front_pid: 42,
            front_program: "larp.exe".into(),
            front_class: "LarpWindow".into(),
            held: 7,
            cursor_flags: 1,
            cursor: 0x10003,
            pointer_screen: r"\\.\DISPLAY2".into(),
            launcher_screen: r"\\.\DISPLAY1".into(),
        };
        let d = describe(&l);
        for part in ["pointer 3439,10", "showing=true", "clip=0,0-3440,1440", "launcher_in_front=true", "on_launcher_screen=true", "loop_answered=", "page_saw_mouse=", "front=pid 42 larp.exe class LarpWindow", "game_held=7", "cursor_flags=1 cursor=0x10003", r"pointer_screen=\\.\DISPLAY2 launcher_screen=\\.\DISPLAY1", "own_pointer="] {
            assert!(d.contains(part), "{d}");
        }
        assert!(describe(&Look::default()).contains("clip=none"));
    }
}
