//! What the quick menu over the running game asks of the host: the engine's
//! settings changed meanwhile, and the figures its log gives of this run.
//!
//! The engine reads `settings.ini` once, before the title starts
//! (`larp_hle::settings::load`), and its own menu over the game (F10) keeps
//! the file's text from then on and writes all of it at each change there.
//! A value the launcher wrote while the game runs would not reach the game,
//! and the next change in F10 would put the old one back. So a change asked
//! from the quick menu is kept here and written once the game has ended,
//! where it takes effect at the next start. A key that F10 changed after the
//! quick menu's change keeps the value F10 gave it, the later of the two.
//!
//! The engine writes a line of frames per second and one of the card's
//! memory every five seconds into its log (`larp_gpu::host`); the quick menu
//! shows the last ones while they are recent, and nothing otherwise.

use std::collections::BTreeMap;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use serde_json::{json, Value};

use crate::backend;

/// One change waiting for the game to end: its value, and the file's value
/// when it was asked (what F10 may have changed since).
struct Pending {
    key: String,
    value: String,
    was: String,
}

static QUEUE: Mutex<Vec<Pending>> = Mutex::new(Vec::new());
/// The running game's log (`play.log`), while there is one.
static LOG: Mutex<Option<PathBuf>> = Mutex::new(None);

fn queue_lock() -> std::sync::MutexGuard<'static, Vec<Pending>> {
    QUEUE.lock().unwrap_or_else(|e| e.into_inner())
}

/// Whether a change of `key` asked during the game is written at once: the
/// engine reads the file again (`live`) and says the option takes effect
/// while the title runs.
///
/// Not the frame generation's two options while the engine's own generator
/// (MVFG) is the one chosen or asked for: changing how many pictures it makes
/// during the game lost the card twice in four tries (device removed a moment
/// after the change), so those wait for the next start.
pub fn at_once(root: &Path, key: &str, value: &str, live: bool) -> bool {
    let known = backend::larp_settings(root);
    let mvfg = known.iter().any(|s| s.key == "frame_generator" && s.value == "mvfg") || (key == "frame_generator" && value == "mvfg");
    if mvfg && matches!(key, "frame_generation" | "frame_generator") {
        return false;
    }
    live && known.iter().any(|s| s.key == key && matches!(s.when.as_str(), "now" | "reset"))
}

/// Keeps `key = value` for the end of the run: only a value the file lists
/// for that key. Asking for the file's own value again takes the change back.
pub fn queue(root: &Path, key: &str, value: &str) -> Result<(), String> {
    let known = backend::larp_settings(root);
    let s = known.iter().find(|s| s.key == key).ok_or("Réglage inconnu")?;
    if !s.values.iter().any(|v| v == value) {
        return Err(format!("Valeur refusée pour {key} : {value}"));
    }
    let mut q = queue_lock();
    q.retain(|p| p.key != key);
    if s.value != value {
        q.push(Pending { key: key.into(), value: value.into(), was: s.value.clone() });
    }
    Ok(())
}

/// The changes waiting, by key.
pub fn queued() -> BTreeMap<String, String> {
    queue_lock().iter().map(|p| (p.key.clone(), p.value.clone())).collect()
}

/// What to write once the game ended, from the waiting changes and the
/// file's values now: `(written, kept)`, kept being the keys F10 changed
/// after the quick menu did.
fn sort_out(pending: &[Pending], now: &[backend::LarpSetting]) -> (Vec<(String, String)>, Vec<String>) {
    let (mut write, mut kept) = (Vec::new(), Vec::new());
    for p in pending {
        match now.iter().find(|s| s.key == p.key) {
            Some(s) if s.value != p.was && s.value != p.value => kept.push(p.key.clone()),
            Some(s) if s.value == p.value => {}
            _ => write.push((p.key.clone(), p.value.clone())),
        }
    }
    (write, kept)
}

