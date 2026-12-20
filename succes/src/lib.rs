//! The game's achievements kept on this PC, with any engine.
//!
//! An engine that runs the console game on Windows loads every `.asi` of its
//! mods folder into the game's process. Loaded there, this file does to the
//! game what our Larp fork does inside the engine, so an engine we did not
//! build (Vodka, the published LarpCity) keeps achievements too:
//!
//! 1. The game only reports what it unlocks when the console says it has
//!    internet access. Its own copy of `XNetworkingGetConnectivityHint` is
//!    made to answer that (level 3), whatever the engine says. Nothing leaves
//!    the machine for it: the engine blocks the network as before, and this
//!    file opens nothing.
//! 2. The game asks for an achievement's update through one entry of a table
//!    (its number and the percentage reached). That entry is ours first: the
//!    two numbers are kept in `achievements.txt`, one line per achievement,
//!    `id <tab> percent <tab> when (Unix seconds)`, the file the launcher
//!    reads; then the game's own entry runs as it would have.
//!
//! 3. The game's own photos (its photo and studio modes ask the console for
//!    a screenshot): an engine that takes none answers that capture is
//!    unavailable. The game's request is ours instead: an event is set
//!    (`Local\CTA-Game-Photo-<process id>`), on which a launcher waits to
//!    take the picture itself, it is said in the log, and the game is answered that the screenshot was taken.
//!    Not with `CTA_PHOTO_GAME=0`.
//!    With `CTA_PHOTO_NOW=<folder>` the engine is asked for a frame of its own too (a file
//!    named `now` in that folder, its capture folder).
//!
//! All of it is tied to one build of the game (1.0.2.1): its size, its date
//! and the bytes at both places are checked first, and anything else is left
//! untouched.
//!
//! Where the file goes: `CTA_ACHIEVEMENTS_FILE` when the launcher names it,
//! else `achievements.txt` in the title's folder of `LARP_DATA_DIR`. What
//! happened is said in `achievements-plugin.log` beside it.

mod photo;
mod progress;

use std::collections::BTreeMap;
use std::ffi::c_void;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

/// The build this was read from: `game_scarlett_master.exe` 1.0.2.1.
const IMAGE_SIZE: u32 = 0x0b06_d000;
const IMAGE_TIME: u32 = 0x6af7_83d4;
const PREFERRED: usize = 0x1_4000_0000;
/// The game's `XNetworkingGetConnectivityHint(hint*)` and how it starts.
const HINT_RVA: usize = 0x055e_0e30;
const HINT_WAS: [u8; 16] = [0x48, 0x8b, 0xc4, 0x57, 0x48, 0x83, 0xec, 0x30, 0x48, 0xc7, 0x40, 0xe8, 0xfe, 0xff, 0xff, 0xff];
/// In its place: level 3 (internet access), cost and interface unknown,
/// initialized and no other flag; success.
const HINT_NOW: [u8; 30] = [
    0xc7, 0x01, 0x03, 0x00, 0x00, 0x00, // mov dword [rcx], 3
    0xc7, 0x41, 0x04, 0x00, 0x00, 0x00, 0x00, // mov dword [rcx+4], 0
    0xc7, 0x41, 0x08, 0x00, 0x00, 0x00, 0x00, // mov dword [rcx+8], 0
    0xc7, 0x41, 0x0c, 0x01, 0x00, 0x00, 0x00, // mov dword [rcx+12], 1
    0x31, 0xc0, // xor eax, eax
    0xc3, // ret
];
/// The table's entry that asks for an achievement's update, and the game's
/// own code it points to.
const SLOT_RVA: usize = 0x0654_d860;
const ENTRY_RVA: usize = 0x03db_9940;
const ENTRY_WAS: [u8; 6] = [0x48, 0x8b, 0x4c, 0x24, 0x28, 0xe9];

/// The game's `XGameScreenshot` request `(user, result*)`: it starts as the
/// hint's function does.
const PHOTO_RVA: usize = 0x055d_e988;
/// What a launcher looks for in the log.
pub const PHOTO_ASKED: &str = "photo: asked by the game";

/// The entry as the game calls it: the object, the player's index, the
/// achievement's number, the percentage, where the outcome goes; one more
/// place and the whole of what comes back are passed along untouched, so
/// the game sees its own entry whatever it makes of them.
type Entry = unsafe extern "system" fn(usize, usize, usize, usize, usize, usize) -> usize;

