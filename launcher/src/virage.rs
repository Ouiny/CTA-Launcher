//! The VIrage benchmark (https://github.com/VIrage-bench/VIrage, GPL-3.0-or-later): its runner flies
//! the game's camera alone over fixed routes, the same each time, and measures every picture the
//! engine presents. That is what makes two engines comparable. This file finds the tool (ours, else
//! the copy Mandy's own launcher unpacked, else a download the player asks for), says how the runner
//! must start each engine, runs it in a folder of its own, follows its passes, and keeps what its
//! report says in a history beside the launcher's other files (`virage.json`).
//!
//! The runner is started as the game is: the launcher's "game running" state, its stop button and
//! its end of the process tree apply. Nothing of the player's is changed by a run: the engine's
//! settings are copied into the run's folder (frame generation turned off there), the saves are the
//! runner's own (a new game each time), and the mods are left out where the engine has a switch.

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::fs;
use std::io::Read;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use crate::backend;
use crate::bench::Setup;

// --- The tool and its pins ---

/// A release of VIrage we trust: the SHA-256 its release page publishes for its Windows archive
/// (`SHA256SUMS`), and for a release whose files we have seen, those of its runner and of its DLL
/// (what a copy unpacked by another launcher must hold to be used as it is).
pub struct Pin {
    pub version: &'static str,
    pub zip_sha256: &'static str,
    pub exe_sha256: Option<&'static str>,
    pub dll_sha256: Option<&'static str>,
}

/// Newest first. 0.7.3 (20 Dec 2026): startup reliability and VODKA support, its archive's SHA-256
/// read from its release's `SHA256SUMS`; its runner's own was never seen here. 0.7.2 (17 Dec 2026):
/// the version Mandy's launcher pins; its runner and DLL as found in the copy that launcher unpacked,
/// the same as the package's own `manifest.json` lists.
pub const PINS: [Pin; 2] = [
    Pin { version: "0.7.3", zip_sha256: "157326c0b9a89ea5d6f0e2a7c1322a75779559e3c521ba218e2f1e714ef6be3d", exe_sha256: None, dll_sha256: None },
    Pin {
        version: "0.7.2",
        zip_sha256: "f460b2c2f6192d60245040e6ea99ec708b5ce478471a0e466d0d54da227108f5",
        exe_sha256: Some("e43b817e472319c45cad5e2d86b2a44a985df947de4d06e665f466ed364ce777"),
        dll_sha256: Some("d056ef20bbcfb06b089aa4f17c70968a00d643c44bde067cbc28a6250576cca5"),
    },
];

/// The most a download may weigh: the 0.7.2 package unpacked is 15 MB.
pub const ZIP_MOST: u64 = 64 << 20;
/// What the 0.7.2 package takes once unpacked (75 files), told before a download: its archive's own
/// size is not published.
pub const UNPACKED: u64 = 15_004_785;
/// The tracks the page offers, each a file of the package's `tracks` folder. The reference first:
/// six passes, about 11 minutes, 7.5 of them measured.
pub const TRACKS: [&str; 3] = ["virage-reference", "atlantic", "atlantic-day-night"];

pub fn package(version: &str) -> String {
    format!("virage-v{version}-win-x64")
}

pub fn url(version: &str) -> String {
    format!("https://github.com/VIrage-bench/VIrage/releases/download/v{version}/{}.zip", package(version))
}

/// Where we keep ours: `<game folder>\tools\virage\<package>`.
pub fn ours_dir(root: &Path) -> PathBuf {
    root.join("tools").join("virage")
}

/// Where Mandy's own launcher unpacks it (`%APPDATA%\app.mandy.launcher\benchmark-tools`): only read.
fn mandy_dir() -> Option<PathBuf> {
    std::env::var_os("APPDATA").map(|a| PathBuf::from(a).join("app.mandy.launcher").join("benchmark-tools"))
}

// --- SHA-256, so that a file is checked without a program run for it ---

const K: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
    0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
    0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
    0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
    0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
];

struct Sha256 {
    h: [u32; 8],
    block: [u8; 64],
    filled: usize,
    len: u64,
}

impl Sha256 {
    fn new() -> Self {
        Sha256 { h: [0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19], block: [0; 64], filled: 0, len: 0 }
    }

    fn compress(&mut self) {
        let mut w = [0u32; 64];
        for (i, c) in self.block.chunks(4).enumerate() {
            w[i] = u32::from_be_bytes([c[0], c[1], c[2], c[3]]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16].wrapping_add(s0).wrapping_add(w[i - 7]).wrapping_add(s1);
        }
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut h] = self.h;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ (!e & g);
            let t1 = h.wrapping_add(s1).wrapping_add(ch).wrapping_add(K[i]).wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(maj);
            (h, g, f, e, d, c, b, a) = (g, f, e, d.wrapping_add(t1), c, b, a, t1.wrapping_add(t2));
        }
        for (x, y) in self.h.iter_mut().zip([a, b, c, d, e, f, g, h]) {
            *x = x.wrapping_add(y);
        }
    }

    fn update(&mut self, mut data: &[u8]) {
        self.len += data.len() as u64;
        while !data.is_empty() {
            let n = (64 - self.filled).min(data.len());
            self.block[self.filled..self.filled + n].copy_from_slice(&data[..n]);
            self.filled += n;
            data = &data[n..];
            if self.filled == 64 {
                self.compress();
                self.filled = 0;
            }
        }
    }

    fn hex(mut self) -> String {
        let bits = self.len.wrapping_mul(8);
        self.update(&[0x80]);
        while self.filled != 56 {
            self.update(&[0]);
        }
        self.update(&bits.to_be_bytes());
        self.h.iter().map(|x| format!("{x:08x}")).collect()
    }
}

/// The SHA-256 of `bytes`, in lower-case hexadecimal.
#[cfg(test)]
pub fn sha256_hex(bytes: &[u8]) -> String {
    let mut s = Sha256::new();
    s.update(bytes);
    s.hex()
}

/// A file's SHA-256, read in pieces; `None` when it cannot be read.
pub fn file_sha256(path: &Path) -> Option<String> {
    let mut f = fs::File::open(path).ok()?;
    let mut s = Sha256::new();
    let mut buf = vec![0u8; 1 << 16];
    loop {
        let n = f.read(&mut buf).ok()?;
        if n == 0 {
            return Some(s.hex());
        }
        s.update(&buf[..n]);
    }
}

/// Files already checked, by path, size and time: a check is not done again until one changes.
static CHECKED: Mutex<Vec<(PathBuf, u64, Option<std::time::SystemTime>, String)>> = Mutex::new(Vec::new());

fn cached_sha256(path: &Path) -> Option<String> {
    let md = path.metadata().ok()?;
    let key = (md.len(), md.modified().ok());
    let mut seen = CHECKED.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(x) = seen.iter().find(|x| x.0 == path && (x.1, x.2) == key) {
        return Some(x.3.clone());
    }
    let hash = file_sha256(path)?;
    seen.retain(|x| x.0 != path);
    seen.push((path.to_path_buf(), key.0, key.1, hash.clone()));
    Some(hash)
}

// --- Finding the tool ---

/// The tool found: its folder, its version, and whose copy it is (`ours`, or `mandy` for the one
/// Mandy's launcher unpacked, used where it is and never written to).
#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Tool {
    pub dir: PathBuf,
    pub version: String,
    pub source: String,
}

fn manifest(dir: &Path) -> Option<Value> {
    serde_json::from_slice(&fs::read(dir.join("manifest.json")).ok()?).ok()
}

/// Whether `dir` holds the package of `pin` whole enough to run: its runner and DLL there, its
/// `manifest.json` naming this version, and both files with the SHA-256 the manifest lists for them
/// (and the pinned ones, when `pinned` asks for them: a copy we did not unpack ourselves).
fn package_ok(dir: &Path, pin: &Pin, pinned: bool) -> bool {
    let Some(m) = manifest(dir) else { return false };
    if m["version"].as_str() != Some(pin.version) {
        return false;
    }
    let want = |name: &str, own: Option<&str>| {
        let listed = m["files"][name].as_str().map(str::to_ascii_lowercase);
        let Some(found) = cached_sha256(&dir.join(name)) else { return false };
        listed.as_deref() == Some(found.as_str()) && (!pinned || own.is_some_and(|o| o.eq_ignore_ascii_case(&found)))
    };
    want("virage.exe", pin.exe_sha256) && want("tools/virage.dll", pin.dll_sha256) && dir.join("tracks").join("virage-reference.toml").is_file()
}

/// The tool to run: ours, newest pinned version first, else the copy Mandy's launcher unpacked when
/// its runner and DLL are the ones pinned. `None`: to download.
pub fn find_in(ours: &Path, mandy: Option<&Path>) -> Option<Tool> {
    for p in &PINS {
        let d = ours.join(package(p.version));
        if package_ok(&d, p, false) {
            return Some(Tool { dir: d, version: p.version.into(), source: "ours".into() });
        }
    }
    let mandy = mandy?;
    PINS.iter().filter(|p| p.exe_sha256.is_some()).find_map(|p| {
        let d = mandy.join(package(p.version));
        package_ok(&d, p, true).then(|| Tool { dir: d, version: p.version.into(), source: "mandy".into() })
    })
}

pub fn find(root: &Path) -> Option<Tool> {
    find_in(&ours_dir(root), mandy_dir().as_deref())
}

/// The tool's state for the page (`virage_tool`): found or not, and what a download would be.
pub fn state(root: &Path) -> Value {
    let p = &PINS[0];
    let offer = json!({"version": p.version, "url": url(p.version), "unpacked": UNPACKED, "most": ZIP_MOST, "licence": "GPL-3.0-or-later"});
    match find(root) {
        Some(t) => json!({"type": "virage_tool", "state": "present", "version": t.version, "source": t.source, "newest": t.version == p.version, "offer": offer, "tracks": TRACKS}),
        None => json!({"type": "virage_tool", "state": "missing", "offer": offer, "tracks": TRACKS}),
    }
}

/// Every file of an unpacked package (relative, with `/`), `manifest.json` left out.
fn files_under(dir: &Path) -> Vec<String> {
    let mut out = Vec::new();
    let mut todo = vec![PathBuf::new()];
    while let Some(rel) = todo.pop() {
        for e in fs::read_dir(dir.join(&rel)).into_iter().flatten().flatten() {
            let r = rel.join(e.file_name());
            let Ok(ty) = e.file_type() else { continue };
            if ty.is_dir() {
                todo.push(r);
            } else {
                // A link counts as a file: it is refused below, being in no manifest.
                out.push(r.to_string_lossy().replace('\\', "/"));
            }
        }
    }
    out.retain(|f| f != "manifest.json");
    out.sort();
    out
}

