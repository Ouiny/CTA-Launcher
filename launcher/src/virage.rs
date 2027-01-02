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

/// A release of VIrage we trust: the SHA-256 its release page publishes for its headless Windows archive
/// (`SHA256SUMS`), and those of the two programs in it, as its release notes and its own `SHA256SUMS.txt`
/// give them: its verifier (`VIrage-App.exe`) and its DLL (`mods/VIrage.asi`).
pub struct Pin {
    pub version: &'static str,
    pub zip_sha256: &'static str,
    pub exe_sha256: Option<&'static str>,
    pub dll_sha256: Option<&'static str>,
}

/// Newest first. 1.1.2 (31 Dec 2026): the headless package, read here on 2027-01-02. From 1.0 on the
/// DLL flies and measures by itself, loaded by the engine as a mod; the 0.7 runner (`virage.exe`) this
/// launcher used before is gone, and a 0.7 package left on the disk is no longer used.
pub const PINS: [Pin; 1] = [Pin {
    version: "1.1.2",
    zip_sha256: "ad61aef92d75afbdf7e4d49d50f48e9afc232d759b5cf028362a84e3d6b9a0d3",
    exe_sha256: Some("9dfe08178a9b7379e5325e9772450e61000b540040902b71c3dbce89641fd2e4"),
    dll_sha256: Some("2580427766ef25a444a428f999bb4827416abc5f7e747dc63c3ab61119255116"),
}];

/// The most a download may weigh: the 1.1.2 headless archive is 5 MB.
pub const ZIP_MOST: u64 = 64 << 20;
/// What the 1.1.2 headless package takes once unpacked (28 files), told before a download.
pub const UNPACKED: u64 = 11_985_271;
/// The tracks the page offers, the short one first: the downtown zone of the reference alone (about 4
/// minutes; its results stand on their own), the reference (six zones, seven passes, about 25 minutes),
/// and the quick route (one minute measured).
pub const TRACKS: [&str; 3] = ["portwatch-short", "virage-reference", "city_60s"];

/// A track's file, relative to the DLL's folder as `VIRAGE_ROUTE` wants it, its passes and about how
/// many minutes it takes (VIrage's own words: `docs/launcher.md`, and seven passes for the reference).
pub fn track_file(track: &str) -> Option<(&'static str, u32, u64)> {
    match track {
        "portwatch-short" => Some(("tracks\\portwatch-short.toml", 1, 4)),
        "virage-reference" => Some(("tracks\\virage-reference.toml", 7, 25)),
        "city_60s" => Some(("routes\\city_60s.flight", 1, 4)),
        _ => None,
    }
}

/// Whether a track is flown once unmeasured first (`VIRAGE_WARMUP_RUNS=1`), so that the measured flight
/// is not the first of its game process, which VIrage warns about (shader, pipeline and streaming caches
/// cold). The two one-pass tracks: one more flight of about a minute and a half. Not the reference, which
/// it would double.
pub fn warms_up(track: &str) -> bool {
    matches!(track, "portwatch-short" | "city_60s")
}

/// What VIrage itself warns of in a series (`series_summary.json`, `comparability`), as the page's keys:
/// `cold` (a measured run was the first flight of its process), `background` (other programs loaded the
/// PC during the measure), `settings` (it could not read the game's own settings, and so compares nothing).
pub fn warnings(series: &Path) -> Vec<String> {
    fn walk(d: &Path, depth: u32, out: &mut Vec<PathBuf>) {
        for e in fs::read_dir(d).into_iter().flatten().flatten() {
            let p = e.path();
            if p.is_dir() {
                if depth > 0 {
                    walk(&p, depth - 1, out);
                }
            } else if e.file_name() == "series_summary.json" {
                out.push(p);
            }
        }
    }
    let mut files = Vec::new();
    walk(series, 3, &mut files);
    let mut out: Vec<String> = Vec::new();
    for f in files {
        let Some(v) = fs::read(&f).ok().and_then(|b| serde_json::from_slice::<Value>(&b).ok()) else { continue };
        let c = &v["comparability"];
        let some = |k: &str| c[k].as_array().is_some_and(|a| !a.is_empty());
        for (key, on) in [("cold", some("cold_start_runs")), ("background", some("elevated_runs")), ("settings", c["settings"].as_str() == Some("SETTINGS UNKNOWN"))] {
            if on && !out.iter().any(|k| k == key) {
                out.push(key.to_string());
            }
        }
    }
    out
}

pub fn package(version: &str) -> String {
    format!("virage-v{version}-headless-win-x64")
}

pub fn url(version: &str) -> String {
    format!("https://github.com/VIrage-bench/VIrage/releases/download/v{version}/{}.zip", package(version))
}

/// Where we keep ours: `<game folder>\tools\virage\<package>`.
pub fn ours_dir(root: &Path) -> PathBuf {
    root.join("tools").join("virage")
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

/// The package's own list (`SHA256SUMS.txt`): each file's SHA-256 by its path (with `/`).
fn listed(dir: &Path) -> Option<std::collections::BTreeMap<String, String>> {
    let text = fs::read_to_string(dir.join(SUMS)).ok()?;
    Some(text.lines().filter_map(|l| l.split_once(char::is_whitespace)).map(|(sha, name)| (name.trim().trim_start_matches('*').replace('\\', "/"), sha.to_ascii_lowercase())).collect())
}

const SUMS: &str = "SHA256SUMS.txt";
const APP: &str = "VIrage-App.exe";
const ASI: &str = "mods/VIrage.asi";

/// Whether `dir` holds the package of `pin` whole enough to run: its verifier and its DLL there with
/// the SHA-256 pinned, and the tracks the page offers.
fn package_ok(dir: &Path, pin: &Pin) -> bool {
    let want = |name: &str, own: Option<&str>| cached_sha256(&dir.join(name)).is_some_and(|found| own.is_some_and(|o| o.eq_ignore_ascii_case(&found)));
    want(APP, pin.exe_sha256) && want(ASI, pin.dll_sha256) && TRACKS.iter().all(|t| track_file(t).is_some_and(|(f, _, _)| dir.join("mods").join(f).is_file()))
}

/// The tool to run: ours, newest pinned version first. `None`: to download.
pub fn find_in(ours: &Path) -> Option<Tool> {
    find_among(ours, &PINS)
}

fn find_among(ours: &Path, pins: &[Pin]) -> Option<Tool> {
    pins.iter().find_map(|p| {
        let d = ours.join(package(p.version));
        package_ok(&d, p).then(|| Tool { dir: d, version: p.version.into(), source: "ours".into() })
    })
}

pub fn find(root: &Path) -> Option<Tool> {
    find_in(&ours_dir(root))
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

/// Every file of an unpacked package (relative, with `/`), its own list left out.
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
                // A link counts as a file: it is refused below, being in no list.
                out.push(r.to_string_lossy().replace('\\', "/"));
            }
        }
    }
    out.retain(|f| f != SUMS);
    out.sort();
    out
}