/// The event set when the game asks for a photo (`Local\CTA-Game-Photo-<process id>`):
/// a launcher waits on it and takes the picture at once, while the game
/// still shows the frame it wanted kept.
static PHOTO_EVENT: AtomicUsize = AtomicUsize::new(0);

/// The game's own entry, once ours is in its place.
static GAME_ENTRY: AtomicUsize = AtomicUsize::new(0);

#[repr(C)]
struct Region {
    base: *mut c_void,
    allocation_base: *mut c_void,
    allocation_protect: u32,
    partition: u16,
    size: usize,
    state: u32,
    protect: u32,
    kind: u32,
}

#[link(name = "kernel32")]
extern "system" {
    fn VirtualQuery(address: *const c_void, region: *mut Region, length: usize) -> usize;
    fn VirtualProtect(address: *mut c_void, size: usize, protect: u32, old: *mut u32) -> i32;
    fn FlushInstructionCache(process: *mut c_void, address: *const c_void, size: usize) -> i32;
    fn GetCurrentProcess() -> *mut c_void;
    fn DisableThreadLibraryCalls(module: *mut c_void) -> i32;
    fn CreateEventW(security: *const c_void, manual: i32, set: i32, name: *const u16) -> *mut c_void;
    fn SetEvent(event: *mut c_void) -> i32;
    fn GetCurrentProcessId() -> u32;
}

const COMMITTED: u32 = 0x1000;
const NO_ACCESS: u32 = 0x01;
const GUARD: u32 = 0x100;
pub(crate) const READ_WRITE: u32 = 0x04;
const EXECUTE_READ_WRITE: u32 = 0x40;

/// Whether `length` bytes at `address` can be read now.
unsafe fn readable(address: usize, length: usize) -> bool {
    let mut at = address;
    while at < address + length {
        let mut r: Region = std::mem::zeroed();
        if VirtualQuery(at as *const c_void, &mut r, std::mem::size_of::<Region>()) == 0 || r.state != COMMITTED || r.protect & (NO_ACCESS | GUARD) != 0 || r.protect == 0 {
            return false;
        }
        at = r.base as usize + r.size;
    }
    true
}

pub(crate) unsafe fn bytes<'a>(address: usize, length: usize) -> Option<&'a [u8]> {
    readable(address, length).then(|| std::slice::from_raw_parts(address as *const u8, length))
}

/// Whether the game's image of this build is mapped at `base`, by its
/// header: a program for this processor, of this size and this date.
unsafe fn is_game(base: usize) -> bool {
    let Some(head) = bytes(base, 0x400) else { return false };
    if &head[..2] != b"MZ" {
        return false;
    }
    let pe = u32::from_le_bytes([head[0x3c], head[0x3d], head[0x3e], head[0x3f]]) as usize;
    if pe + 0x60 > head.len() || &head[pe..pe + 4] != b"PE\0\0" {
        return false;
    }
    let word = |at: usize| u32::from_le_bytes([head[at], head[at + 1], head[at + 2], head[at + 3]]);
    word(pe + 8) == IMAGE_TIME && word(pe + 24 + 56) == IMAGE_SIZE
}

/// Where the game's image is: at its preferred address, else wherever a
/// mapping starts with its header.
unsafe fn game_base() -> Option<usize> {
    if is_game(PREFERRED) {
        return Some(PREFERRED);
    }
    let mut at = 0x1_0000usize;
    while at < 0x7fff_0000_0000 {
        let mut r: Region = std::mem::zeroed();
        if VirtualQuery(at as *const c_void, &mut r, std::mem::size_of::<Region>()) == 0 {
            break;
        }
        let start = r.base as usize;
        if r.state == COMMITTED && start == r.allocation_base as usize && is_game(start) {
            return Some(start);
        }
        at = start + r.size.max(0x1000);
    }
    None
}

/// Writes `new` at `address`, the page made writable for the time of it.
pub(crate) unsafe fn write(address: usize, new: &[u8], writable: u32) -> bool {
    let mut old = 0u32;
    if VirtualProtect(address as *mut c_void, new.len(), writable, &mut old) == 0 {
        return false;
    }
    std::ptr::copy_nonoverlapping(new.as_ptr(), address as *mut u8, new.len());
    let mut back = 0u32;
    VirtualProtect(address as *mut c_void, new.len(), old, &mut back);
    FlushInstructionCache(GetCurrentProcess(), address as *const c_void, new.len());
    true
}

/// What the game's image holds at the two places: ready to be changed, not
/// there yet (the engine is still loading it), already changed, or another
/// build's.
#[derive(Debug, PartialEq, Clone, Copy)]
pub enum State {
    Ready,
    NotYet,
    Done,
    Other,
}