/// An unpacked package checked against its own `manifest.json`, itself from an archive whose SHA-256
/// was checked: the version pinned, every file it lists there with its SHA-256, and no other file.
pub fn check_unpacked(dir: &Path, pin: &Pin) -> Result<(), String> {
    let bad = || "Archive VIrage différente de celle publiée : rien n'a été installé.".to_string();
    let m = manifest(dir).ok_or_else(bad)?;
    if m["version"].as_str() != Some(pin.version) {
        return Err(bad());
    }
    let listed = m["files"].as_object().ok_or_else(bad)?;
    let found = files_under(dir);
    if found.len() != listed.len() || found.iter().any(|f| !listed.contains_key(f)) {
        return Err(bad());
    }
    for (name, sha) in listed {
        if name.contains("..") || Path::new(name).is_absolute() {
            return Err(bad());
        }
        let ok = sha.as_str().is_some_and(|s| file_sha256(&dir.join(name)).is_some_and(|f| f.eq_ignore_ascii_case(s)));
        if !ok {
            return Err(bad());
        }
    }
    Ok(())
}

/// Downloads the newest pinned version from its GitHub release into ours: the archive checked against
/// the SHA-256 pinned (and refused past `ZIP_MOST`), unpacked aside with Windows' own `tar`, checked
/// to hold its one folder and only the files its manifest lists, then put in place. Nothing of it is
/// run before that. `said` hears the step, and during the download the bytes got. `stop` cancels it.
pub fn install(root: &Path, mut said: impl FnMut(&str, u64), stop: &AtomicBool) -> Result<Tool, String> {
    let p = &PINS[0];
    let ours = ours_dir(root);
    let at = ours.join(package(p.version));
    if package_ok(&at, p, false) {
        return Ok(Tool { dir: at, version: p.version.into(), source: "ours".into() });
    }
    let tmp = ours.join(".download");
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(tmp.join("x")).map_err(|e| format!("VIrage non installé : {e}"))?;
    let done = (|| {
        let zip = tmp.join(format!("{}.zip", package(p.version)));
        let big = AtomicBool::new(false);
        let both = AtomicBool::new(false);
        said("download", 0);
        let got = backend::fetch_watched(&url(p.version), &zip, p.zip_sha256, &mut |n| {
            if n > ZIP_MOST {
                big.store(true, Ordering::SeqCst);
            }
            both.store(big.load(Ordering::SeqCst) || stop.load(Ordering::SeqCst), Ordering::SeqCst);
            said("download", n);
        }, Some(&both));
        if big.load(Ordering::SeqCst) {
            return Err("Archive VIrage trop grosse : rien n'a été installé.".to_string());
        }
        got?;
        said("unpack", 0);
        let unpacked = Command::new(backend::system32("tar.exe")).arg("-xf").arg(&zip).arg("-C").arg(tmp.join("x")).creation_flags(backend::CREATE_NO_WINDOW).status().is_ok_and(|s| s.success());
        let top: Vec<String> = fs::read_dir(tmp.join("x")).into_iter().flatten().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect();
        if !unpacked || top != [package(p.version)] {
            return Err("Archive VIrage illisible : rien n'a été installé.".to_string());
        }
        said("check", 0);
        check_unpacked(&tmp.join("x").join(package(p.version)), p)?;
        let _ = fs::remove_dir_all(&at);
        fs::rename(tmp.join("x").join(package(p.version)), &at).map_err(|e| format!("VIrage non installé : {e}"))?;
        Ok(Tool { dir: at.clone(), version: p.version.into(), source: "ours".into() })
    })();
    let _ = fs::remove_dir_all(&tmp);
    done
}

// --- How the runner starts each engine ---

/// How VIrage must start one engine, as the launcher starts it itself: the engine's program, its own
/// arguments (`--arg`), the prefix of the variables naming its data, cache and game folders
/// (`--env-prefix`), the variable it reads a DLL list from when it loads VIrage's DLL itself
/// (`--load-dlls-env`, with `--no-inject`), its shader cache (`--cache`), the settings file a run
/// starts from (copied, never changed), and the variables a run of ours gives it. `confidence` says
/// what stands behind the line: `mandy` (what Mandy's own launcher does, and a run seen finished on
/// this PC), `named` (VIrage names the engine), `untested` (worked out from the engine's launch only).
#[derive(Debug, Clone, PartialEq)]
pub struct Plan {
    pub engine: &'static str,
    pub exe: PathBuf,
    pub args: Vec<String>,
    pub prefixes: Vec<&'static str>,
    pub dll_env: Option<&'static str>,
    pub cache: PathBuf,
    pub settings: PathBuf,
    pub env: Vec<(String, String)>,
    /// The variable naming its mods folder, pointed at the run's own empty folder.
    pub mods_env: Option<&'static str>,
    /// The oldest VIrage that names the engine, when it is not the oldest pinned.
    pub needs: Option<&'static str>,
    /// The variable and value that show the engine's own full performance panel from the start, when it
    /// has one ([`panel_env`]).
    pub panel: Option<(&'static str, &'static str)>,
    pub confidence: &'static str,
}

pub const ENGINES: [&str; 4] = ["larp", "vodka", "bogdy", "mandy"];

/// The variables of other ports and of other runs a start never inherits from this PC's environment.
const NOT_INHERITED: [&str; 8] = ["LARP_", "VICTORY_", "KELVAROQ_", "BOGDY_", "LEONIDA_", "MANDY_", "BENCHMARK_", "VIRAGE_"];

/// The shader cache of a benchmark is the one the engine plays with, wherever it is (an imported
/// engine may play with the cache its own launcher filled): an empty one would have every shader
/// made again during the measure. `own` only when the one chosen is not there.
fn cache_inside(_root: &Path, chosen: PathBuf, own: PathBuf) -> PathBuf {
    if chosen.is_dir() { chosen } else { own }
}

fn s(p: &Path) -> String {
    p.display().to_string()
}

/// The plan for `engine`, from what this PC holds: `console` the profile (`series-s` or `series-x`),
/// `budget` Larp's stream budget when the player set one.
pub fn plan(root: &Path, engine: &str, console: &str, budget: Option<u32>) -> Result<Plan, String> {
    let console = if console == "series-s" { "series-s" } else { "series-x" };
    let title = |home: &Path| home.join("data").join(crate::saves::TITLE).join("settings.ini");
    let mut args = vec!["--console".to_string(), console.to_string()];
    match engine {
        // backend::launch_larp_as: `larp.exe run <game> --execute --console <c> [--stream-budget <n>] -- -skipToIIS`,
        // LARP_DATA_DIR / LARP_CACHE_DIR, LARP_DLSS_PATH / LARP_FSR_PATH, LARP_NO_MODS=1 leaves the mods out.
        // VIrage builds `<exe> run <game> --execute <args>` itself and names the `larp` port (LARP_*); it skips the
        // intro by itself (no `--title-arg` needed). Its DLL is injected (the engine reads no DLL list).
        "larp" => {
            let home = backend::larp_dir(root).ok_or("Moteur Larp introuvable (larp\\bin\\larp.exe)")?;
            let bin = home.join("bin");
            if let Some(b) = budget {
                args.extend(["--stream-budget".to_string(), b.to_string()]);
            }
            let mut env = vec![("LARP_DLSS_PATH".into(), s(&bin.join("dlss"))), ("LARP_FSR_PATH".into(), s(&bin.join("fsr")))];
            if backend::city_engine(root) {
                env.extend(backend::larp_passed(root).into_iter().map(|(k, v)| (k.to_string(), v)));
            }
            // Not the engine's Safe Mode after a crash (its marker is in the cache, shared with the player's games):
            // it changes the window and the mods, and the measure would not be the engine's as it plays.
            env.extend([("LARP_NO_MODS".into(), "1".into()), ("LARP_FRAME_GENERATION".into(), "off".into()), ("LARP_SAFE_MODE".into(), "0".into())]);
            // Its panel (F9): `medium` is the whole one (`mini` the one line), as the launcher's own start names them.
            Ok(Plan { engine: "larp", exe: bin.join("larp.exe"), args, prefixes: vec!["LARP_"], dll_env: None, cache: home.join("cache"), settings: title(&home), env, mods_env: None, needs: None, panel: Some(("LARP_PERF_OVERLAY", "medium")), confidence: "named" })
        }
        // vodka::engine_command + command: `vodka.exe run <game> --execute --console <c>`, LARP_* folders, its
        // shader replacements and vendor folders, LARP_MODS_DIR its own mods folder (here the run's, empty)
        // and LARP_NO_MODS=1 (the engine names both). VIrage names VODKA from 0.7.3 on (title found once
        // VODKA starts its own threads); its DLL is injected.
        "vodka" => {
            let home = crate::vodka::dir(root).ok_or("Moteur Vodka introuvable (vodka\\bin\\vodka.exe)")?;
            let bin = home.join("bin");
            let mut env = vec![("LARP_LOG".into(), "info".into()), ("NO_COLOR".into(), "1".into()), ("LARP_SHADER_REPLACE".into(), s(&bin.join("shader-replace")))];
            env.extend(crate::vodka::runtimes_env(root).into_iter().map(|(k, v)| (k.to_string(), s(&v))));
            env.extend(backend::vodka_passed(root).into_iter().map(|(k, v)| (k.to_string(), v)));
            env.extend([("LARP_NO_MODS".into(), "1".into()), ("LARP_FRAME_GENERATION".into(), "off".into())]);
            Ok(Plan { engine: "vodka", exe: bin.join("vodka.exe"), args, prefixes: vec!["LARP_"], dll_env: None, cache: home.join("cache"), settings: title(&home), env, mods_env: Some("LARP_MODS_DIR"), needs: Some("0.7.3"), panel: Some(("LARP_PERF_OVERLAY", "1")), confidence: "named" })
        }
        // bogdy::launch runs PLAY_AMD.ps1, which starts `victory-amd.exe run <game> --execute --console <c> -- -skipToIIS`
        // with BOGDY_CACHE_DIR / BOGDY_DATA_DIR / BOGDY_GAME_DIR and BOGDY_FSR_PATH, BOGDY_PRELOAD_THREADS=max, and
        // more values chosen by the card (ENV_AMD.ps1) that are not made here. The engine names BOGDY_NO_MODS and
        // BOGDY_FRAME_GENERATION. VIrage names no such port: untested.
        "bogdy" => {
            let home = crate::bogdy::dir(root).ok_or("Moteur VIctory Bogdy introuvable (bogdy\\bin\\victory-amd.exe)")?;
            let bin = home.join("bin");
            let cache = cache_inside(root, crate::bogdy::run_cache(root).unwrap_or_else(|| home.join("cache")), home.join("cache"));
            let env = vec![
                ("NO_COLOR".into(), "1".into()),
                ("BOGDY_FSR_PATH".into(), s(&bin.join("fsr"))),
                ("BOGDY_PRELOAD_THREADS".into(), "max".into()),
                ("BOGDY_NO_MODS".into(), "1".into()),
                ("BOGDY_FRAME_GENERATION".into(), "off".into()),
            ];
            Ok(Plan { engine: "bogdy", exe: bin.join("victory-amd.exe"), args, prefixes: vec!["BOGDY_", "VICTORY_"], dll_env: None, cache, settings: title(&home), env, mods_env: None, needs: None, panel: Some(("BOGDY_PERF_OVERLAY", "1")), confidence: "untested" })
        }
        // mandy::command + run_env, and what Mandy's own launcher gives VIrage (benchmark.rs of Mandy 2.1.2): its DLL
        // loaded by the engine itself from LEONIDA_BENCHMARK_DLL (`--no-inject --load-dlls-env LEONIDA_BENCHMARK_DLL`),
        // `--env-prefix LEONIDA_`, Lua and mods off (LEONIDA_LUA=0, LEONIDA_NO_MODS=1), frame generation off.
        "mandy" => {
            let (home, cache, run_env) = crate::mandy::bench_env(root).ok_or("Moteur Mandy introuvable (mandy\\bin\\leonida.exe)")?;
            let cache = cache_inside(root, cache, home.join("cache"));
            let mut env: Vec<(String, String)> = run_env.into_iter().filter(|(k, _)| k != "LEONIDA_DATA_DIR" && k != "LEONIDA_CACHE_DIR").map(|(k, v)| (k, s(&v))).collect();
            env.extend([("LEONIDA_LUA".into(), "0".into()), ("LEONIDA_NO_MODS".into(), "1".into()), ("LEONIDA_FRAME_GENERATION".into(), "off".into())]);
            Ok(Plan { engine: "mandy", exe: home.join("bin").join("leonida.exe"), args, prefixes: vec!["LEONIDA_"], dll_env: Some("LEONIDA_BENCHMARK_DLL"), cache, settings: title(&home), env, mods_env: None, needs: None, panel: None, confidence: "mandy" })
        }
        _ => Err("Moteur inconnu pour VIrage.".into()),
    }
}

