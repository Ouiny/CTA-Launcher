//! What the game tells the console about the player, kept for a launcher:
//! the story's percentage and its three other "hero" figures, and the five
//! numbers of its presence (kind of game, activity, region, character,
//! chapter). The game hands them to the console's services, which an engine
//! does not have; they are read on the way, from the game's own image
//! (build 1.0.2.1 only), and written beside the achievements' file.
//!
//! The figures are four numbers the game keeps in a table of its own, read
//! every two seconds. The presence comes through one function, whose start
//! is replaced by a jump to [`on_presence`]; the start itself is kept aside
//! and run after it, so the game goes on as it did.

use std::collections::BTreeMap;
use std::ffi::c_void;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

/// The function given the presence `(player, _, fields*)`, and how it starts:
/// eight registers kept and room made, nothing that depends on where it is.
const PRESENCE_RVA: usize = 0x01c0_d130;
const PRESENCE_WAS: [u8; 19] = [0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57, 0x55, 0x53, 0x48, 0x81, 0xec, 0xe8, 0x00, 0x00, 0x00];
/// The game's readers of one field `(fields*, index)`: its number (0 to 4), its
/// kind (0: a whole number) and its value `(fields*, index, value*)`.
const FIELD_RVA: usize = 0x0209_8790;
const KIND_RVA: usize = 0x03dc_c7e0;
const VALUE_RVA: usize = 0x0152_d6b0;
/// The figures: four of twelve bytes, the number first.
const FIGURES_RVA: usize = 0x0856_c700;

/// The fields by number, as the game names them to the console.
pub const FIELDS: [&str; 5] = ["GameType", "Activity", "Region", "Ped", "Chapter"];
/// The figures by number: the first is the story's percentage.
pub const FIGURES: [&str; 4] = ["CompletionPercent", "HeroStat2", "HeroStat3", "HeroStat4"];

static BASE: AtomicUsize = AtomicUsize::new(0);
/// The start kept aside, followed by a jump to the rest of the function.
static GAME_PRESENCE: AtomicUsize = AtomicUsize::new(0);
static KEPT: Mutex<BTreeMap<String, String>> = Mutex::new(BTreeMap::new());

#[link(name = "kernel32")]
extern "system" {
    fn VirtualAlloc(address: *const c_void, size: usize, kind: u32, protect: u32) -> *mut c_void;
}

type Presence = unsafe extern "system" fn(usize, usize, usize, usize) -> usize;
type Reader = unsafe extern "system" fn(usize, usize) -> usize;
type Value = unsafe extern "system" fn(usize, usize, *mut i32) -> usize;

/// The file: beside the achievements', `progress.txt`.
fn file() -> PathBuf {
    crate::file().with_file_name("progress.txt")
}

/// The file's text: a name, its value and when it was last seen to change.
pub fn text(all: &BTreeMap<String, String>) -> String {
    "# what\tvalue\twhen (Unix seconds)\n".chars().chain(all.iter().flat_map(|(k, v)| format!("{k}\t{v}\n").chars().collect::<Vec<_>>())).collect()
}

/// `all` with `what` at `value`, seen at `at`: whether that is new.
pub fn merge(all: &mut BTreeMap<String, String>, what: &str, value: &str, at: u64) -> bool {
    if all.get(what).is_some_and(|had| had.split('\t').next() == Some(value)) {
        return false;
    }
    all.insert(what.to_string(), format!("{value}\t{at}"));
    true
}

/// The file's lines by name, for a start with what an earlier game left.
pub fn parse(text: &str) -> BTreeMap<String, String> {
    text.lines().filter(|l| !l.starts_with('#')).filter_map(|l| l.split_once('\t').map(|(k, v)| (k.trim().to_string(), v.to_string()))).filter(|(k, _)| FIELDS.contains(&k.as_str()) || FIGURES.contains(&k.as_str())).collect()
}

fn write_in(path: &Path, all: &BTreeMap<String, String>) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let new = path.with_extension("txt.new");
    std::fs::write(&new, text(all))?;
    std::fs::rename(&new, path)
}

/// Keeps what changed among `seen`, in the file and in the log.
fn keep(seen: &[(&str, String)]) {
    let mut all = KEPT.lock().unwrap_or_else(|e| e.into_inner());
    let at = crate::now();
    let new: Vec<String> = seen.iter().filter(|(k, v)| merge(&mut all, k, v, at)).map(|(k, v)| format!("{k} = {v}")).collect();
    if new.is_empty() {
        return;
    }
    match write_in(&file(), &all) {
        Ok(()) => crate::said(&format!("progress: {}", new.join(", "))),
        Err(e) => crate::said(&format!("progress: {} not written: {e}", new.join(", "))),
    }
}