/// Tells the state from the bytes at the hint's function, the table's entry
/// and the code that entry should point to. Zeros are an image not filled in
/// yet; the entry points at the game's own code only once the engine has
/// moved the image's addresses to where it mapped it.
pub fn state(base: usize, hint: &[u8], slot: usize, entry: &[u8], ours: usize) -> State {
    let hint_done = hint.starts_with(&HINT_NOW[..HINT_WAS.len()]);
    let empty = hint.iter().all(|b| *b == 0) || slot == 0 || entry.iter().all(|b| *b == 0);
    if empty {
        return State::NotYet;
    }
    if !(hint.starts_with(&HINT_WAS) || hint_done) || !entry.starts_with(&ENTRY_WAS) {
        return State::Other;
    }
    if slot == ours && hint_done {
        return State::Done;
    }
    if slot == base + ENTRY_RVA || slot == ours {
        return State::Ready;
    }
    // The entry still as the file has it, for another address: not moved yet.
    if slot == PREFERRED + ENTRY_RVA {
        return State::NotYet;
    }
    State::Other
}

/// Looks for the game and changes the two places, once. What it found.
unsafe fn settle() -> State {
    let Some(base) = game_base() else { return State::NotYet };
    let (Some(hint), Some(slot), Some(entry)) = (bytes(base + HINT_RVA, HINT_NOW.len()), bytes(base + SLOT_RVA, 8), bytes(base + ENTRY_RVA, ENTRY_WAS.len())) else {
        return State::NotYet;
    };
    let ours = on_achievement as *const () as usize;
    let slot = usize::from_le_bytes(slot.try_into().unwrap_or([0; 8]));
    let found = state(base, hint, slot, entry, ours);
    if found != State::Ready {
        return found;
    }
    GAME_ENTRY.store(base + ENTRY_RVA, Ordering::SeqCst);
    if !write(base + SLOT_RVA, &ours.to_le_bytes(), READ_WRITE) {
        said(&format!("the table's entry could not be written at {:#x}", base + SLOT_RVA));
        return State::Other;
    }
    if !write(base + HINT_RVA, &HINT_NOW, EXECUTE_READ_WRITE) {
        said(&format!("the connectivity answer could not be written at {:#x}", base + HINT_RVA));
        return State::Other;
    }
    said(&format!("game 1.0.2.1 found at {base:#x}: achievements are kept in {}", file().display()));
    if std::env::var("CTA_PROGRESS").map_or(true, |v| v.trim() != "0") {
        if let Err(e) = progress::hook(base) {
            said(&format!("progress: {e}: the game's activity is not seen"));
        }
    }
    if std::env::var("CTA_PHOTO_GAME").map_or(true, |v| v.trim() != "0") {
        // In the request's place: a jump to ours (mov rax, ours; jmp rax).
        let mut jump = [0x48, 0xb8, 0, 0, 0, 0, 0, 0, 0, 0, 0xff, 0xe0];
        jump[2..10].copy_from_slice(&(on_photo as *const () as usize).to_le_bytes());
        let name: Vec<u16> = format!("Local\\CTA-Game-Photo-{}", GetCurrentProcessId()).encode_utf16().chain([0]).collect();
        PHOTO_EVENT.store(CreateEventW(std::ptr::null(), 0, 0, name.as_ptr()) as usize, Ordering::SeqCst);
        let there = bytes(base + PHOTO_RVA, HINT_WAS.len()).is_some_and(|b| b == HINT_WAS);
        if !there || !write(base + PHOTO_RVA, &jump, EXECUTE_READ_WRITE) {
            said("the game's photo request is not where this file knows it: its photos are not seen");
        } else if let Err(e) = photo::hook() {
            said(&format!("the frames shown cannot be read ({e}): the game's photos are left to a launcher"));
        }
    }
    State::Done
}

/// In the game's place when it asks for an achievement's update: the number
/// and the percentage are kept, then the game's own entry runs.
unsafe extern "system" fn on_achievement(this: usize, player: usize, id: usize, percent: usize, outcome: usize, more: usize) -> usize {
    // Nothing here may stop the game: what cannot be kept is only said.
    keep(id as u32 as i32, percent as u32 as i32);
    match GAME_ENTRY.load(Ordering::SeqCst) {
        0 => 0,
        entry => std::mem::transmute::<usize, Entry>(entry)(this, player, id, percent, outcome, more),
    }
}