/// What stands behind each engine's line, for the page (the same as [`plan`] holds, without a PC).
pub fn table() -> Value {
    json!({"larp": {"confidence": "named", "needs": null}, "vodka": {"confidence": "named", "needs": "0.7.3"}, "bogdy": {"confidence": "untested", "needs": null}, "mandy": {"confidence": "mandy", "needs": null}})
}

/// A version number as numbers, to compare two.
fn ver(v: &str) -> Vec<u32> {
    v.split('.').map(|x| x.parse().unwrap_or(0)).collect()
}

/// Whether `tool` is recent enough for `plan`.
pub fn tool_fits(tool: &str, plan_needs: Option<&str>) -> bool {
    plan_needs.is_none_or(|n| ver(tool) >= ver(n))
}

// --- A run's folder and command ---

/// A run's own folder, `<game folder>\logs\launcher\virage\<engine>\<time>`: the settings it starts
/// from (`title\7952987A`), the runner's results (`runs`), an empty mods folder (`mods`), its output.
#[derive(Debug, Clone)]
pub struct RunDirs {
    pub dir: PathBuf,
    pub title: PathBuf,
    pub runs: PathBuf,
    pub mods: PathBuf,
}

pub fn run_dirs(root: &Path, engine: &str, stamp: &str) -> Result<RunDirs, String> {
    let dir = backend::store_dir(root).join("virage").join(engine).join(stamp);
    let d = RunDirs { title: dir.join("title").join(crate::saves::TITLE), runs: dir.join("runs"), mods: dir.join("mods"), dir };
    for x in [&d.title, &d.runs, &d.mods] {
        fs::create_dir_all(x).map_err(|e| format!("{}: {e}", x.display()))?;
    }
    Ok(d)
}

/// A settings file's text with frame generation off: its line changed, else one added to `[picture]`,
/// else a `[picture]` section with it. VIrage measures what is presented: generated pictures would count.
pub fn fg_off(text: &str) -> String {
    let key = |l: &str| l.split([';', '#']).next().and_then(|c| c.split_once('=')).map(|(k, _)| k.trim().to_string());
    let mut found = false;
    let mut out: Vec<String> = text
        .lines()
        .map(|l| {
            if key(l).as_deref() == Some("frame_generation") {
                found = true;
                "frame_generation = off".to_string()
            } else {
                l.to_string()
            }
        })
        .collect();
    if !found {
        match out.iter().position(|l| l.trim().eq_ignore_ascii_case("[picture]")) {
            Some(i) => out.insert(i + 1, "frame_generation = off".into()),
            None => {
                if out.last().is_some_and(|l| !l.trim().is_empty()) {
                    out.push(String::new());
                }
                out.extend(["[picture]".to_string(), "frame_generation = off".to_string()]);
            }
        }
    }
    out.join("\n") + "\n"
}

/// The engine's settings copied into the run's folder with frame generation off. The player's file
/// is only read.
pub fn settings_copy(src: &Path, title: &Path) -> Result<String, String> {
    let text = fs::read(src).map(|b| String::from_utf8_lossy(&b).trim_start_matches('\u{feff}').to_string()).unwrap_or_default();
    let copy = fg_off(&text);
    fs::write(title.join("settings.ini"), &copy).map_err(|e| format!("Réglages du benchmark non copiés : {e}"))?;
    Ok(copy)
}

/// The runner's command for `plan`: its options, the engine's arguments one `--arg=` each, our
/// variables over a clean environment, its output to files of the run's folder, no window.
pub fn command(tool: &Tool, plan: &Plan, dirs: &RunDirs, track: &Path, game: &Path) -> Command {
    let mut cmd = Command::new(tool.dir.join("virage.exe"));
    cmd.current_dir(&tool.dir);
    cmd.arg("--track").arg(track).arg("--executable").arg(&plan.exe).arg("--game").arg(game);
    cmd.arg("--title-settings").arg(&dirs.title).arg("--runs").arg(&dirs.runs).arg("--cache").arg(&plan.cache);
    // The first start of an engine makes its pipelines before the title runs: more than VIrage's 5 minutes.
    cmd.args(["--startup-timeout", "900"]);
    if let Some(var) = plan.dll_env {
        cmd.args(["--no-inject", "--load-dlls-env", var]);
    }
    for p in &plan.prefixes {
        cmd.arg("--env-prefix").arg(p);
    }
    for a in &plan.args {
        cmd.arg(format!("--arg={a}"));
    }
    for (k, _) in std::env::vars() {
        if NOT_INHERITED.iter().any(|p| k.to_ascii_uppercase().starts_with(p)) {
            cmd.env_remove(k);
        }
    }
    for (k, v) in &plan.env {
        cmd.env(k, v);
    }
    if let Some(var) = plan.mods_env {
        cmd.env(var, &dirs.mods);
    }
    cmd.stdin(Stdio::null());
    cmd.creation_flags(backend::CREATE_NO_WINDOW);
    cmd
}

// --- Its progress ---

/// A line of the runner's output as the page shows it: `pass` (n of all, its name, what it does) or
/// `expected` (its duration). `Track <t>: pass <i>/<n> <name>` lists the passes before the start,
/// `Flyover: pass <i>/<n> <kind> <name>` follows them (`setup teleport`, `phase warmup`, `phase flight`,
/// `checkpoint ...`, `finish flyover`), `Expected duration: about <m> min, ...` comes once.
pub fn step(line: &str) -> Option<Value> {
    let line = line.trim();
    if let Some(rest) = line.strip_prefix("Expected duration: about ") {
        let min: u64 = rest.split_whitespace().next()?.parse().ok()?;
        return Some(json!({"kind": "expected", "minutes": min}));
    }
    if let Some(rest) = line.strip_prefix("Track ") {
        let (_, r) = rest.split_once(": pass ")?;
        let (frac, name) = r.split_once(' ')?;
        let (i, n) = frac.split_once('/')?;
        return Some(json!({"kind": "listed", "pass": i.parse::<u32>().ok()?, "of": n.parse::<u32>().ok()?, "name": name}));
    }
    let rest = line.strip_prefix("Flyover: ")?;
    let rest = rest.strip_prefix("pass ")?;
    let (frac, what) = rest.split_once(' ')?;
    let (i, n) = frac.split_once('/')?;
    let (kind, name) = what.split_once(' ').unwrap_or((what, ""));
    Some(json!({"kind": "pass", "pass": i.parse::<u32>().ok()?, "of": n.parse::<u32>().ok()?, "what": kind, "name": name}))
}

// --- Its report ---

/// The name of the runner's exit code (`docs/failures.md`, `EXIT_CODES` of `record.py`), the page's key for its words.
pub fn exit_name(code: Option<i32>) -> &'static str {
    match code {
        Some(0) => "complete",
        Some(1) => "internal",
        Some(2) => "usage",
        Some(3) => "contaminated",
        Some(4) => "cancelled",
        Some(10) => "scenario_error",
        Some(11) => "startup_timeout",
        Some(12) => "scenario_timeout",
        Some(13) => "game_exited",
        Some(14) => "frames_stalled",
        Some(15) => "save_failed",
        Some(16) => "host_busy",
        Some(17) => "scenario_mismatch",
        Some(18) => "frame_data",
        Some(19) => "tooling",
        Some(20) => "hook_not_loaded",
        None => "stopped",
        _ => "internal",
    }
}

/// One pass of a run: its part of the track (`abismo-key-road`), its name, its status, and its
/// figures as VIrage gives them (mean frames a second; 95th and 99th percentiles of the frame time, ms).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
pub struct PassRec {
    pub index: u32,
    pub part: String,
    pub name: String,
    pub status: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fps: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub p95: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub p99: Option<f64>,
}