/// Writes the waiting changes (the game has ended) and forgets them: what was
/// written, and the keys left as F10 set them.
pub fn flush(root: &Path) -> Value {
    let pending = std::mem::take(&mut *queue_lock());
    if pending.is_empty() {
        return json!({"type": "larp_queue_done", "written": [], "kept": []});
    }
    let (write, kept) = sort_out(&pending, &backend::larp_settings(root));
    let mut written = Vec::new();
    let mut failed = Vec::new();
    for (k, v) in &write {
        match backend::set_larp_setting(root, k, v) {
            Ok(()) => written.push(k.clone()),
            Err(e) => failed.push(format!("{k}: {e}")),
        }
    }
    json!({"type": "larp_queue_done", "written": written, "kept": kept, "failed": failed})
}

/// The log of the run that starts, or none once it ended.
pub fn set_log(log: Option<PathBuf>) {
    *LOG.lock().unwrap_or_else(|e| e.into_inner()) = log;
}

/// The last frames-per-second line and the last card memory line of the
/// running game's log, while the first is at most `FRESH` seconds old.
pub fn figures() -> Value {
    let path = LOG.lock().unwrap_or_else(|e| e.into_inner()).clone();
    let tail = path.and_then(|p| read_tail(&p, 64 * 1024));
    let now = chrono::Utc::now().naive_utc();
    match tail.and_then(|t| figures_in(&t, now)) {
        Some(f) => json!({"type": "run_now", "fps": f.fps, "ms": f.ms, "card": f.card, "budget": f.budget, "age": f.age}),
        None => json!({"type": "run_now"}),
    }
}

/// Older than this, a figure is not shown: the engine writes one every five
/// seconds, so a missing line means the game is held or not drawing.
const FRESH: i64 = 15;

#[derive(Debug, PartialEq)]
struct Figures {
    fps: f64,
    ms: f64,
    /// The card's own memory in use and the budget Windows gives, MB.
    card: Option<u64>,
    budget: Option<u64>,
    /// Seconds since the frames line was written.
    age: i64,
}

fn read_tail(path: &Path, most: u64) -> Option<String> {
    let mut f = std::fs::File::open(path).ok()?;
    let len = f.metadata().ok()?.len();
    f.seek(SeekFrom::Start(len.saturating_sub(most))).ok()?;
    let mut bytes = Vec::new();
    f.read_to_end(&mut bytes).ok()?;
    Some(String::from_utf8_lossy(&bytes).into_owned())
}