/// In the game's place when it asks the console for a screenshot: said in
/// the log for a launcher to take the picture, and the game is answered as
/// the console does once it has one (a local id, then the formats there
/// are: 1, SDR), the public API's 256 bytes.
unsafe extern "system" fn on_photo(_user: usize, result: *mut u8) -> i32 {
    match PHOTO_EVENT.load(Ordering::SeqCst) {
        0 => {}
        event => {
            SetEvent(event as *mut c_void);
        }
    }
    photo::ask();
    said(PHOTO_ASKED);
    // An engine that writes a frame on demand (a file named `now` in its capture folder, which
    // `CTA_PHOTO_NOW` names): asked too. Its picture is taken before its own panels are drawn;
    // a launcher keeps that one when it comes, ours otherwise.
    static NOW: std::sync::OnceLock<Option<PathBuf>> = std::sync::OnceLock::new();
    if let Some(folder) = NOW.get_or_init(|| std::env::var_os("CTA_PHOTO_NOW").filter(|v| !v.is_empty()).map(PathBuf::from)) {
        let _ = std::fs::write(folder.join("now"), b"");
    }
    if !result.is_null() {
        const ID: &[u8] = b"cta-photo\0";
        std::ptr::copy_nonoverlapping(ID.as_ptr(), result, ID.len());
        result.add(252).cast::<u32>().write_unaligned(1);
    }
    0
}

/// The file of the achievements.
pub(crate) fn file() -> PathBuf {
    if let Some(named) = std::env::var_os("CTA_ACHIEVEMENTS_FILE").filter(|v| !v.is_empty()) {
        return PathBuf::from(named);
    }
    let data = std::env::var_os("LARP_DATA_DIR").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("."));
    data.join("7952987A").join("achievements.txt")
}

/// Says `what` in the log beside the achievements' file (kept under 256 KiB).
pub(crate) fn said(what: &str) {
    use std::io::Write;
    let log = file().with_file_name("achievements-plugin.log");
    if std::fs::metadata(&log).is_ok_and(|m| m.len() > 256 * 1024) {
        let _ = std::fs::remove_file(&log);
    }
    if let Some(dir) = log.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(&log) {
        let _ = writeln!(f, "{} {what}", now());
    }
}

pub(crate) fn now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

/// The file's lines by achievement: the percentage and when. Lines that are
/// not understood are dropped at the next write, as our engine does.
pub fn parse(text: &str) -> BTreeMap<u32, (u32, u64)> {
    text.lines()
        .filter_map(|line| {
            let mut parts = line.split('\t');
            let id: u32 = parts.next()?.trim().parse().ok()?;
            let percent: u32 = parts.next()?.trim().parse().ok()?;
            let at: u64 = parts.next().and_then(|a| a.trim().parse().ok()).unwrap_or(0);
            Some((id, (percent.min(100), at)))
        })
        .collect()
}

/// `all` with achievement `id` at `percent`, reached at `at`: whether that
/// is further than the file had it. Nothing reached is ever taken back, and
/// a number or a percentage the game cannot mean is left out.
pub fn merge(all: &mut BTreeMap<u32, (u32, u64)>, id: i32, percent: i32, at: u64) -> bool {
    if !(0..=9999).contains(&id) || !(1..=100).contains(&percent) {
        return false;
    }
    let (id, percent) = (id as u32, percent as u32);
    if all.get(&id).is_some_and(|had| had.0 >= percent) {
        return false;
    }
    all.insert(id, (percent, at));
    true
}

/// The file's first line, as our engine writes it.
pub const HEAD: &str = "# id\tpercent\twhen (Unix seconds)\n";

pub fn text(all: &BTreeMap<u32, (u32, u64)>) -> String {
    HEAD.chars().chain(all.iter().flat_map(|(id, (percent, at))| format!("{id}\t{percent}\t{at}\n").chars().collect::<Vec<_>>())).collect()
}

/// Keeps one update in `path`, through a new file put in its place: a
/// reader never sees half of it. Whether the file changed.
pub fn keep_in(path: &Path, id: i32, percent: i32, at: u64) -> std::io::Result<bool> {
    let mut all = parse(&std::fs::read_to_string(path).unwrap_or_default());
    if !merge(&mut all, id, percent, at) {
        return Ok(false);
    }
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let new = path.with_extension("txt.new");
    std::fs::write(&new, text(&all))?;
    std::fs::rename(&new, path)?;
    Ok(true)
}