/// A figure as written: a number the game can mean, to two decimals.
pub fn figure(v: f32) -> Option<String> {
    (v.is_finite() && v > 0.0 && v < 1.0e9).then(|| format!("{v:.2}"))
}

/// In the game's place when it is given the presence: the fields that are
/// whole numbers are kept, then the game's own function runs.
unsafe extern "system" fn on_presence(player: usize, b: usize, fields: usize, d: usize) -> usize {
    let base = BASE.load(Ordering::SeqCst);
    if base != 0 && fields != 0 && crate::bytes(fields, 12).is_some() {
        let count = (fields as *const i32).read_unaligned();
        let set = ((fields + 4) as *const u64).read_unaligned();
        let (field, kind, value): (Reader, Reader, Value) = (std::mem::transmute(base + FIELD_RVA), std::mem::transmute(base + KIND_RVA), std::mem::transmute(base + VALUE_RVA));
        let mut seen = Vec::new();
        // As the game reads them: only fields said to be there, of its five, whole numbers.
        for i in 0..count.clamp(0, 5) as usize {
            if set >> i & 1 == 0 {
                break;
            }
            let n = field(fields, i) as u32 as usize;
            if n >= FIELDS.len() || kind(fields, i) as u32 != 0 {
                break;
            }
            let mut v = 0i32;
            if value(fields, i, &mut v) as u8 != 0 {
                seen.push((FIELDS[n], v.to_string()));
            }
        }
        keep(&seen);
    }
    match GAME_PRESENCE.load(Ordering::SeqCst) {
        0 => 0,
        game => std::mem::transmute::<usize, Presence>(game)(player, b, fields, d),
    }
}

/// Starts keeping the game's figures and presence, the game's image at `base`.
pub unsafe fn hook(base: usize) -> Result<(), String> {
    if let Ok(had) = std::fs::read_to_string(file()) {
        *KEPT.lock().unwrap_or_else(|e| e.into_inner()) = parse(&had);
    }
    BASE.store(base, Ordering::SeqCst);
    std::thread::spawn(move || loop {
        std::thread::sleep(std::time::Duration::from_secs(2));
        let Some(table) = (unsafe { crate::bytes(base + FIGURES_RVA, 12 * FIGURES.len()) }) else { continue };
        let seen: Vec<(&str, String)> = FIGURES.iter().enumerate().filter_map(|(i, name)| Some((*name, figure(f32::from_le_bytes(table[12 * i..12 * i + 4].try_into().ok()?))?))).collect();
        keep(&seen);
    });
    let at = base + PRESENCE_RVA;
    if crate::bytes(at, PRESENCE_WAS.len()).is_none_or(|b| b != PRESENCE_WAS) {
        return Err("the presence function is not where this file knows it".into());
    }
    // The start kept aside, then `jmp [rip]` to what follows it.
    let aside = VirtualAlloc(std::ptr::null(), 64, 0x3000, 0x40) as usize;
    if aside == 0 {
        return Err("no room for the function's start".into());
    }
    let mut code = PRESENCE_WAS.to_vec();
    code.extend([0xff, 0x25, 0, 0, 0, 0]);
    code.extend((at + PRESENCE_WAS.len()).to_le_bytes());
    std::ptr::copy_nonoverlapping(code.as_ptr(), aside as *mut u8, code.len());
    GAME_PRESENCE.store(aside, Ordering::SeqCst);
    // In the start's place: mov rax, ours; jmp rax.
    let mut jump = [0x48, 0xb8, 0, 0, 0, 0, 0, 0, 0, 0, 0xff, 0xe0];
    jump[2..10].copy_from_slice(&(on_presence as *const () as usize).to_le_bytes());
    if !crate::write(at, &jump, 0x40) {
        return Err("the presence function could not be changed".into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_file_keeps_the_last_value_of_each_and_when_it_changed() {
        let mut all = BTreeMap::new();
        assert!(merge(&mut all, "Region", "3", 100) && !merge(&mut all, "Region", "3", 200) && merge(&mut all, "CompletionPercent", "12.50", 150));
        assert!(merge(&mut all, "Region", "4", 300));
        let t = text(&all);
        assert_eq!(t, "# what\tvalue\twhen (Unix seconds)\nCompletionPercent\t12.50\t150\nRegion\t4\t300\n");
        // Read again, a line that is none of the game's names is dropped.
        assert_eq!(parse(&format!("{t}Other\t1\t2\n")), all);
        assert!(!merge(&mut all, "Region", "4", 400));
    }

    #[test]
    fn a_figure_is_a_number_the_game_can_mean() {
        assert_eq!((figure(12.5), figure(0.0), figure(f32::NAN), figure(-1.0), figure(100.0)), (Some("12.50".into()), None, None, None, Some("100.00".into())));
    }
}