/// An unpacked package checked against its own list (`SHA256SUMS.txt`), itself from an archive whose
/// SHA-256 was checked: every file it lists there with its SHA-256, no other file, and the two
/// programs as pinned.
pub fn check_unpacked(dir: &Path, pin: &Pin) -> Result<(), String> {
    let bad = || "Archive VIrage différente de celle publiée : rien n'a été installé.".to_string();
    let listed = listed(dir).ok_or_else(bad)?;
    let found = files_under(dir);
    if found.len() != listed.len() || found.iter().any(|f| !listed.contains_key(f)) {
        return Err(bad());
    }
    for (name, sha) in &listed {
        if name.contains("..") || Path::new(name).is_absolute() {
            return Err(bad());
        }
        if !file_sha256(&dir.join(name)).is_some_and(|f| f.eq_ignore_ascii_case(sha)) {
            return Err(bad());
        }
    }
    if !package_ok(dir, pin) {
        return Err(bad());
    }
    Ok(())
}

/// Downloads the newest pinned version from its GitHub release into ours: the archive checked against
/// the SHA-256 pinned (and refused past `ZIP_MOST`), unpacked aside with Windows' own `tar`, checked
/// to hold its one folder and only the files its own list names, then put in place. Nothing of it is
/// run before that. `said` hears the step, and during the download the bytes got. `stop` cancels it.
pub fn install(root: &Path, mut said: impl FnMut(&str, u64), stop: &AtomicBool) -> Result<Tool, String> {
    let p = &PINS[0];
    let ours = ours_dir(root);
    let at = ours.join(package(p.version));
    if package_ok(&at, p) {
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
    /// The variable naming its mods folder, pointed at the run's own folder, which holds VIrage alone
    /// (its DLL, its settings, its routes and tracks): the player's mods are not loaded.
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
            Ok(Plan { engine: "vodka", exe: bin.join("vodka.exe"), args, prefixes: vec!["LARP_"], dll_env: None, cache: home.join("cache"), settings: title(&home), env, mods_env: Some("LARP_MODS_DIR"), needs: None, panel: Some(("LARP_PERF_OVERLAY", "1")), confidence: "named" })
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
            Ok(Plan { engine: "bogdy", exe: bin.join("victory-amd.exe"), args, prefixes: vec!["BOGDY_", "VICTORY_"], dll_env: None, cache, settings: title(&home), env, mods_env: Some("BOGDY_MODS_DIR"), needs: None, panel: Some(("BOGDY_PERF_OVERLAY", "1")), confidence: "untested" })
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
    json!({"larp": {"confidence": "named", "needs": null}, "vodka": {"confidence": "named", "needs": null}, "bogdy": {"confidence": "untested", "needs": null}, "mandy": {"confidence": "mandy", "needs": null}})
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

/// The run's own mods folder filled with VIrage alone, as its launcher contract asks: its DLL (named
/// `.dll`, which every engine here loads), its settings, its routes and its tracks beside it.
pub fn mods_fill(tool: &Tool, mods: &Path) -> Result<PathBuf, String> {
    fn copy(from: &Path, to: &Path) -> std::io::Result<()> {
        fs::create_dir_all(to)?;
        for e in fs::read_dir(from)?.flatten() {
            let (a, b) = (e.path(), to.join(e.file_name()));
            if e.file_type()?.is_dir() { copy(&a, &b)? } else { fs::copy(&a, &b).map(|_| ())? }
        }
        Ok(())
    }
    let src = tool.dir.join("mods");
    let dll = mods.join(DLL);
    let done = (|| {
        fs::create_dir_all(mods)?;
        fs::copy(src.join("VIrage.asi"), &dll)?;
        fs::copy(src.join("VIrage.ini"), mods.join("VIrage.ini"))?;
        copy(&src.join("routes"), &mods.join("routes"))?;
        copy(&src.join("tracks"), &mods.join("tracks"))
    })();
    done.map(|()| dll).map_err(|e: std::io::Error| format!("VIrage non copié pour le benchmark : {e}"))
}

/// The name VIrage's DLL has in a run's mods folder.
pub const DLL: &str = "virage.dll";

/// The folder VIrage's DLL is told as the run's (`BENCHMARK_RUN_DIR`), where its proof of loading is
/// written. Mandy loads the DLL itself and only takes one named `virage.dll` that sits in that very
/// folder ("Expected the VIrage DLL in its own run directory", Mandy 2.2.7): for it, the DLL's own.
pub fn loaded_dir(plan: &Plan, dirs: &RunDirs) -> PathBuf {
    if plan.dll_env.is_some() { dirs.mods.clone() } else { dirs.dir.clone() }
}

/// The engine's own command for a benchmark, as the launcher starts it for a game (`<exe> run <game>
/// --execute <args>`), over a clean environment: its data folder the run's own (the settings copied
/// there, no save), its cache the one it plays with, its mods folder the run's (VIrage alone) or its DLL
/// named to it, and what VIrage's DLL is asked (`docs/launcher.md`: fly `route` once and end the game,
/// its results in the run's `runs` folder, its proof of loading in the run's folder). No window of ours.
pub fn command(plan: &Plan, dirs: &RunDirs, route: &str, warm: bool, game: &Path) -> Command {
    let mut cmd = Command::new(&plan.exe);
    if let Some(bin) = plan.exe.parent() {
        cmd.current_dir(bin);
    }
    cmd.arg("run").arg(game).arg("--execute").args(&plan.args);
    for (k, _) in std::env::vars() {
        if NOT_INHERITED.iter().any(|p| k.to_ascii_uppercase().starts_with(p)) {
            cmd.env_remove(k);
        }
    }
    let loads_mods = plan.mods_env.is_some();
    for (k, v) in &plan.env {
        // Its mods are on for the run when that is how VIrage gets in: their folder is the run's own.
        if !(loads_mods && k.ends_with("_NO_MODS")) {
            cmd.env(k, v);
        }
    }
    for p in &plan.prefixes {
        cmd.env(format!("{p}DATA_DIR"), dirs.title.parent().unwrap_or(&dirs.dir));
        cmd.env(format!("{p}CACHE_DIR"), &plan.cache);
        // The game's folder named as each engine's own start names it (Mandy's plan carries its own).
        if !plan.env.iter().any(|(k, _)| *k == format!("{p}GAME_DIR")) {
            cmd.env(format!("{p}GAME_DIR"), game.parent().unwrap_or(game));
        }
    }
    if let Some(var) = plan.mods_env {
        cmd.env(var, &dirs.mods);
    }
    if let Some(var) = plan.dll_env {
        cmd.env(var, dirs.mods.join(DLL));
    }
    cmd.env("VIRAGE_AUTO", "1").env("VIRAGE_EXIT", "1").env("VIRAGE_ROUTE", route).env("VIRAGE_RUNS", "1").env("VIRAGE_WARMUP_RUNS", if warm { "1" } else { "0" });
    cmd.env("VIRAGE_SERIES_DIR", &dirs.runs).env("BENCHMARK_RUN_DIR", loaded_dir(plan, dirs));
    cmd.stdin(Stdio::null());
    cmd.creation_flags(backend::CREATE_NO_WINDOW);
    cmd
}

/// Whether the engine of `plan` has a way to load VIrage's DLL from the run's folder.
pub fn loads(plan: &Plan) -> bool {
    plan.mods_env.is_some() || plan.dll_env.is_some()
}

// --- Its progress ---

/// The run documents VIrage's DLL has written under `series` so far (`run_NN.json`, in a folder per
/// pass when the track has several), in the order of their paths.
pub fn series_docs(series: &Path) -> Vec<PathBuf> {
    fn walk(d: &Path, depth: u32, out: &mut Vec<PathBuf>) {
        for e in fs::read_dir(d).into_iter().flatten().flatten() {
            let (p, name) = (e.path(), e.file_name().to_string_lossy().to_ascii_lowercase());
            if p.is_dir() {
                if depth > 0 {
                    walk(&p, depth - 1, out);
                }
            } else if name.starts_with("run_") && name.ends_with(".json") {
                out.push(p);
            }
        }
    }
    let mut out = Vec::new();
    walk(series, 3, &mut out);
    out.sort();
    out
}

/// A step for the page from how many passes are written: the next one is being flown.
pub fn step(done: u32, of: u32) -> Value {
    json!({"kind": "pass", "pass": (done + 1).min(of.max(1)), "of": of, "what": "phase", "name": "flight"})
}

// --- Its report ---

/// The name of the game's exit code in a benchmark (`docs/failures.md`), the page's key for its words.
pub fn exit_name(code: Option<i32>) -> &'static str {
    match code {
        Some(0) => "complete",
        Some(21) => "run_invalid",
        Some(22) => "setup_failed",
        None => "stopped",
        _ => "game_exited",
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
    /// The mean of the slowest 1 % of its frames, as frames a second (VIrage 1.0 and later).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub low1: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub low01: Option<f64>,
}

/// One VIrage run as the page compares it. `status` is VIrage's (`complete`, `contaminated`, `failed`,
/// `cancelled`), or `stopped` (ended from the launcher) or `interrupted` (the launcher closed during
/// it); `failure` the code of a failure (`hook_not_loaded`, `scenario_error`, ...) and `event` the
/// event that stopped the flight (`camera_not_on_route`). `fps` is VIrage's `summary.fps_mean` (all
/// frames of every pass: 1000 × frames / their total time in ms), `fps_passes` its `fps_mean_of_passes`
/// (each pass counting the same), `p50`/`p95`/`p99` its frame-time percentiles (nearest rank, ms).
/// From VIrage 1.0 on the figures are those of its run documents: `fps` all frames over all the
/// measured time, `low1`/`low01` the worst pass's 1 % and 0.1 % lows, the percentiles those of a
/// one-pass run only (none is made up across passes).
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
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub low1: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub low01: Option<f64>,
    /// What VIrage itself warns of in this run ([`warnings`]).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub warnings: Vec<String>,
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

/// What the run documents say, into `rec`: each measured one a pass (its zone from its folder's name,
/// its figures), the run's own figures from them all, and the track's fingerprint as the documents'
/// notes give it (`track_sha256 <hash>`), else the route's own.
pub fn read_series(rec: &mut Record, docs: &[(String, Value)]) {
    let measured: Vec<&(String, Value)> = docs.iter().filter(|(_, v)| v["is_warmup_run"] != true).collect();
    let num = |v: &Value| v.as_f64();
    rec.passes = measured.iter().enumerate().map(|(i, (folder, v))| PassRec {
        index: i as u32 + 1,
        part: folder.split_once('_').and_then(|(_, r)| r.split_once('_')).map_or(folder.as_str(), |(_, name)| name).to_string(),
        name: v["route"]["name"].as_str().unwrap_or("").to_string(),
        status: if v["valid"] == true { "complete".into() } else { "invalid".into() },
        fps: r2(num(&v["avg_fps"])),
        p95: r2(num(&v["p95_ms"])),
        p99: r2(num(&v["p99_ms"])),
        low1: r2(num(&v["low_1pct_avg_fps"])),
        low01: r2(num(&v["low_0_1pct_avg_fps"])),
    }).collect();
    let (frames, secs): (u64, f64) = measured.iter().fold((0, 0.0), |(f, s), (_, v)| (f + v["frames"].as_u64().unwrap_or(0), s + num(&v["duration_s"]).unwrap_or(0.0)));
    rec.samples = Some(frames).filter(|f| *f > 0);
    rec.seconds = Some(secs.round() as u64).filter(|s| *s > 0);
    rec.fps = r2((secs > 0.0).then(|| frames as f64 / secs));
    let fps: Vec<f64> = rec.passes.iter().filter_map(|p| p.fps).collect();
    rec.fps_passes = r2((!fps.is_empty()).then(|| fps.iter().sum::<f64>() / fps.len() as f64));
    let least = |f: fn(&PassRec) -> Option<f64>| rec.passes.iter().filter_map(f).min_by(|a, b| a.total_cmp(b));
    (rec.low1, rec.low01) = (least(|p| p.low1), least(|p| p.low01));
    if let [(_, v)] = measured.as_slice() {
        (rec.p50, rec.p95, rec.p99) = (r2(num(&v["p50_ms"])), r2(num(&v["p95_ms"])), r2(num(&v["p99_ms"])));
    }
    let noted = |v: &Value| v["notes"].as_array().into_iter().flatten().filter_map(Value::as_str).find_map(|n| {
        let rest = &n[n.find("track_sha256 ")? + 13..];
        Some(rest.chars().take_while(char::is_ascii_hexdigit).collect::<String>()).filter(|h| h.len() == 64)
    });
    rec.track_sha256 = measured.iter().find_map(|(_, v)| noted(v)).or_else(|| match measured.as_slice() {
        [(_, v)] => v["route"]["sha256"].as_str().map(String::from),
        _ => None,
    });
    rec.reason = measured.iter().find_map(|(_, v)| v["invalid_reason"].as_str().map(String::from));
    rec.card = rec.card.take().or_else(|| measured.first().and_then(|(_, v)| v["system"]["gpus"][0]["name"].as_str().or(v["system"]["gpus"][0].as_str()).map(String::from)));
}

/// The record of a run that has ended. `loaded`: VIrage's DLL left its proof of loading; `verified`:
/// its own verifier accepted every document (`None`: it could not be asked); `passes`: those the track
/// holds. Complete only with the game ended by VIrage itself (0), every pass written and valid, and
/// the verifier's yes. `stopped` when the launcher ended it.
pub fn finish(mut rec: Record, docs: &[(String, Value)], code: Option<i32>, loaded: bool, verified: Option<bool>, passes: u32, stopped: bool) -> Record {
    rec.code = code;
    read_series(&mut rec, docs);
    // How many passes the track holds: as the documents' own notes say (`pass N/M of track`), else as listed here.
    let noted = docs.iter().flat_map(|(_, v)| v["notes"].as_array().into_iter().flatten().filter_map(Value::as_str)).find_map(|n| {
        let rest = n.strip_prefix("pass ")?;
        rest.split_once('/')?.1.split_whitespace().next()?.parse::<u32>().ok()
    });
    let whole = rec.passes.len() as u32 >= noted.unwrap_or(passes).max(1) && rec.passes.iter().all(|p| p.status == "complete");
    let (status, failure) = match (code, loaded) {
        _ if stopped => ("stopped", None),
        (_, false) => ("failed", Some("hook_not_loaded")),
        (Some(0), _) if !whole => ("failed", Some("frame_data")),
        (Some(0), _) if verified == Some(false) => ("failed", Some("verify")),
        (Some(0), _) if verified.is_none() => ("failed", Some("tooling")),
        (Some(0), _) => ("complete", None),
        (c, _) => ("failed", Some(exit_name(c))),
    };
    rec.status = status.into();
    rec.failure = failure.map(String::from);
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
    matches!(rec.failure.as_deref(), Some("game_exited" | "frame_data")) && exit.is_none_or(|c| c == 0) && log.contains("suspending (window closed)")
}

/// The end of `rec` read with the engine's log: a card lost named (`gpu_lost`), a window closed by the
/// player counted as stopped by him, the passes already flown kept either way.
pub fn read_end(mut rec: Record, log: &str) -> Record {
    let exit = rec.code.map(|c| c as u32 as u64);
    if rec.status == "failed" && matches!(rec.failure.as_deref(), Some("game_exited" | "frame_data")) {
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
/// file, and put back when the run ends; `modsx::back_all` puts back one left aside by a launcher that was closed meanwhile.
/// The same for every proxy `modsx` knows as a mods loader or a mod (VISE's, a `winmm.dll` mod): `modsx::aside`.
#[cfg(test)]
const LOADER: &str = "xinput1_4.dll";
#[cfg(test)]
const LOADER_ASIDE: &str = "xinput1_4.dll.cta-aside";

#[cfg(test)]
fn is_loader(b: &[u8]) -> bool {
    crate::modsx::loader_of(b).is_some()
}

/// The proxies of `bin` put aside, if there are mods loaders or mods among them (never another file of that name).
pub fn loader_aside(bin: &Path) -> Option<crate::modsx::Aside> {
    crate::modsx::aside(bin)
}

/// The proxies of `bin` back under their names, unless one is there (then the one aside is the older: removed).
#[cfg(test)]
fn loader_back(bin: &Path) {
    crate::modsx::back(bin)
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
    let Some((route, passes, minutes)) = track_file(track).filter(|_| TRACKS.contains(&track)) else { return fail(rec, "Parcours VIrage inconnu.".into()) };
    let (game, ok) = backend::game_exe(root);
    let Some(game) = game.filter(|_| ok).map(PathBuf::from) else { return fail(rec, "Exe du jeu introuvable".into()) };
    let mut plan = match plan(root, engine, console, budget) {
        Ok(p) => p,
        Err(e) => return fail(rec, e),
    };
    if !tool_fits(&tool.version, plan.needs) {
        return fail(rec, format!("VIrage {} ne connaît pas ce moteur : télécharge VIrage {}.", tool.version, plan.needs.unwrap_or("")));
    }
    if !loads(&plan) {
        return fail(rec, "Ce moteur ne sait pas charger VIrage depuis un dossier à part.".into());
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
    if let Err(e) = mods_fill(tool, &dirs.mods) {
        return fail(rec, e);
    }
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
    let mut cmd = command(&plan, &dirs, route, warms_up(track), &game);
    let engine_log = dirs.dir.join("engine.log");
    let (out, err) = match fs::File::create(&engine_log).and_then(|o| o.try_clone().map(|e| (o, e))) {
        Ok(both) => both,
        Err(_) => return fail(rec, "Journal du benchmark non créé.".into()),
    };
    cmd.stdout(out).stderr(err);
    let _ = fs::write(dirs.dir.join("cta.json"), serde_json::to_string_pretty(&rec).unwrap_or_default());
    keep(root, rec.clone());
    // The player's mods off means the loader beside the engine too, for the length of the run.
    let _loader = plan.exe.parent().and_then(loader_aside);
    let began = std::time::Instant::now();
    let mut child = match cmd.spawn() {
        Ok(c) => c,
        Err(e) => {
            let r = fail(rec, format!("Moteur non démarré pour le benchmark : {e}"));
            keep(root, r.clone());
            return r;
        }
    };
    started(child.id());
    said(json!({"kind": "start"}));
    said(json!({"kind": "expected", "minutes": minutes}));
    said(json!({"kind": "listed", "pass": passes, "of": passes, "name": track}));
    let pass = Arc::new(AtomicU32::new(0));
    let exe = plan.exe.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let sampler = crate::sysstats::Sampler::start(dirs.dir.join("system.jsonl"), child.id(), exe, pass.clone());
    // The pass being flown: the one after those whose document is written, once VIrage is in the game.
    let loaded = loaded_dir(&plan, &dirs).join(LOADED);
    let mut told = u32::MAX;
    let mut follow = |said: &mut dyn FnMut(Value)| {
        if !loaded.is_file() {
            return;
        }
        // A warm-up flight writes its document too: it is no pass of the track.
        let done = (series_docs(&dirs.runs).len() as u32).saturating_sub(warms_up(track) as u32);
        if done != told {
            told = done;
            let s = step(done, passes);
            pass.store(measured_pass(&s).unwrap_or(0), Ordering::SeqCst);
            said(s);
        }
    };
    // The longest a run may take: twice what VIrage says of its track, and a quarter of an hour for the
    // engine's start (its first start makes its pipelines). Past it the game is ended, as VIrage's example does.
    let limit = Duration::from_secs((minutes * 2 + 15) * 60);
    let mut late = false;
    let code = loop {
        match child.try_wait() {
            Ok(Some(st)) => break st.code(),
            Ok(None) => {}
            Err(_) => break None,
        }
        late = began.elapsed() > limit;
        if late || stop.load(Ordering::SeqCst) {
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
    let samples = sampler.stop();
    rec.wall = began.elapsed().as_secs();
    if !samples.is_empty() {
        rec.system = Some(crate::sysstats::summary(&samples, crate::sysstats::vram_total_mb()));
    }
    let stopped = stop.load(Ordering::SeqCst);
    let docs: Vec<(String, Value)> = series_docs(&dirs.runs).into_iter().filter_map(|p| {
        let v: Value = serde_json::from_slice(&fs::read(&p).ok()?).ok()?;
        let folder = p.parent().filter(|d| *d != dirs.runs).and_then(Path::file_name).map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        Some((folder, v))
    }).collect();
    // Its own verifier says whether each document stands (`verify`: 0 yes, 1 no), its words kept beside the run.
    let verified = if docs.is_empty() || stopped { Some(false) } else { verify(tool, &dirs) };
    let log = log_tail(&engine_log);
    rec.card = fs::read(&engine_log).ok().and_then(|b| card_of(&String::from_utf8_lossy(&b[..b.len().min(1 << 20)])));
    if let Some(m) = &marker {
        rec.safe_mode = settle_marker(m, marker_before.as_deref()).map(str::to_string);
    }
    rec.warnings = warnings(&dirs.runs);
    let mut rec = finish(rec, &docs, code, loaded_dir(&plan, &dirs).join(LOADED).is_file(), verified, passes, stopped);
    if late && !stopped {
        (rec.status, rec.failure) = ("failed".into(), Some("scenario_timeout".into()));
    }
    let rec = read_end(rec, &log);
    let _ = fs::write(dirs.dir.join("cta.json"), serde_json::to_string_pretty(&rec).unwrap_or_default());
    keep(root, rec.clone());
    rec
}

/// The file VIrage's DLL writes in the run's folder as soon as it is in the game.
pub const LOADED: &str = "virage-loaded.txt";

/// VIrage's own verifier asked about a run's documents (`VIrage-App.exe verify <series>`), without a
/// window, two minutes at most: `Some(true)` when it accepts them all, `Some(false)` when it rejects
/// one, `None` when it could not be run. What it printed is kept in `verify.log`.
fn verify(tool: &Tool, dirs: &RunDirs) -> Option<bool> {
    let out = fs::File::create(dirs.dir.join("verify.log")).ok()?;
    let err = out.try_clone().ok()?;
    let mut child = Command::new(tool.dir.join(APP)).arg("verify").arg(&dirs.runs).stdin(Stdio::null()).stdout(out).stderr(err).creation_flags(backend::CREATE_NO_WINDOW).spawn().ok()?;
    let began = std::time::Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(st)) => return match st.code() {
                Some(0) => Some(true),
                Some(1) => Some(false),
                _ => None,
            },
            Ok(None) if began.elapsed() < Duration::from_secs(120) => std::thread::sleep(Duration::from_millis(200)),
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return None;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
        assert_eq!(PINS[0].version, "1.1.2");
        assert!(PINS.iter().all(|p| [Some(p.zip_sha256), p.exe_sha256, p.dll_sha256].iter().all(|h| h.is_some_and(|h| h.len() == 64 && h.bytes().all(|b| b.is_ascii_hexdigit())))));
        assert_eq!(url("1.1.2"), "https://github.com/VIrage-bench/VIrage/releases/download/v1.1.2/virage-v1.1.2-headless-win-x64.zip");
        // Every track offered has its file, relative to the DLL's folder and never going up.
        assert!(TRACKS.iter().all(|t| track_file(t).is_some_and(|(f, passes, min)| !f.contains("..") && !Path::new(f).is_absolute() && passes >= 1 && min >= 1)));
        assert_eq!(track_file("elsewhere"), None);
    }

    const FILES: [(&str, &[u8]); 7] = [
        ("VIrage-App.exe", b"verifier"),
        ("mods/VIrage.asi", b"dll"),
        ("mods/VIrage.ini", b"[virage]"),
        ("mods/routes/city_60s.flight", b"route"),
        ("mods/tracks/portwatch-short.toml", b"[track]"),
        ("mods/tracks/virage-reference.toml", b"[track]"),
        ("mods/tracks/zones/downtown.toml", b"[zone]"),
    ];

    /// A package as its own list names it: each file with its SHA-256, as `sha256sum` writes them.
    fn lay(dir: &Path, files: &[(&str, &[u8])]) {
        let mut sums = String::new();
        for (n, b) in files {
            put(&dir.join(n), b);
            sums.push_str(&format!("{}  {n}\n", sha256_hex(b)));
        }
        put(&dir.join(SUMS), sums.as_bytes());
    }

    /// A pin for the package of [`FILES`].
    fn pin() -> Pin {
        let sha = |b: &[u8]| -> &'static str { Box::leak(sha256_hex(b).into_boxed_str()) };
        Pin { version: "1.1.2", zip_sha256: "", exe_sha256: Some(sha(b"verifier")), dll_sha256: Some(sha(b"dll")) }
    }

    #[test]
    fn our_package_only_when_whole_and_as_pinned() {
        let d = scratch("find");
        let pins = [pin()];
        assert_eq!(find_among(&d, &pins), None, "nothing: to download");
        assert_eq!(find_in(&d), None);
        let at = d.join(package("1.1.2"));
        lay(&at, &FILES);
        let t = find_among(&d, &pins).unwrap();
        assert_eq!((t.version.as_str(), t.source.as_str(), t.dir.clone()), ("1.1.2", "ours", at.clone()));
        assert_eq!(find_in(&d), None, "not the programs pinned for real");
        // A track the page offers gone: no longer whole.
        fs::remove_file(at.join("mods/tracks/portwatch-short.toml")).unwrap();
        assert_eq!(find_among(&d, &pins), None);
        lay(&at, &FILES);
        // Its DLL changed after: not used.
        put(&at.join("mods/VIrage.asi"), b"another dll");
        assert_eq!(find_among(&d, &pins), None);
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn an_unpacked_archive_holds_the_files_of_its_list_and_nothing_else() {
        let d = scratch("unpack");
        let p = pin();
        lay(&d, &FILES);
        assert_eq!(check_unpacked(&d, &p), Ok(()));
        put(&d.join("mods").join("extra.dll"), b"x");
        assert!(check_unpacked(&d, &p).is_err(), "a file its list does not name");
        fs::remove_file(d.join("mods").join("extra.dll")).unwrap();
        put(&d.join("mods").join("VIrage.ini"), b"changed");
        assert!(check_unpacked(&d, &p).is_err(), "a file changed");
        lay(&d, &FILES);
        assert!(check_unpacked(&d, &PINS[0]).is_err(), "whole by its own list, but not the programs pinned");
        fs::remove_file(d.join(SUMS)).unwrap();
        assert!(check_unpacked(&d, &p).is_err(), "no list");
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn virage_alone_in_the_mods_folder_of_a_run() {
        let d = scratch("fill");
        let tool = Tool { dir: d.join("pkg"), version: "1.1.2".into(), source: "ours".into() };
        lay(&tool.dir, &FILES);
        let mods = d.join("run").join("mods");
        assert_eq!(mods_fill(&tool, &mods), Ok(mods.join("virage.dll")));
        let mut found = files_under(&mods);
        found.sort();
        assert_eq!(found, ["VIrage.ini", "routes/city_60s.flight", "tracks/portwatch-short.toml", "tracks/virage-reference.toml", "tracks/zones/downtown.toml", "virage.dll"]);
        assert_eq!(fs::read(mods.join("virage.dll")).unwrap(), b"dll");
        // A package without its DLL: said, nothing started.
        fs::remove_file(tool.dir.join("mods/VIrage.asi")).unwrap();
        assert!(mods_fill(&tool, &d.join("other")).unwrap_err().contains("VIrage non copié"));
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
        let dirs = run_dirs(&root, "x", "20270102-120000").unwrap();
        let game = root.join("game").join("game_scarlett_master.exe");
        let s = |x: &Path| x.display().to_string();
        let route = "tracks\\portwatch-short.toml";
        // What every engine is started with: its own command, and what VIrage's DLL is asked.
        let common = |c: &Command, p: &Plan| {
            assert_eq!(c.get_program(), p.exe.as_os_str());
            let a = args(c);
            assert_eq!(&a[..3], &["run".to_string(), s(&game), "--execute".into()]);
            let e = envs(c);
            for (k, v) in [("VIRAGE_AUTO", "1".to_string()), ("VIRAGE_EXIT", "1".into()), ("VIRAGE_ROUTE", route.into()), ("VIRAGE_RUNS", "1".into()), ("VIRAGE_WARMUP_RUNS", "1".into()), ("VIRAGE_SERIES_DIR", s(&dirs.runs)), ("BENCHMARK_RUN_DIR", s(&loaded_dir(p, &dirs)))] {
                assert!(e.contains(&(k.into(), Some(v))), "{k}");
            }
            for pre in &p.prefixes {
                assert!(e.contains(&(format!("{pre}DATA_DIR"), Some(s(&dirs.dir.join("title"))))), "the run's own data folder: no save of the player's");
                assert!(e.contains(&(format!("{pre}CACHE_DIR"), Some(s(&p.cache)))));
            }
            (a[3..].to_vec(), e)
        };
        // Vodka: its mods folder the run's own (VIrage alone), so its mods are on for the run; its shader replacements.
        let p = plan(&root, "vodka", "series-x", Some(3000)).unwrap();
        let (a, e) = common(&command(&p, &dirs, route, true, &game), &p);
        assert_eq!(a, ["--console", "series-x"], "no stream budget for Vodka");
        assert!(e.contains(&("LARP_MODS_DIR".into(), Some(s(&dirs.mods)))) && !e.iter().any(|(k, _)| k == "LARP_NO_MODS"));
        assert!(e.contains(&("LARP_SHADER_REPLACE".into(), Some(s(&root.join("vodka\\bin\\shader-replace"))))) && e.contains(&("LARP_FRAME_GENERATION".into(), Some("off".into()))));
        assert!(e.contains(&("LARP_GAME_DIR".into(), Some(s(&root.join("game"))))));
        assert!(loads(&p) && tool_fits("1.1.2", p.needs));
        // VIctory Bogdy: its own prefix and Victory's, its mods folder named the same way.
        let p = plan(&root, "bogdy", "series-x", None).unwrap();
        let (a, e) = common(&command(&p, &dirs, route, true, &game), &p);
        assert_eq!(a, ["--console", "series-x"]);
        assert!(e.contains(&("BOGDY_MODS_DIR".into(), Some(s(&dirs.mods)))) && !e.iter().any(|(k, _)| k == "BOGDY_NO_MODS"));
        assert!(e.contains(&("BOGDY_FSR_PATH".into(), Some(s(&root.join("bogdy\\bin\\fsr"))))) && e.contains(&("BOGDY_GAME_DIR".into(), Some(s(&root.join("game"))))));
        assert_eq!(p.exe, root.join("bogdy\\bin\\victory-amd.exe"));
        // Mandy: the DLL named to the engine, which loads it itself; its own mods and Lua stay off.
        let p = plan(&root, "mandy", "series-x", None).unwrap();
        let (a, e) = common(&command(&p, &dirs, route, true, &game), &p);
        assert_eq!(a, ["--console", "series-x"]);
        for (k, v) in [("LEONIDA_LUA", "0".to_string()), ("LEONIDA_NO_MODS", "1".into()), ("LEONIDA_FRAME_GENERATION", "off".into()), ("LEONIDA_BENCHMARK_DLL", s(&dirs.mods.join("virage.dll"))), ("BENCHMARK_RUN_DIR", s(&dirs.mods))] {
            assert!(e.contains(&(k.into(), Some(v))), "{k}");
        }
        assert_eq!((p.cache.clone(), p.confidence), (root.join("mandy\\cache"), "mandy"));
        // Larp: the console and the stream budget as arguments; no way named to load a DLL from a folder apart.
        let p = plan(&root, "larp", "series-s", Some(3000)).unwrap();
        let (a, e) = common(&command(&p, &dirs, route, true, &game), &p);
        assert_eq!(a, ["--console", "series-s", "--stream-budget", "3000"]);
        assert!(e.contains(&("LARP_NO_MODS".into(), Some("1".into()))) && !loads(&p));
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

    /// One run document as VIrage 1.x writes it (`run.v1`), cut to what is read here.
    fn doc(valid: bool, frames: u64, secs: f64, low1: f64, note: &str) -> Value {
        json!({"schema": "run.v1", "is_warmup_run": false, "valid": valid, "invalid_reason": if valid { Value::Null } else { json!("engine_stall") },
            "frames": frames, "duration_s": secs, "avg_fps": frames as f64 / secs, "p50_ms": 13.1, "p95_ms": 17.456, "p99_ms": 21.0, "low_1pct_avg_fps": low1, "low_0_1pct_avg_fps": low1 - 6.0,
            "route": {"name": "city_60s", "sha256": "ab".repeat(32)}, "system": {"gpus": [{"name": "AMD Radeon RX 7800 XT"}]}, "notes": [note]})
    }

    fn ended(code: i32, docs: &[(String, Value)], loaded: bool, verified: Option<bool>, passes: u32) -> Record {
        finish(Record::default(), docs, Some(code), loaded, verified, passes, false)
    }

    #[test]
    fn a_run_is_complete_only_when_virage_and_its_verifier_say_so() {
        let one = vec![(String::new(), doc(true, 4200, 60.0, 55.0, "route flown"))];
        let r = ended(0, &one, true, Some(true), 1);
        assert_eq!((r.status.as_str(), r.failure.as_deref(), r.code), ("complete", None, Some(0)));
        assert_eq!((r.fps, r.low1, r.low01, r.p50, r.p95, r.p99, r.samples, r.seconds), (Some(70.0), Some(55.0), Some(49.0), Some(13.1), Some(17.46), Some(21.0), Some(4200), Some(60)));
        assert_eq!((r.track_sha256.as_deref(), r.card.as_deref()), (Some("ab".repeat(32).as_str()), Some("AMD Radeon RX 7800 XT")), "a lone route: its own fingerprint");
        assert_eq!(r.passes, [PassRec { index: 1, part: String::new(), name: "city_60s".into(), status: "complete".into(), fps: Some(70.0), p95: Some(17.46), p99: Some(21.0), low1: Some(55.0), low01: Some(49.0) }]);
        // Its verifier rejects a document, or could not be asked: not shown as a result.
        assert_eq!(ended(0, &one, true, Some(false), 1).failure.as_deref(), Some("verify"));
        assert_eq!(ended(0, &one, true, None, 1).failure.as_deref(), Some("tooling"));
        // The DLL never got in the game: whatever the engine's end.
        assert_eq!(ended(0, &[], false, Some(false), 1).failure.as_deref(), Some("hook_not_loaded"));
        // VIrage's own codes: a run it calls invalid (its reason kept), a set-up it refused.
        let bad = vec![(String::new(), doc(false, 900, 15.0, 20.0, ""))];
        let r = ended(21, &bad, true, Some(false), 1);
        assert_eq!((r.status.as_str(), r.failure.as_deref(), r.reason.as_deref(), r.passes[0].status.as_str()), ("failed", Some("run_invalid"), Some("engine_stall"), "invalid"));
        assert_eq!(ended(22, &[], true, Some(false), 1).failure.as_deref(), Some("setup_failed"));
        // The game ended well with a pass missing of the track's: not a result.
        assert_eq!(ended(0, &one, true, Some(true), 7).failure.as_deref(), Some("frame_data"));
        assert_eq!(finish(Record::default(), &one, None, true, Some(false), 1, true).status, "stopped");
        assert_eq!((exit_name(Some(0)), exit_name(Some(21)), exit_name(Some(22)), exit_name(Some(-1073741819)), exit_name(None)), ("complete", "run_invalid", "setup_failed", "game_exited", "stopped"));
    }

    #[test]
    fn the_passes_of_a_track_read_each_from_its_folder() {
        let sha = "cd".repeat(32);
        let note = |i: u32| format!("pass {i}/2 of track virage-reference (track_sha256 {sha})");
        let docs = vec![
            ("pass_01_downtown".to_string(), doc(true, 3000, 50.0, 48.0, &note(1))),
            ("pass_02_fast-drive".to_string(), doc(true, 2000, 50.0, 31.5, &note(2))),
            ("pass_00_prewarm".to_string(), json!({"is_warmup_run": true, "valid": true, "frames": 999, "duration_s": 9.0})),
        ];
        let r = ended(0, &docs, true, Some(true), 2);
        assert_eq!((r.status.as_str(), r.passes.len()), ("complete", 2), "the warm-up run is no pass");
        assert_eq!((r.passes[0].part.as_str(), r.passes[1].part.as_str(), r.passes[1].index), ("downtown", "fast-drive", 2));
        assert_eq!((r.fps, r.fps_passes, r.low1, r.low01, r.samples, r.seconds), (Some(50.0), Some(50.0), Some(31.5), Some(25.5), Some(5000), Some(100)), "all frames over all the time; the worst pass's lows");
        assert_eq!((r.p50, r.p95, r.p99), (None, None, None), "no percentile made up across passes");
        assert_eq!(r.track_sha256.as_deref(), Some(sha.as_str()), "the track's fingerprint, from the notes");
        // One of its passes invalid: the run is not complete, whatever the code.
        let mut docs = docs;
        docs[1].1 = doc(false, 100, 5.0, 10.0, &note(2));
        assert_eq!(ended(0, &docs, true, Some(true), 2).failure.as_deref(), Some("frame_data"));
        // The notes say how many passes the track holds: one missing is seen even when fewer were expected here.
        docs.truncate(1);
        assert_eq!(ended(0, &docs, true, Some(true), 1).failure.as_deref(), Some("frame_data"));
    }

    #[test]
    fn the_documents_of_a_series_found_as_virage_writes_them() {
        let d = scratch("series");
        assert!(series_docs(&d).is_empty());
        put(&d.join("run_01.json"), b"{}");
        put(&d.join("run_01.csv"), b"x");
        put(&d.join("series_summary.json"), b"{}");
        put(&d.join("pass_02_coast").join("run_01.json"), b"{}");
        put(&d.join("pass_01_city").join("run_01.json"), b"{}");
        put(&d.join("metrics").join("load.jsonl"), b"x");
        let found: Vec<String> = series_docs(&d).iter().map(|p| p.strip_prefix(&d).unwrap().to_string_lossy().replace('\\', "/")).collect();
        assert_eq!(found, ["pass_01_city/run_01.json", "pass_02_coast/run_01.json", "run_01.json"]);
        // The page is told the pass after those written, never past the track's last.
        assert_eq!(step(0, 7), json!({"kind": "pass", "pass": 1, "of": 7, "what": "phase", "name": "flight"}));
        assert_eq!((step(3, 7)["pass"].as_u64(), step(7, 7)["pass"].as_u64(), step(1, 1)["pass"].as_u64()), (Some(4), Some(7), Some(1)));
        assert_eq!(measured_pass(&step(3, 7)), Some(4));
        // What VIrage warns of, read from its summary; none when it says the series is clean.
        assert!(warnings(&d).is_empty());
        put(&d.join("series_summary.json"), br#"{"comparability":{"cold_start_runs":[1],"elevated_runs":[],"settings":"SETTINGS UNKNOWN"}}"#);
        put(&d.join("pass_01_city").join("series_summary.json"), br#"{"comparability":{"cold_start_runs":[],"elevated_runs":[1],"settings":"SINGLE RUN (nothing to compare)"}}"#);
        let mut w = warnings(&d);
        w.sort();
        assert_eq!(w, ["background", "cold", "settings"]);
        assert!(warms_up("portwatch-short") && warms_up("city_60s") && !warms_up("virage-reference"));
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn a_card_lost_named_and_a_window_closed_by_the_player_stopped() {
        // Larp on his PC: 0x887A0005, the card removed.
        let r = read_end(ended(0x887A0005u32 as i32, &[], true, Some(false), 1), "");
        assert_eq!((r.status.as_str(), r.failure.as_deref(), r.closed), ("failed", Some("gpu_lost"), false));
        assert!(gpu_lost(None, Some("Victory exited during flyover (2289696774)"), ""), "hung, from the reason alone");
        assert!(gpu_lost(None, None, "larp: host GPU failure: host GPU device removed after 6 submissions"));
        assert!(!gpu_lost(Some(1), None, "title: suspending (window closed)"));
        // Vodka, Bogdy, Mandy on his PC: the window closed, exit code 0, no pass written: stopped by him, not a failure.
        for log in ["INFO larp_hle::modules::lifecycle: title: suspending (window closed) routines=2", "INFO leonida_hle::modules::lifecycle: title: constraining then suspending (window closed)"] {
            let r = read_end(ended(0, &[], true, Some(false), 1), log);
            assert_eq!((r.status.as_str(), r.closed), ("stopped", true), "{log}");
            assert!(!goes_on(&r), "the queue stops with it");
        }
        // The game left by itself without its window closed: still a failure.
        assert_eq!(read_end(ended(0, &[], true, Some(false), 1), "nothing said").status, "failed");
        assert_eq!(read_end(ended(3, &[], true, Some(false), 1), "nothing said").failure.as_deref(), Some("game_exited"));
        // A run that ended well is left as it is.
        let ok = Record { status: "complete".into(), ..Default::default() };
        assert_eq!(read_end(ok, "title: suspending (window closed)").status, "complete");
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
        let tool = Tool { dir: root.join("t"), version: "1.1.2".into(), source: "ours".into() };
        let stop = AtomicBool::new(false);
        let r = run(&root, &tool, "vodka", "nowhere", "series-x", None, RunOpts::default(), |_| panic!("started"), |_| {}, &stop);
        assert_eq!((r.status.as_str(), r.failure.as_deref(), r.reason.as_deref()), ("failed", Some("launcher"), Some("Parcours VIrage inconnu.")));
        engines(&root);
        // Larp names no way to load a DLL from a folder apart: refused before its folder is made.
        let r = run(&root, &tool, "larp", "portwatch-short", "series-x", None, RunOpts::default(), |_| panic!("started"), |_| {}, &stop);
        assert!(r.reason.unwrap().contains("ne sait pas charger VIrage"));
        assert!(!root.join("logs\\launcher\\virage\\larp").exists());
        // A package without its files: said before the engine starts.
        let r = run(&root, &tool, "vodka", "portwatch-short", "series-x", None, RunOpts::default(), |_| panic!("started"), |_| {}, &stop);
        assert!(r.reason.unwrap().contains("VIrage non copié"));
        let _ = fs::remove_dir_all(&root);
    }

}