fn keep(id: i32, percent: i32) {
    // `CTA_ACHIEVEMENTS=0`: the engine keeps them itself in the same file, which then has one writer.
    if std::env::var("CTA_ACHIEVEMENTS").is_ok_and(|v| v.trim() == "0") {
        return;
    }
    static WRITING: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _one = WRITING.lock().unwrap_or_else(|e| e.into_inner());
    match keep_in(&file(), id, percent, now()) {
        Ok(true) => said(&format!("achievement {id}: {percent} %")),
        Ok(false) => said(&format!("achievement {id}: {percent} % asked, nothing new")),
        Err(e) => said(&format!("achievement {id}: {percent} % not written: {e}")),
    }
}

/// Windows calls this when the engine loads the file: the game is looked for
/// from another thread, every few milliseconds, until it is there (the engine
/// loads its mods before the game), for ten minutes at most.
#[no_mangle]
#[allow(non_snake_case)]
pub unsafe extern "system" fn DllMain(module: *mut c_void, reason: u32, _: *mut c_void) -> i32 {
    if reason == 1 {
        DisableThreadLibraryCalls(module);
        std::thread::spawn(|| {
            let began = std::time::Instant::now();
            loop {
                match unsafe { settle() } {
                    State::Done => break,
                    State::Other => {
                        said("the game's image is not build 1.0.2.1 as this file knows it: nothing changed, no achievement kept");
                        break;
                    }
                    State::Ready | State::NotYet if began.elapsed().as_secs() > 600 => {
                        said("no game found after ten minutes: nothing changed");
                        break;
                    }
                    State::Ready | State::NotYet => std::thread::sleep(std::time::Duration::from_millis(5)),
                }
            }
        });
    }
    1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_file_keeps_the_furthest_of_each_achievement() {
        let dir = std::env::temp_dir().join(format!("cta-succes-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let path = dir.join("7952987A").join("achievements.txt");
        assert!(keep_in(&path, 7, 100, 1000).unwrap());
        assert!(keep_in(&path, 12, 50, 1001).unwrap());
        assert!(!keep_in(&path, 12, 50, 1002).unwrap() && !keep_in(&path, 12, 20, 1003).unwrap() && !keep_in(&path, 7, 100, 1004).unwrap());
        assert!(keep_in(&path, 12, 100, 1005).unwrap());
        // What the game cannot mean is left out: no number, no percentage, too much of either.
        for (id, percent) in [(-1, 100), (3, 0), (3, 101), (10000, 100), (3, -5)] {
            assert!(!keep_in(&path, id, percent, 1).unwrap(), "{id} {percent}");
        }
        assert_eq!(std::fs::read_to_string(&path).unwrap(), format!("{HEAD}7\t100\t1000\n12\t100\t1005\n"));
        // Our engine's own file reads the same, a line not understood dropped.
        assert_eq!(parse("7\t100\t1000\r\nwhat\n9\t250\n"), BTreeMap::from([(7, (100, 1000)), (9, (100, 0))]));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn only_this_build_ready_to_be_changed_is_changed() {
        let (base, ours) = (0x1_4000_0000usize, 0x7ff0_0000_1000usize);
        let (hint, entry) = (HINT_WAS.to_vec(), ENTRY_WAS.to_vec());
        assert_eq!(state(base, &hint, base + ENTRY_RVA, &entry, ours), State::Ready);
        // Mapped elsewhere: ready once the engine moved the addresses, not before.
        assert_eq!(state(0x2_0000_0000, &hint, 0x2_0000_0000 + ENTRY_RVA, &entry, ours), State::Ready);
        assert_eq!(state(0x2_0000_0000, &hint, PREFERRED + ENTRY_RVA, &entry, ours), State::NotYet);
        // Not filled in yet.
        assert_eq!(state(base, &[0; 16], base + ENTRY_RVA, &entry, ours), State::NotYet);
        assert_eq!(state(base, &hint, 0, &entry, ours), State::NotYet);
        // Already ours, and never twice.
        assert_eq!(state(base, &HINT_NOW, ours, &entry, ours), State::Done);
        // Another build: other code there, or the entry pointing elsewhere.
        let mut other = hint.clone();
        other[3] = 0x56;
        assert_eq!(state(base, &other, base + ENTRY_RVA, &entry, ours), State::Other);
        assert_eq!(state(base, &hint, base + ENTRY_RVA + 0x10, &entry, ours), State::Other);
        assert_eq!(state(base, &hint, base + ENTRY_RVA, &[0x40, 0x53, 0x48, 0x83, 0xec, 0x20], ours), State::Other);
    }
}