/// One VIrage run as the page compares it. `status` is VIrage's (`complete`, `contaminated`, `failed`,
/// `cancelled`), or `stopped` (ended from the launcher) or `interrupted` (the launcher closed during
/// it); `failure` the code of a failure (`hook_not_loaded`, `scenario_error`, ...) and `event` the
/// event that stopped the flight (`camera_not_on_route`). `fps` is VIrage's `summary.fps_mean` (all
/// frames of every pass: 1000 × frames / their total time in ms), `fps_passes` its `fps_mean_of_passes`
/// (each pass counting the same), `p50`/`p95`/`p99` its frame-time percentiles (nearest rank, ms).
/// VIrage gives no "1 % low": none is made up here.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
pub struct Record {
    pub id: String,
    pub engine: String,
    #[serde(default)]
    pub engine_version: String,
    pub at: String,
    pub virage: String,
    pub track: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub track_sha256: Option<String>,
    pub status: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub failure: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub event: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub code: Option<i32>,
    #[serde(default)]
    pub diagnostic: bool,
    #[serde(default)]
    pub setup: Setup,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub card: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fps: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fps_passes: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub p50: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub p95: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub p99: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub samples: Option<u64>,
    /// The seconds the track measures.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seconds: Option<u64>,
    /// The seconds the run took, start to end.
    #[serde(default)]
    pub wall: u64,
    #[serde(default)]
    pub passes: Vec<PassRec>,
    #[serde(default)]
    pub dir: String,
    /// What the PC did during the passes flown (`sysstats`), when it was read.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub system: Option<crate::sysstats::Summary>,
    /// The engine's own full performance panel was shown during the run (it costs a little).
    #[serde(default)]
    pub panel: bool,
    /// The game's window was closed during the run, by the player: the run is `stopped`, its passes flown kept.
    #[serde(default)]
    pub closed: bool,
    /// Larp's Safe Mode marker after the run: `cleared` (left by the run's own crash, taken away so that the
    /// player's next game starts as usual), `kept` (there before the run, from a game of the player's: left).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub safe_mode: Option<String>,
}

fn r2(x: Option<f64>) -> Option<f64> {
    x.map(|v| (v * 100.0).round() / 100.0)
}

/// The values of a settings file by key (the last line of a key counting), sections left aside.
fn ini_values(text: &str) -> std::collections::HashMap<String, String> {
    text.lines()
        .filter_map(|l| {
            let code = l.split([';', '#']).next()?.trim();
            let (k, v) = code.split_once('=')?;
            Some((k.trim().to_string(), v.trim().to_string()))
        })
        .filter(|(k, v)| !k.is_empty() && !v.is_empty())
        .collect()
}

/// The settings a run was measured with, from the copy it started from and the variables it was given.
pub fn setup_of(copy: &str, console: &str, env: &[(String, String)]) -> Setup {
    let v = ini_values(copy);
    let get = |k: &str| v.get(k).filter(|x| x.as_str() != "default").map(|x| x.to_lowercase());
    let res = env.iter().find(|(k, _)| k.ends_with("_RESOLUTION")).map(|(_, x)| x.to_lowercase()).or_else(|| get("resolution")).filter(|r| r.contains('x'));
    let rt = get("ray_tracing").or_else(|| get("rt")).map(|x| !matches!(x.as_str(), "off" | "0" | "false"));
    Setup {
        console: Some(if console == "series-s" { "series-s" } else { "series-x" }.into()),
        output: res,
        render: None,
        upscaler: get("upscaler"),
        mode: get("upscaler_mode"),
        fg: Some("off".into()),
        fg_factor: None,
        rt,
    }
}

/// The card the engine ran on, from its log (`gpu            <name> (vendor ...`).
pub fn card_of(log: &str) -> Option<String> {
    log.lines().take(400).find_map(|l| {
        let rest = l.strip_prefix("gpu ")?.trim_start();
        Some(rest.split(" (vendor").next().unwrap_or(rest).trim().to_string()).filter(|n| !n.is_empty())
    })
}

/// The run's report (`run.json`) and its folder, found under `runs`: the newest.
pub fn report_in(runs: &Path) -> Option<(PathBuf, Value)> {
    let mut found: Vec<(PathBuf, Value)> = fs::read_dir(runs).ok()?.flatten().filter(|e| e.path().is_dir()).filter_map(|e| {
        let v: Value = serde_json::from_slice(&fs::read(e.path().join("run.json")).ok()?).ok()?;
        Some((e.path(), v))
    }).collect();
    found.sort_by(|a, b| a.0.cmp(&b.0));
    found.pop()
}

/// What a report says, into `rec`: its status and failure, the track and its fingerprint, the
/// figures overall and of each pass.
pub fn read_report(rec: &mut Record, v: &Value) {
    if let Some(st) = v["status"].as_str() {
        rec.status = st.to_string();
    }
    let f = &v["failure"];
    if let Some(c) = f["code"].as_str() {
        rec.failure = Some(c.to_string());
    }
    rec.event = f["event"].as_str().map(String::from).or(rec.event.take());
    rec.reason = v["reason"].as_str().map(String::from);
    rec.diagnostic = v["diagnostic"].as_bool().unwrap_or(false);
    if let Some(t) = v["track"]["name"].as_str() {
        rec.track = t.to_string();
    }
    rec.track_sha256 = v["track"]["sha256"].as_str().map(String::from);
    let sm = &v["summary"];
    rec.fps = r2(sm["fps_mean"].as_f64());
    rec.fps_passes = r2(sm["fps_mean_of_passes"].as_f64());
    rec.p50 = r2(sm["frametime_p50_ms"].as_f64());
    rec.p95 = r2(sm["frametime_p95_ms"].as_f64());
    rec.p99 = r2(sm["frametime_p99_ms"].as_f64());
    rec.samples = sm["samples"].as_u64();
    rec.seconds = v["requested_seconds"].as_u64();
    rec.passes = v["passes"].as_array().map(|a| a.iter().map(|p| PassRec {
        index: p["index"].as_u64().unwrap_or(0) as u32,
        part: p["part"].as_str().unwrap_or("").to_string(),
        name: p["name"].as_str().unwrap_or("").to_string(),
        status: p["status"].as_str().unwrap_or("").to_string(),
        fps: r2(p["summary"]["fps_mean"].as_f64()),
        p95: r2(p["summary"]["frametime_p95_ms"].as_f64()),
        p99: r2(p["summary"]["frametime_p99_ms"].as_f64()),
    }).collect()).unwrap_or_default();
}

/// The record of a run that has ended: what its report says, else its exit code's name. `stopped`
/// when the launcher ended it.
pub fn finish(mut rec: Record, report: Option<&Value>, code: Option<i32>, stopped: bool) -> Record {
    rec.code = code;
    match report {
        Some(v) => read_report(&mut rec, v),
        None => {
            rec.status = if code == Some(0) { "failed".into() } else { exit_name(code).to_string() };
            if !matches!(rec.status.as_str(), "cancelled" | "contaminated" | "stopped") {
                rec.failure = Some(if code == Some(0) { "frame_data".into() } else { exit_name(code).to_string() });
                rec.status = "failed".into();
            }
        }
    }
    if stopped {
        rec.status = "stopped".into();
    }
    rec
}

/// Whether two runs may be compared, as VIrage asks: both complete, neither a diagnostic run, the
/// same track by its fingerprint. The page applies the same rule to the runs it is sent (`vrOkRun`, `vrPicked`).
#[cfg(test)]
pub fn comparable(a: &Record, b: &Record) -> bool {
    let fit = |r: &Record| r.status == "complete" && !r.diagnostic && r.track_sha256.is_some();
    fit(a) && fit(b) && a.track_sha256 == b.track_sha256
}

// --- How a run ended, read further than VIrage's words ---

/// The variable that shows the engine's own full performance panel during the run, when asked for and
/// the engine has one that a variable turns on (Mandy's shows its small line, the frame rate, at every
/// start, and its full panel only with F3).
pub fn panel_env(plan: &Plan, asked: bool) -> Option<(&'static str, &'static str)> {
    plan.panel.filter(|_| asked)
}

/// The exit codes of a graphics card lost: removed (`DXGI_ERROR_DEVICE_REMOVED`), hung, reset, or its driver changed.
const GPU_LOST: [u64; 4] = [0x887A_0005, 0x887A_0006, 0x887A_0007, 0x887A_0020];

/// Whether the game ended because the graphics card stopped answering: its exit code (as VIrage reports
/// it, `failure.game_exit_code`, or in its reason `... (2289696773)`) or the engine's own log saying so.
pub fn gpu_lost(exit: Option<u64>, reason: Option<&str>, log: &str) -> bool {
    let from_reason = reason.and_then(|r| r.rsplit_once('(')).and_then(|(_, c)| c.trim_end_matches(')').trim().parse::<u64>().ok());
    [exit, from_reason].into_iter().flatten().any(|c| GPU_LOST.contains(&(c & 0xFFFF_FFFF)))
        || log.contains("host GPU device removed")
        || log.contains("host GPU failure")
        || log.contains("DXGI_ERROR_DEVICE_REMOVED")
}

/// Whether the game's window was closed while the passes flew: VIrage says the game left by itself
/// (`game_exited`, exit code 0) and the engine's log says why (`title: suspending (window closed)`,
/// Mandy's `constraining then suspending (window closed)`). Nothing of the launcher closes it.
pub fn closed_by_player(rec: &Record, exit: Option<u64>, log: &str) -> bool {
    rec.failure.as_deref() == Some("game_exited") && exit.is_none_or(|c| c == 0) && log.contains("suspending (window closed)")
}

/// The end of `rec` read with the engine's log: a card lost named (`gpu_lost`), a window closed by the
/// player counted as stopped by him, the passes already flown kept either way.
pub fn read_end(mut rec: Record, report: Option<&Value>, log: &str) -> Record {
    let exit = report.and_then(|v| v["failure"]["game_exit_code"].as_u64());
    if rec.status == "failed" && rec.failure.as_deref() == Some("game_exited") {
        if gpu_lost(exit, rec.reason.as_deref(), log) {
            rec.failure = Some("gpu_lost".into());
        } else if closed_by_player(&rec, exit, log) {
            rec.status = "stopped".into();
            rec.closed = true;
        }
    }
    rec
}

/// The last part of an engine's log, where its end is told.
fn log_tail(path: &Path) -> String {
    let Ok(b) = fs::read(path) else { return String::new() };
    let from = b.len().saturating_sub(512 << 10);
    String::from_utf8_lossy(&b[from..]).into_owned()
}