fn figures_in(text: &str, now: chrono::NaiveDateTime) -> Option<Figures> {
    let stamp = regex::Regex::new(r"(\d{4}-\d\d-\d\dT\d\d:\d\d:\d\d(?:\.\d+)?)Z").ok()?;
    let frames = regex::Regex::new(r"\s(\d+(?:\.\d+)?) fps, (\d+(?:\.\d+)?) ms/frame").ok()?;
    let card = regex::Regex::new(r"the card's own in use (\d+) MB of a budget of (\d+) MB").ok()?;
    let line = text.lines().rev().find(|l| frames.is_match(l))?;
    let at = chrono::NaiveDateTime::parse_from_str(&stamp.captures(line)?[1], "%Y-%m-%dT%H:%M:%S%.f").ok()?;
    let age = (now - at).num_seconds();
    if !(-2..=FRESH).contains(&age) {
        return None;
    }
    let c = frames.captures(line)?;
    let mem = text.lines().rev().find_map(|l| card.captures(l).map(|m| (m[1].parse().ok(), m[2].parse().ok())));
    Some(Figures {
        fps: c[1].parse().ok()?,
        ms: c[2].parse().ok()?,
        card: mem.and_then(|m| m.0),
        budget: mem.and_then(|m| m.1),
        age: age.max(0),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const LOG: &str = "\x1b[2m2026-12-12T16:18:34.586724Z\x1b[0m \x1b[32m INFO\x1b[0m \x1b[2mlarp_gpu::host\x1b[0m\x1b[2m:\x1b[0m 60.2 fps, 16.6 ms/frame (0.2 ms preparing), 11 draws/frame; the card about 5% busy
\x1b[2m2026-12-12T16:18:34.586737Z\x1b[0m \x1b[32m INFO\x1b[0m \x1b[2mlarp_gpu::host\x1b[0m\x1b[2m:\x1b[0m   card memory, the system's count: the card's own in use 2188 MB of a budget of 15408 MB, the PC's shared with the card in use 453 MB of 15418 MB
\x1b[2m2026-12-12T16:18:40.076651Z\x1b[0m \x1b[32m INFO\x1b[0m \x1b[2mlarp_gpu::host\x1b[0m\x1b[2m:\x1b[0m 41.0 fps, 24.4 ms/frame (4.4 ms preparing), 121 draws/frame; the card about 20% busy
\x1b[2m2026-12-12T16:18:40.076660Z\x1b[0m \x1b[32m INFO\x1b[0m \x1b[2mlarp_gpu::host\x1b[0m\x1b[2m:\x1b[0m   card memory, the system's count: the card's own in use 8427 MB of a budget of 15408 MB
\x1b[2m2026-12-12T16:18:42.994753Z\x1b[0m \x1b[32m INFO\x1b[0m \x1b[2mlarp_hle::modules::xuser\x1b[0m: something else
";

    fn at(s: &str) -> chrono::NaiveDateTime {
        chrono::NaiveDateTime::parse_from_str(s, "%Y-%m-%dT%H:%M:%S").unwrap()
    }

    #[test]
    fn the_last_figures_of_the_log_while_they_are_recent() {
        let f = figures_in(LOG, at("2026-12-12T16:18:44")).unwrap();
        assert_eq!(f, Figures { fps: 41.0, ms: 24.4, card: Some(8427), budget: Some(15408), age: 3 });
        // Too old (the game held, or not drawing): nothing rather than a stale figure.
        assert_eq!(figures_in(LOG, at("2026-12-12T16:19:10")), None);
        // A log without a frames line yet, or another day's.
        assert_eq!(figures_in("settings       x: every option at default\n", at("2026-12-12T16:18:44")), None);
        assert_eq!(figures_in(LOG, at("2026-12-13T16:18:44")), None);
    }

    fn setting(key: &str, value: &str) -> backend::LarpSetting {
        backend::LarpSetting { key: key.into(), section: "picture".into(), label: String::new(), about: String::new(), values: vec![], value: value.into(), when: String::new() }
    }

    #[test]
    fn a_change_waits_unless_f10_changed_the_same_key_after_it() {
        let pending = vec![
            Pending { key: "frame_rate".into(), value: "60".into(), was: "30".into() },
            Pending { key: "exposure".into(), value: "0.5".into(), was: "default".into() },
            Pending { key: "taa".into(), value: "1".into(), was: "default".into() },
            Pending { key: "gamma".into(), value: "20".into(), was: "default".into() },
        ];
        // F10 changed exposure after the quick menu (its value wins), set taa to the same value, left the others.
        let now = [setting("frame_rate", "30"), setting("exposure", "1.0"), setting("taa", "1"), setting("gamma", "default")];
        let (write, kept) = sort_out(&pending, &now);
        assert_eq!(write, [("frame_rate".to_string(), "60".to_string()), ("gamma".to_string(), "20".to_string())]);
        assert_eq!(kept, ["exposure"]);
    }

    #[test]
    fn only_an_option_the_engine_changes_during_the_game_is_written_at_once() {
        let root = std::env::temp_dir().join(format!("cta-quick-live-{}", std::process::id()));
        let data = root.join("larp").join("data").join("7952987A");
        std::fs::create_dir_all(&data).unwrap();
        std::fs::create_dir_all(root.join("larp").join("bin")).unwrap();
        std::fs::write(root.join("larp").join("bin").join("larp.exe"), b"..LARP_SETTINGS_WATCH..").unwrap();
        let ini = data.join("settings.ini");
        std::fs::write(&ini, "[picture]\n; Resolution. Size.\n; Values: default, 1920x1080. Takes effect at the next start (once).\nresolution = default\n; Frame rate. The cap.\n; Values: default, 30, 60. Takes effect at once. LARP_FRAME_RATE wins over it.\nframe_rate = 30\n; Upscaler. Which.\n; Values: default, fsr. Takes effect at once: the title makes its renderer's resources again.\nupscaler = default\n").unwrap();
        assert!(backend::engine_rereads(&root));
        assert!(at_once(&root, "frame_rate", "60", true));
        assert!(at_once(&root, "upscaler", "fsr", true));
        assert!(!at_once(&root, "resolution", "1920x1080", true));
        assert!(!at_once(&root, "frame_rate", "60", false));
        backend::set_larp_setting(&root, "frame_rate", "60").unwrap();
        assert!(std::fs::read_to_string(&ini).unwrap().contains("frame_rate = 60"));
        assert!(!data.join("settings.ini.cta").exists());
        // An exe of another size is read anew: one without the switch, with the layer's own frame generator.
        std::fs::write(&ini, "[picture]\n; Frame generator. Which.\n; Values: default, dlss, fsr. Takes effect at once.\nframe_generator = fsr\nfirst_person = off\n").unwrap();
        assert!(!backend::larp_settings(&root).iter().any(|s| s.values.iter().any(|v| v == "mvfg")));
        std::fs::write(root.join("larp").join("bin").join("larp.exe"), b"about: MVFG, the layer's own (any card)").unwrap();
        assert!(!backend::engine_rereads(&root));
        let now = backend::larp_settings(&root);
        assert_eq!(now.iter().find(|s| s.key == "frame_generator").unwrap().values, ["default", "dlss", "fsr", "mvfg"]);
        assert_eq!(now.iter().find(|s| s.key == "first_person").unwrap().when, "now");
        // The engine's own generator asked for, or in use: its options wait for the next start.
        assert!(at_once(&root, "frame_generator", "dlss", true));
        assert!(!at_once(&root, "frame_generator", "mvfg", true));
        backend::set_larp_setting(&root, "frame_generator", "mvfg").unwrap();
        assert!(!at_once(&root, "frame_generator", "fsr", true));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn queued_changes_are_written_when_the_game_ends() {
        let root = std::env::temp_dir().join(format!("cta-quick-{}", std::process::id()));
        let data = root.join("larp").join("data").join("7952987A");
        std::fs::create_dir_all(&data).unwrap();
        std::fs::create_dir_all(root.join("larp").join("bin")).unwrap();
        std::fs::write(root.join("larp").join("bin").join("larp.exe"), b"").unwrap();
        let ini = data.join("settings.ini");
        std::fs::write(&ini, "[picture]\n; Frame rate. The cap.\n; Values: default, 30, 60.\nframe_rate = 30\n; Gamma. Curve.\n; Values: default, 10, 20.\ngamma = default\n").unwrap();
        assert!(queue(&root, "frame_rate", "70").is_err());
        assert!(queue(&root, "nothing", "1").is_err());
        queue(&root, "frame_rate", "60").unwrap();
        queue(&root, "gamma", "20").unwrap();
        // The file's own value again takes that change back.
        queue(&root, "gamma", "default").unwrap();
        assert_eq!(queued(), BTreeMap::from([("frame_rate".to_string(), "60".to_string())]));
        // Nothing written while the game runs.
        assert!(std::fs::read_to_string(&ini).unwrap().contains("frame_rate = 30"));
        let done = flush(&root);
        assert_eq!(done["written"], json!(["frame_rate"]));
        assert!(std::fs::read_to_string(&ini).unwrap().contains("frame_rate = 60"));
        assert!(queued().is_empty());
        let _ = std::fs::remove_dir_all(&root);
    }
}