/// Larp's Safe Mode marker: written by the engine at its start in its cache, taken away at a clean end;
/// found at a start, that start is in Safe Mode (no mods, in a window). The cache of a benchmark is the
/// player's own, so the marker is too.
pub fn safe_marker(plan: &Plan) -> Option<PathBuf> {
    (plan.engine == "larp").then(|| plan.cache.join("safe-mode.marker"))
}

/// After a Larp run: a marker the run left (it did not end cleanly) is taken away, so that the player's
/// next game does not start in Safe Mode because of a benchmark; one that was there before (a game of
/// his that ended badly) is left, or put back if the run's clean end took it. What was done, if anything.
pub fn settle_marker(path: &Path, before: Option<&[u8]>) -> Option<&'static str> {
    let now = path.is_file();
    match (before, now) {
        (None, true) => fs::remove_file(path).ok().map(|_| "cleared"),
        (Some(b), false) => fs::write(path, b).ok().map(|_| "kept"),
        (Some(_), true) => Some("kept"),
        (None, false) => None,
    }
}

/// What a run is asked for besides its engine and route: the engine's own panel shown.
#[derive(Clone, Copy, Debug, Default)]
pub struct RunOpts {
    pub panel: bool,
}

/// The pass being measured, from a step of the runner: its flight (`phase flight`, its checkpoints);
/// 0 while it is set up, warms up, ends or the game loads. `None`: the step says nothing of it.
pub fn measured_pass(step: &Value) -> Option<u32> {
    if step["kind"] != "pass" {
        return None;
    }
    let n = step["pass"].as_u64().unwrap_or(0) as u32;
    Some(match (step["what"].as_str().unwrap_or(""), step["name"].as_str().unwrap_or("")) {
        ("phase", "flight") | ("checkpoint", _) => n,
        _ => 0,
    })
}

// --- The history ---

/// The runs kept for each engine.
const KEEP: usize = 30;

fn history_path(root: &Path) -> PathBuf {
    backend::store_dir(root).join("virage.json")
}

pub fn history(root: &Path) -> Vec<Record> {
    let Ok(b) = fs::read(history_path(root)) else { return Vec::new() };
    let v: Value = serde_json::from_slice(&b).unwrap_or_default();
    v["runs"].as_array().map(|a| a.iter().filter_map(|r| serde_json::from_value(r.clone()).ok()).collect()).unwrap_or_default()
}

/// `add` put into `runs`: one entry per id, the newest first, `KEEP` of each engine at most.
pub fn merge(mut runs: Vec<Record>, add: Vec<Record>) -> Vec<Record> {
    for r in add {
        match runs.iter().position(|x| x.id == r.id) {
            Some(i) => runs[i] = r,
            None => runs.push(r),
        }
    }
    runs.sort_by(|a, b| b.at.cmp(&a.at).then_with(|| a.id.cmp(&b.id)));
    let mut count = std::collections::HashMap::<String, usize>::new();
    runs.retain(|r| {
        let n = count.entry(r.engine.clone()).or_default();
        *n += 1;
        *n <= KEEP
    });
    runs
}

pub fn keep(root: &Path, rec: Record) -> Vec<Record> {
    let runs = merge(history(root), vec![rec]);
    let path = history_path(root);
    let tmp = path.with_extension("json.tmp");
    if fs::write(&tmp, json!({"version": 1, "runs": runs}).to_string()).is_ok() {
        let _ = fs::rename(&tmp, &path);
    }
    runs
}

/// A run still marked under way in the history when the launcher starts again: it was interrupted.
pub fn interrupted(mut runs: Vec<Record>) -> Vec<Record> {
    for r in &mut runs {
        if r.status == "running" {
            r.status = "interrupted".into();
        }
    }
    runs
}

// --- The queue ---

/// The engines a request runs, in order: the one asked for, or with `all` every engine installed.
/// A mods loader put next to an engine's program under the name of a system file (ViceHook's `xinput1_4.dll`): Windows loads
/// it with the engine whatever the engine's own "no mods" switch says, and it loads `mods\ViceHook.dll` and what hangs on it
/// (seen in Vodka's benchmark of 2026-12-21). For a run it is put aside under another name, so Windows takes the system's
/// file, and put back when the run ends; `loaders_back` puts back one left aside by a launcher that was closed meanwhile.
const LOADER: &str = "xinput1_4.dll";
const LOADER_ASIDE: &str = "xinput1_4.dll.cta-aside";
/// Its name for itself, as the file spells it: in two-byte letters (seen in the real file), or in plain ones.
const LOADER_MARK: &str = "ViceHook";

fn is_loader(b: &[u8]) -> bool {
    let wide: Vec<u8> = LOADER_MARK.encode_utf16().flat_map(|c| c.to_le_bytes()).collect();
    [LOADER_MARK.as_bytes(), &wide[..]].iter().any(|m| b.windows(m.len()).any(|w| w == *m))
}

pub struct LoaderAside(PathBuf);

impl Drop for LoaderAside {
    fn drop(&mut self) {
        loader_back(&self.0);
    }
}

/// The loader of `bin` put aside, if there is one and it is a mods loader (never another file of that name).
pub fn loader_aside(bin: &Path) -> Option<LoaderAside> {
    loader_back(bin);
    let on = bin.join(LOADER);
    let b = fs::read(&on).ok()?;
    if !is_loader(&b) {
        return None;
    }
    fs::rename(&on, bin.join(LOADER_ASIDE)).ok().map(|_| LoaderAside(bin.to_path_buf()))
}

/// The loader of `bin` back under its name, unless one is there (then the one aside is the older: removed).
pub fn loader_back(bin: &Path) {
    let (on, aside) = (bin.join(LOADER), bin.join(LOADER_ASIDE));
    if !aside.is_file() {
        return;
    }
    if on.exists() {
        let _ = fs::remove_file(&aside);
    } else {
        let _ = fs::rename(&aside, &on);
    }
}

/// Every engine's loader back, at the launcher's start.
pub fn loaders_back(root: &Path) {
    for e in ["larp", "vodka", "bogdy"] {
        loader_back(&root.join(e).join("bin"));
    }
}

/// The engines VIrage is not offered for, for now. Larp 1.4: the card is lost about 30 s in, when the tool opens the pause
/// menu (four runs of 2026-12-21, never in a normal game); the owner's choice until a way is found.
pub const OFF: &[&str] = &["larp"];

pub fn queue(installed: &[&str], asked: &str, all: bool) -> Vec<String> {
    if all {
        ENGINES.iter().filter(|e| installed.contains(e) && !OFF.contains(e)).map(|e| e.to_string()).collect()
    } else if installed.contains(&asked) && !OFF.contains(&asked) {
        vec![asked.to_string()]
    } else {
        Vec::new()
    }
}

/// Whether the queue goes on after a run that ended so: only after a complete one.
pub fn goes_on(rec: &Record) -> bool {
    rec.status == "complete"
}

/// The version of the engine installed, as its page names it.
pub fn engine_version(root: &Path, engine: &str) -> String {
    match engine {
        "larp" => backend::engine_installed(root).1,
        "vodka" => crate::vodka::installed(root),
        "bogdy" => crate::bogdy::installed(root),
        "mandy" => crate::mandy::installed(root),
        _ => String::new(),
    }
}

// --- One run ---

/// Runs VIrage on `engine` over `track` and waits for its end: the run's folder made, the settings
/// copied, the runner started (`started` given its process id: the launcher's "game" while it runs),
/// its output followed (`said` given each step of [`step`]), `stop` asked by the launcher ending it.
/// The record, kept in the history with its first state and its last.
#[allow(clippy::too_many_arguments)]
pub fn run(root: &Path, tool: &Tool, engine: &str, track: &str, console: &str, budget: Option<u32>, opts: RunOpts, started: impl FnOnce(u32), mut said: impl FnMut(Value), stop: &AtomicBool) -> Record {
    let at = chrono::Local::now();
    let stamp = at.format("%Y%m%d-%H%M%S").to_string();
    let mut rec = Record {
        id: format!("{engine}-{}", at.format("%Y%m%d%H%M%S")),
        engine: engine.to_string(),
        engine_version: engine_version(root, engine),
        at: at.to_rfc3339(),
        virage: tool.version.clone(),
        track: track.to_string(),
        status: "running".into(),
        ..Default::default()
    };
    let fail = |mut rec: Record, e: String| {
        rec.status = "failed".into();
        rec.failure = Some("launcher".into());
        rec.reason = Some(e);
        rec
    };
    if !TRACKS.contains(&track) {
        return fail(rec, "Parcours VIrage inconnu.".into());
    }
    let (game, ok) = backend::game_exe(root);
    let Some(game) = game.filter(|_| ok).map(PathBuf::from) else { return fail(rec, "Exe du jeu introuvable".into()) };
    let mut plan = match plan(root, engine, console, budget) {
        Ok(p) => p,
        Err(e) => return fail(rec, e),
    };
    if !tool_fits(&tool.version, plan.needs) {
        return fail(rec, format!("VIrage {} ne connaît pas ce moteur : télécharge VIrage {}.", tool.version, plan.needs.unwrap_or("")));
    }
    let dirs = match run_dirs(root, engine, &stamp) {
        Ok(d) => d,
        Err(e) => return fail(rec, e),
    };
    rec.dir = dirs.dir.display().to_string();
    let copy = match settings_copy(&plan.settings, &dirs.title) {
        Ok(c) => c,
        Err(e) => return fail(rec, e),
    };
    rec.setup = setup_of(&copy, console, &plan.env);
    // The engine's own panel, for this run only (its variable, never the player's settings).
    if let Some((k, v)) = panel_env(&plan, opts.panel) {
        plan.env.push((k.to_string(), v.to_string()));
        rec.panel = true;
    }
    // A Larp run after one that lost the card: the engine records where each command list stopped (its own switch), so the next
    // log says what the card was doing. Only then: the record costs a little.
    if engine == "larp" && history(root).iter().find(|r| r.engine == "larp").is_some_and(|r| r.failure.as_deref() == Some("gpu_lost")) {
        plan.env.push(("LARP_D3D12_DRED".into(), "1".into()));
    }
    let marker = safe_marker(&plan);
    let marker_before = marker.as_deref().and_then(|m| fs::read(m).ok());
    let track_file = tool.dir.join("tracks").join(format!("{track}.toml"));
    let mut cmd = command(tool, &plan, &dirs, &track_file, &game);
    let (out, err) = match (fs::File::create(dirs.dir.join("runner.log")), fs::File::create(dirs.dir.join("runner-errors.log"))) {
        (Ok(o), Ok(e)) => (o, e),
        _ => return fail(rec, "Journal du benchmark non créé.".into()),
    };
    cmd.stdout(out).stderr(err);
    let _ = fs::write(dirs.dir.join("cta.json"), serde_json::to_string_pretty(&rec).unwrap_or_default());
    keep(root, rec.clone());
    // Mods off means the loader beside the engine too, for the length of the run.
    let _loader = plan.exe.parent().and_then(loader_aside);
    let began = std::time::Instant::now();
    let mut child = match cmd.spawn() {
        Ok(c) => c,
        Err(e) => {
            let r = fail(rec, format!("VIrage non démarré : {e}"));
            keep(root, r.clone());
            return r;
        }
    };
    started(child.id());
    said(json!({"kind": "start"}));
    let pass = Arc::new(AtomicU32::new(0));
    let exe = plan.exe.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let sampler = crate::sysstats::Sampler::start(dirs.dir.join("system.jsonl"), child.id(), exe, pass.clone());
    let mut said = |s: Value| {
        if let Some(p) = measured_pass(&s) {
            pass.store(p, Ordering::SeqCst);
        }
        said(s);
    };
    let log = dirs.dir.join("runner.log");
    let (mut read, mut rest) = (0usize, String::new());
    let mut follow = |said: &mut dyn FnMut(Value)| {
        let Ok(b) = fs::read(&log) else { return };
        if b.len() <= read {
            return;
        }
        rest.push_str(&String::from_utf8_lossy(&b[read..]));
        read = b.len();
        while let Some(end) = rest.find('\n') {
            if let Some(s) = step(&rest[..end]) {
                said(s);
            }
            rest.drain(..=end);
        }
    };
    let code = loop {
        match child.try_wait() {
            Ok(Some(st)) => break st.code(),
            Ok(None) => {}
            Err(_) => break None,
        }
        if stop.load(Ordering::SeqCst) {
            let _ = Command::new("taskkill").args(["/PID", &child.id().to_string(), "/T", "/F"]).creation_flags(backend::CREATE_NO_WINDOW).output();
            let _ = child.wait();
            break None;
        }
        follow(&mut said);
        if let Some(s) = sampler.take_last() {
            said(json!({"kind": "sys", "sample": s}));
        }
        std::thread::sleep(Duration::from_millis(500));
    };
    follow(&mut said);
    let samples = sampler.stop();
    rec.wall = began.elapsed().as_secs();
    if !samples.is_empty() {
        rec.system = Some(crate::sysstats::summary(&samples, crate::sysstats::vram_total_mb()));
    }
    let report = report_in(&dirs.runs);
    let mut engine_log = String::new();
    if let Some((dir, _)) = &report {
        rec.card = fs::read(dir.join("victory.log")).ok().and_then(|b| card_of(&String::from_utf8_lossy(&b[..b.len().min(1 << 20)])));
        engine_log = log_tail(&dir.join("victory.log"));
    }
    if let Some(m) = &marker {
        rec.safe_mode = settle_marker(m, marker_before.as_deref()).map(str::to_string);
    }
    let rec = finish(rec, report.as_ref().map(|r| &r.1), code, stop.load(Ordering::SeqCst));
    let rec = read_end(rec, report.as_ref().map(|r| &r.1), &engine_log);
    let _ = fs::write(dirs.dir.join("cta.json"), serde_json::to_string_pretty(&rec).unwrap_or_default());
    keep(root, rec.clone());
    rec
}

#[cfg(test)]
mod tests {
    use super::*;

    const RUN_JSON: &str = include_str!("virage-sample/run.json");
    const RUNNER_LOG: &str = include_str!("virage-sample/runner.log");

    fn scratch(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("cta-virage-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    fn put(p: &Path, b: &[u8]) {
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(p, b).unwrap();
    }

    #[test]
    fn a_mods_loader_beside_the_engine_is_aside_for_a_run_and_back_after() {
        let bin = std::env::temp_dir().join(format!("cta_loader_{}", std::process::id()));
        let _ = fs::remove_dir_all(&bin);
        fs::create_dir_all(&bin).unwrap();
        // Another file of that name is left alone.
        fs::write(bin.join(LOADER), b"some other xinput").unwrap();
        assert!(loader_aside(&bin).is_none() && bin.join(LOADER).is_file());
        // The real file names itself in two-byte letters only.
        let wide: Vec<u8> = "..ViceHook loader: loads ViceHook.dll..".encode_utf16().flat_map(|c| c.to_le_bytes()).collect();
        assert!(is_loader(&wide) && is_loader(b"x ViceHook x") && !is_loader(b"XInputGetState"));
        fs::write(bin.join(LOADER), b"..ViceHook loader: loads ViceHook.dll..").unwrap();
        {
            let _g = loader_aside(&bin).expect("put aside");
            assert!(!bin.join(LOADER).exists() && bin.join(LOADER_ASIDE).is_file());
        }
        assert!(bin.join(LOADER).is_file() && !bin.join(LOADER_ASIDE).exists(), "back when the run ends");
        // Left aside by a launcher closed meanwhile: back at the next start; a new one put there meanwhile wins.
        fs::rename(bin.join(LOADER), bin.join(LOADER_ASIDE)).unwrap();
        loader_back(&bin);
        assert!(bin.join(LOADER).is_file() && !bin.join(LOADER_ASIDE).exists());
        fs::write(bin.join(LOADER_ASIDE), b"old").unwrap();
        loader_back(&bin);
        assert!(fs::read(bin.join(LOADER)).unwrap().starts_with(b"..ViceHook") && !bin.join(LOADER_ASIDE).exists());
        let _ = fs::remove_dir_all(&bin);
    }

    #[test]
    fn sha256_of_known_texts() {
        assert_eq!(sha256_hex(b""), "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");
        assert_eq!(sha256_hex(b"abc"), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
        let long = b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq";
        assert_eq!(sha256_hex(long), "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1");
        let d = scratch("sha");
        put(&d.join("a"), &vec![b'a'; 1_000_000]);
        assert_eq!(file_sha256(&d.join("a")).unwrap(), "cdc76e5c9914fb9281a1c7e284d73e67f1809a48a497200e046d39ccc7112cd0");
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn the_pins() {
        assert_eq!(PINS[0].version, "0.7.3");
        assert_eq!(PINS[1].zip_sha256, "f460b2c2f6192d60245040e6ea99ec708b5ce478471a0e466d0d54da227108f5");
        assert!(PINS.iter().all(|p| p.zip_sha256.len() == 64 && p.zip_sha256.bytes().all(|b| b.is_ascii_hexdigit())));
        assert_eq!(url("0.7.3"), "https://github.com/VIrage-bench/VIrage/releases/download/v0.7.3/virage-v0.7.3-win-x64.zip");
    }

    /// A package as its manifest lists it: `files` named with their SHA-256.
    fn lay(dir: &Path, version: &str, files: &[(&str, &[u8])]) {
        let mut listed = serde_json::Map::new();
        for (n, b) in files {
            put(&dir.join(n), b);
            listed.insert(n.to_string(), json!(sha256_hex(b)));
        }
        put(&dir.join("manifest.json"), json!({"schema": 1, "version": version, "files": listed}).to_string().as_bytes());
    }
    const FILES: [(&str, &[u8]); 3] = [("virage.exe", b"runner"), ("tools/virage.dll", b"dll"), ("tracks/virage-reference.toml", b"[override]")];

    #[test]
    fn ours_first_then_mandys_copy_only_when_pinned() {
        let d = scratch("find");
        let (ours, mandy) = (d.join("ours"), d.join("mandy"));
        assert_eq!(find_in(&ours, Some(&mandy)), None, "nothing: to download");
        // Mandy's copy of 0.7.2 whole by its manifest but not the runner pinned: not used.
        lay(&mandy.join(package("0.7.2")), "0.7.2", &FILES);
        assert_eq!(find_in(&ours, Some(&mandy)), None, "another runner than the one pinned");
        // Ours, 0.7.3, unpacked by us: its manifest is enough.
        lay(&ours.join(package("0.7.3")), "0.7.3", &FILES);
        let t = find_in(&ours, Some(&mandy)).unwrap();
        assert_eq!((t.version.as_str(), t.source.as_str()), ("0.7.3", "ours"));
        // A file changed after: no longer whole.
        put(&ours.join(package("0.7.3")).join("virage.exe"), b"other");
        assert_eq!(find_in(&ours, None), None);
        // The wrong version in a folder's manifest is not taken for it.
        lay(&ours.join(package("0.7.2")), "0.7.3", &FILES);
        assert_eq!(find_in(&ours, None), None);
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn an_unpacked_archive_holds_its_manifest_files_and_nothing_else() {
        let d = scratch("unpack");
        let p = &PINS[0];
        lay(&d, "0.7.3", &FILES);
        assert_eq!(check_unpacked(&d, p), Ok(()));
        put(&d.join("tools").join("extra.dll"), b"x");
        assert!(check_unpacked(&d, p).is_err(), "a file no manifest lists");
        fs::remove_file(d.join("tools").join("extra.dll")).unwrap();
        put(&d.join("tools").join("virage.dll"), b"changed");
        assert!(check_unpacked(&d, p).is_err(), "a file changed");
        lay(&d, "0.7.2", &FILES);
        assert!(check_unpacked(&d, p).is_err(), "another version");
        let _ = fs::remove_dir_all(&d);
    }

    /// A game folder with the four engines laid out as the launcher installs them.
    fn engines(root: &Path) {
        fs::write(root.join("config.bat"), format!("set \"GAME_EXE={}\"\n", root.join("game").join("game_scarlett_master.exe").display())).unwrap();
        put(&root.join("game").join("game_scarlett_master.exe"), b"x");
        for f in ["larp\\bin\\larp.exe", "vodka\\bin\\vodka.exe", "bogdy\\bin\\victory-amd.exe", "mandy\\bin\\leonida.exe"] {
            put(&root.join(f), b"MZ");
        }
        fs::create_dir_all(root.join("vodka\\bin\\shader-replace")).unwrap();
        put(&root.join("mandy\\bin\\fsr\\amd_fidelityfx_loader_dx12.dll"), b"x");
    }

    fn envs(c: &Command) -> Vec<(String, Option<String>)> {
        c.get_envs().map(|(k, v)| (k.to_string_lossy().into_owned(), v.map(|v| v.to_string_lossy().into_owned()))).collect()
    }
    fn args(c: &Command) -> Vec<String> {
        c.get_args().map(|a| a.to_string_lossy().into_owned()).collect()
    }

    #[test]
    fn each_engine_started_as_the_launcher_starts_it() {
        let root = scratch("plans");
        engines(&root);
        let tool = Tool { dir: root.join("tools\\virage\\virage-v0.7.3-win-x64"), version: "0.7.3".into(), source: "ours".into() };
        let dirs = run_dirs(&root, "x", "20261221-120000").unwrap();
        let game = root.join("game").join("game_scarlett_master.exe");
        let track = tool.dir.join("tracks\\virage-reference.toml");
        let common = |c: &Command, p: &Plan| {
            let a = args(c);
            let s = |x: &Path| x.display().to_string();
            assert_eq!(&a[..14], &["--track".to_string(), s(&track), "--executable".into(), s(&p.exe), "--game".into(), s(&game), "--title-settings".into(), s(&dirs.title), "--runs".into(), s(&dirs.runs), "--cache".into(), s(&p.cache), "--startup-timeout".into(), "900".into()]);
            assert_eq!(c.get_program(), tool.dir.join("virage.exe").as_os_str());
            a[14..].to_vec()
        };
        // Larp: the console and the stream budget as arguments, LARP_ the prefix, its DLL injected, mods and frame generation off.
        let p = plan(&root, "larp", "series-s", Some(3000)).unwrap();
        let c = command(&tool, &p, &dirs, &track, &game);
        assert_eq!(common(&c, &p), ["--env-prefix", "LARP_", "--arg=--console", "--arg=series-s", "--arg=--stream-budget", "--arg=3000"]);
        let e = envs(&c);
        assert!(e.contains(&("LARP_NO_MODS".into(), Some("1".into()))) && e.contains(&("LARP_FRAME_GENERATION".into(), Some("off".into()))));
        assert!(e.contains(&("LARP_FSR_PATH".into(), Some(root.join("larp\\bin\\fsr").display().to_string()))));
        assert_eq!((p.cache.clone(), p.settings.clone(), p.confidence), (root.join("larp\\cache"), root.join("larp\\data\\7952987A\\settings.ini"), "named"));
        // Vodka: its mods folder the run's own (empty), its shader replacements, and VIrage 0.7.3 at least.
        let p = plan(&root, "vodka", "series-x", Some(3000)).unwrap();
        let c = command(&tool, &p, &dirs, &track, &game);
        assert_eq!(common(&c, &p), ["--env-prefix", "LARP_", "--arg=--console", "--arg=series-x"], "no stream budget for Vodka");
        let e = envs(&c);
        assert!(e.contains(&("LARP_MODS_DIR".into(), Some(dirs.mods.display().to_string()))) && e.contains(&("LARP_NO_MODS".into(), Some("1".into()))));
        assert!(e.contains(&("LARP_SHADER_REPLACE".into(), Some(root.join("vodka\\bin\\shader-replace").display().to_string()))));
        assert_eq!(p.needs, Some("0.7.3"));
        assert!(!tool_fits("0.7.2", p.needs) && tool_fits("0.7.3", p.needs) && tool_fits("0.7.2", None));
        // VIctory Bogdy: its own prefix and Victory's, its FSR folder, untested.
        let p = plan(&root, "bogdy", "series-x", None).unwrap();
        let c = command(&tool, &p, &dirs, &track, &game);
        assert_eq!(common(&c, &p), ["--env-prefix", "BOGDY_", "--env-prefix", "VICTORY_", "--arg=--console", "--arg=series-x"]);
        let e = envs(&c);
        assert!(e.contains(&("BOGDY_NO_MODS".into(), Some("1".into()))) && e.contains(&("BOGDY_FSR_PATH".into(), Some(root.join("bogdy\\bin\\fsr").display().to_string()))));
        assert_eq!((p.exe.clone(), p.confidence), (root.join("bogdy\\bin\\victory-amd.exe"), "untested"));
        // Mandy: as its own launcher gives it, the DLL loaded by the engine.
        let p = plan(&root, "mandy", "series-x", None).unwrap();
        let c = command(&tool, &p, &dirs, &track, &game);
        assert_eq!(common(&c, &p), ["--no-inject", "--load-dlls-env", "LEONIDA_BENCHMARK_DLL", "--env-prefix", "LEONIDA_", "--arg=--console", "--arg=series-x"]);
        let e = envs(&c);
        for (k, v) in [("LEONIDA_LUA", "0"), ("LEONIDA_NO_MODS", "1"), ("LEONIDA_FRAME_GENERATION", "off"), ("LEONIDA_LOG", "info")] {
            assert!(e.contains(&(k.into(), Some(v.into()))), "{k}");
        }
        assert!(e.contains(&("LEONIDA_FSR_PATH".into(), Some(root.join("mandy\\bin\\fsr").display().to_string()))));
        assert!(!e.iter().any(|(k, v)| k == "LEONIDA_DATA_DIR" && v.is_some()), "the data folder is the runner's");
        assert_eq!((p.cache.clone(), p.confidence), (root.join("mandy\\cache"), "mandy"));
        assert!(plan(&root, "nope", "series-x", None).is_err());
        // An engine not there: said.
        fs::remove_file(root.join("bogdy\\bin\\victory-amd.exe")).unwrap();
        assert!(plan(&root, "bogdy", "series-x", None).unwrap_err().contains("VIctory Bogdy"));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn the_engines_own_panel_for_the_run_and_no_safe_mode_for_larp() {
        let root = scratch("panel");
        engines(&root);
        let panel = |e: &str, asked: bool| panel_env(&plan(&root, e, "series-x", None).unwrap(), asked);
        assert_eq!(panel("larp", true), Some(("LARP_PERF_OVERLAY", "medium")), "Larp's whole panel");
        assert_eq!(panel("vodka", true), Some(("LARP_PERF_OVERLAY", "1")));
        assert_eq!(panel("bogdy", true), Some(("BOGDY_PERF_OVERLAY", "1")));
        assert_eq!(panel("mandy", true), None, "Mandy shows its line at every start, its panel only with F3");
        assert_eq!(panel("larp", false), None, "not asked: nothing");
        let p = plan(&root, "larp", "series-s", None).unwrap();
        assert!(p.env.contains(&("LARP_SAFE_MODE".into(), "0".into())), "a crash marker never puts the run in Safe Mode");
        assert_eq!(safe_marker(&p), Some(root.join("larp\\cache\\safe-mode.marker")));
        assert_eq!(safe_marker(&plan(&root, "vodka", "series-x", None).unwrap()), None, "only Larp has one");
        for e in ["vodka", "bogdy", "mandy"] {
            assert!(!plan(&root, e, "series-x", None).unwrap().env.iter().any(|(k, _)| k.ends_with("SAFE_MODE")), "{e}");
        }
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn larps_crash_marker_after_a_run() {
        let d = scratch("marker");
        let m = d.join("cache").join("safe-mode.marker");
        assert_eq!(settle_marker(&m, None), None, "none before, none after: nothing");
        // The run crashed: its marker taken away, the player's next game starts as usual.
        put(&m, b"larp-safe-mode-marker=1\n");
        assert_eq!(settle_marker(&m, None), Some("cleared"));
        assert!(!m.exists());
        // One of the player's before the run: left, or put back when the run's clean end took it.
        let his = b"larp-safe-mode-marker=1\nhis\n".to_vec();
        put(&m, &his);
        assert_eq!(settle_marker(&m, Some(&his)), Some("kept"));
        fs::remove_file(&m).unwrap();
        assert_eq!(settle_marker(&m, Some(&his)), Some("kept"));
        assert_eq!(fs::read(&m).unwrap(), his);
        let _ = fs::remove_dir_all(&d);
    }

    fn ended(exit: u64, reason: &str) -> (Record, Value) {
        let v = json!({"status": "failed", "reason": reason, "failure": {"code": "game_exited", "game_exit_code": exit, "pass": 2}, "passes": []});
        (finish(Record::default(), Some(&v), Some(13), false), v)
    }

    #[test]
    fn a_card_lost_named_and_a_window_closed_by_the_player_stopped() {
        // Larp on his PC: 0x887A0005, the card removed.
        let (r, v) = ended(2289696773, "Victory exited during flyover (2289696773)");
        let r = read_end(r, Some(&v), "");
        assert_eq!((r.status.as_str(), r.failure.as_deref(), r.closed), ("failed", Some("gpu_lost"), false));
        assert!(gpu_lost(None, Some("Victory exited during flyover (2289696774)"), ""), "hung, from the reason alone");
        assert!(gpu_lost(None, None, "larp: host GPU failure: host GPU device removed after 6 submissions"));
        assert!(!gpu_lost(Some(1), Some("Victory exited during flyover (1)"), "title: suspending (window closed)"));
        // Vodka, Bogdy, Mandy on his PC: the window closed, exit code 0: stopped by him, not a failure.
        for log in ["INFO larp_hle::modules::lifecycle: title: suspending (window closed) routines=2", "INFO leonida_hle::modules::lifecycle: title: constraining then suspending (window closed)"] {
            let (r, v) = ended(0, "Victory exited during flyover (0)");
            let r = read_end(r, Some(&v), log);
            assert_eq!((r.status.as_str(), r.closed), ("stopped", true), "{log}");
            assert!(!goes_on(&r), "the queue stops with it");
        }
        // The game left by itself without its window closed: still a failure.
        let (r, v) = ended(0, "Victory exited during flyover (0)");
        assert_eq!(read_end(r, Some(&v), "nothing said").status, "failed");
        // A run that ended well is left as it is.
        let ok = Record { status: "complete".into(), ..Default::default() };
        assert_eq!(read_end(ok, None, "title: suspending (window closed)").status, "complete");
    }

    #[test]
    fn the_pass_measured_from_the_runners_steps() {
        let p = |l: &str| step(l).and_then(|s| measured_pass(&s));
        assert_eq!(p("Flyover: pass 2/6 phase flight"), Some(2));
        assert_eq!(p("Flyover: pass 2/6 checkpoint half"), Some(2));
        assert_eq!(p("Flyover: pass 2/6 phase warmup"), Some(0), "the warm-up is not measured");
        assert_eq!(p("Flyover: pass 2/6 finish flyover"), Some(0));
        assert_eq!(p("Track virage-reference: pass 1/6 city"), None);
        assert_eq!(p("Expected duration: about 7 min, 6 passes"), None);
    }

    #[test]
    fn the_cache_of_a_benchmark_is_the_one_the_engine_plays_with() {
        let there = std::env::temp_dir();
        assert_eq!(cache_inside(Path::new(r"D:\g"), there.clone(), PathBuf::from(r"D:\g\mandy\cache")), there);
        assert_eq!(cache_inside(Path::new(r"D:\g"), PathBuf::from(r"Q:\not\there"), PathBuf::from(r"D:\g\mandy\cache")), PathBuf::from(r"D:\g\mandy\cache"));
    }

    #[test]
    fn the_settings_copied_with_frame_generation_off() {
        assert_eq!(fg_off("[picture]\nupscaler = fsr\nframe_generation = 2x ; asked\n[layer]\nx = 1"), "[picture]\nupscaler = fsr\nframe_generation = off\n[layer]\nx = 1\n");
        assert_eq!(fg_off("[picture]\nupscaler = fsr\n"), "[picture]\nframe_generation = off\nupscaler = fsr\n");
        assert_eq!(fg_off(""), "[picture]\nframe_generation = off\n");
        assert_eq!(fg_off("[layer]\nx = 1"), "[layer]\nx = 1\n\n[picture]\nframe_generation = off\n");
        // The player's file is read, never written.
        let d = scratch("copy");
        let src = d.join("mine.ini");
        fs::write(&src, "[picture]\nframe_generation = 2x\nresolution = 2560x1440\nray_tracing = hardware\n").unwrap();
        fs::create_dir_all(d.join("t")).unwrap();
        let copy = settings_copy(&src, &d.join("t")).unwrap();
        assert_eq!(fs::read_to_string(&src).unwrap(), "[picture]\nframe_generation = 2x\nresolution = 2560x1440\nray_tracing = hardware\n");
        assert_eq!(fs::read_to_string(d.join("t").join("settings.ini")).unwrap(), copy);
        let s = setup_of(&copy, "series-s", &[]);
        assert_eq!((s.console.as_deref(), s.output.as_deref(), s.fg.as_deref(), s.rt), (Some("series-s"), Some("2560x1440"), Some("off"), Some(true)));
        let s = setup_of("[picture]\nupscaler = FSR\nupscaler_mode = balanced\nrt = off\n", "series-x", &[("LARP_RESOLUTION".into(), "3440x1440".into())]);
        assert_eq!((s.output.as_deref(), s.upscaler.as_deref(), s.mode.as_deref(), s.rt), (Some("3440x1440"), Some("fsr"), Some("balanced"), Some(false)));
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn the_runners_lines_followed() {
        let steps: Vec<Value> = RUNNER_LOG.lines().filter_map(step).collect();
        assert_eq!(steps[0], json!({"kind": "listed", "pass": 1, "of": 6, "name": "abismo-key-road/day-night"}));
        assert_eq!(steps[6], json!({"kind": "expected", "minutes": 10}));
        assert!(steps.contains(&json!({"kind": "pass", "pass": 3, "of": 6, "what": "phase", "name": "flight"})));
        assert!(steps.contains(&json!({"kind": "pass", "pass": 6, "of": 6, "what": "finish", "name": "session"})));
        assert_eq!(step("Flyover: anchor player"), None);
        assert_eq!(step("complete: D:\\g\\run.json"), None);
    }

    #[test]
    fn exit_codes_named() {
        assert_eq!([0, 3, 4, 10, 11, 13, 16, 20].map(|c| exit_name(Some(c))), ["complete", "contaminated", "cancelled", "scenario_error", "startup_timeout", "game_exited", "host_busy", "hook_not_loaded"]);
        assert_eq!((exit_name(Some(7)), exit_name(None)), ("internal", "stopped"));
        // Without a report: the code's name.
        let r = finish(Record::default(), None, Some(20), false);
        assert_eq!((r.status.as_str(), r.failure.as_deref(), r.code), ("failed", Some("hook_not_loaded"), Some(20)));
        let r = finish(Record::default(), None, Some(3), false);
        assert_eq!((r.status.as_str(), r.failure), ("contaminated", None));
        assert_eq!(finish(Record::default(), None, None, true).status, "stopped");
        // A failure the report names: its code and its event.
        let v = json!({"status": "failed", "failure": {"code": "scenario_error", "event": "camera_not_on_route", "pass": 6}, "reason": "the camera left the route", "track": {"name": "virage-reference", "sha256": "ab"}, "passes": []});
        let r = finish(Record::default(), Some(&v), Some(10), false);
        assert_eq!((r.status.as_str(), r.failure.as_deref(), r.event.as_deref(), r.reason.as_deref()), ("failed", Some("scenario_error"), Some("camera_not_on_route"), Some("the camera left the route")));
    }

    #[test]
    fn the_real_report_read() {
        let v: Value = serde_json::from_str(RUN_JSON).unwrap();
        let r = finish(Record { engine: "mandy".into(), ..Default::default() }, Some(&v), Some(0), false);
        assert_eq!((r.status.as_str(), r.track.as_str(), r.track_sha256.as_deref()), ("complete", "virage-reference", Some("2bac4a4037b3751c0e63d00b4e2539532c882459bea67dd40f024c6a37cb428c")));
        assert_eq!((r.fps, r.fps_passes, r.p50, r.p95, r.p99, r.samples, r.seconds), (Some(53.25), Some(55.32), Some(18.35), Some(24.37), Some(27.51), Some(23917), Some(449)));
        assert_eq!(r.passes.len(), 6);
        assert_eq!(r.passes[0], PassRec { index: 1, part: "abismo-key-road".into(), name: "day-night".into(), status: "complete".into(), fps: Some(65.79), p95: Some(16.55), p99: Some(17.36) });
        assert_eq!((r.passes[5].part.as_str(), r.passes[5].fps), ("fast-drive", Some(47.07)));
        assert!(!r.diagnostic && r.failure.is_none());
        assert_eq!(card_of("leonida        build 2.1.2\ngpu            AMD Radeon RX 7800 XT (vendor 0x1002, device 0x747e), driver 1\n").as_deref(), Some("AMD Radeon RX 7800 XT"));
        assert_eq!(card_of("no card"), None);
    }

    #[test]
    fn the_report_found_in_the_runs_folder() {
        let d = scratch("report");
        assert!(report_in(&d).is_none());
        put(&d.join("20261221T120843Z-1").join("run.json"), RUN_JSON.as_bytes());
        put(&d.join("20261221T130000Z-2").join("notes.txt"), b"x");
        let (dir, v) = report_in(&d).unwrap();
        assert!(dir.ends_with("20261221T120843Z-1") && v["status"] == "complete");
        let _ = fs::remove_dir_all(&d);
    }

    fn rec(id: &str, engine: &str, at: &str, status: &str, sha: Option<&str>) -> Record {
        Record { id: id.into(), engine: engine.into(), at: at.into(), status: status.into(), track_sha256: sha.map(String::from), ..Default::default() }
    }

    #[test]
    fn only_complete_runs_of_one_track_compare() {
        let a = rec("a", "larp", "1", "complete", Some("t1"));
        assert!(comparable(&a, &rec("b", "vodka", "2", "complete", Some("t1"))));
        assert!(!comparable(&a, &rec("b", "vodka", "2", "complete", Some("t2"))), "another track revision");
        assert!(!comparable(&a, &rec("b", "vodka", "2", "failed", Some("t1"))));
        assert!(!comparable(&a, &rec("b", "vodka", "2", "contaminated", Some("t1"))));
        let mut d = rec("b", "vodka", "2", "complete", Some("t1"));
        d.diagnostic = true;
        assert!(!comparable(&a, &d), "a diagnostic run");
        assert!(!comparable(&a, &rec("b", "vodka", "2", "complete", None)));
    }

    #[test]
    fn the_history_one_entry_per_run_newest_first() {
        let first = rec("larp-1", "larp", "2026-12-21T10:00:00+01:00", "running", None);
        let h = merge(vec![first], vec![rec("larp-1", "larp", "2026-12-21T10:00:00+01:00", "complete", Some("t"))]);
        assert_eq!((h.len(), h[0].status.as_str()), (1, "complete"), "its end replaces its start");
        let many: Vec<Record> = (0..35).map(|i| rec(&format!("v-{i}"), "vodka", &format!("2026-12-{:02}T10:00:00Z", i % 28 + 1), "complete", Some("t"))).collect();
        let h = merge(h, many);
        assert_eq!(h.iter().filter(|r| r.engine == "vodka").count(), 30);
        assert!(h.windows(2).all(|w| w[0].at >= w[1].at));
        assert_eq!(interrupted(vec![rec("x", "larp", "1", "running", None)])[0].status, "interrupted");
        // Kept in the launcher's folder and read back.
        let root = scratch("hist");
        keep(&root, rec("mandy-1", "mandy", "2026-12-21T12:08:43+01:00", "complete", Some("t")));
        let back = history(&root);
        assert_eq!((back.len(), back[0].id.as_str()), (1, "mandy-1"));
        assert!(root.join("logs\\launcher\\virage.json").is_file());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn the_queue_in_order_and_stopped_at_the_first_failure() {
        assert_eq!(queue(&["mandy", "larp", "vodka", "bogdy"], "vodka", true), ["vodka", "bogdy", "mandy"], "Larp is left out for now");
        assert_eq!(queue(&["mandy", "larp"], "mandy", false), ["mandy"]);
        assert!(queue(&["mandy", "larp"], "larp", false).is_empty(), "Larp is not offered for now");
        assert!(queue(&["mandy"], "larp", false).is_empty());
        assert!(goes_on(&rec("a", "larp", "1", "complete", Some("t"))));
        assert!(!["failed", "contaminated", "cancelled", "stopped"].iter().any(|s| goes_on(&rec("a", "larp", "1", s, None))));
    }

    #[test]
    fn a_run_refused_before_anything_starts() {
        let root = scratch("refused");
        let tool = Tool { dir: root.join("t"), version: "0.7.2".into(), source: "mandy".into() };
        let stop = AtomicBool::new(false);
        let r = run(&root, &tool, "larp", "nowhere", "series-x", None, RunOpts::default(), |_| panic!("started"), |_| {}, &stop);
        assert_eq!((r.status.as_str(), r.failure.as_deref(), r.reason.as_deref()), ("failed", Some("launcher"), Some("Parcours VIrage inconnu.")));
        engines(&root);
        // Vodka with VIrage 0.7.2: not named by it, refused before its folder is made.
        let r = run(&root, &tool, "vodka", "virage-reference", "series-x", None, RunOpts::default(), |_| panic!("started"), |_| {}, &stop);
        assert!(r.reason.unwrap().contains("0.7.3"));
        assert!(!root.join("logs\\launcher\\virage\\vodka").exists());
        let _ = fs::remove_dir_all(&root);
    }
}
