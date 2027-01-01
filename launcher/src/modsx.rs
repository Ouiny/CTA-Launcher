//! The Mods page's side of the launcher: one view of the mods of the four engines, one switch per
//! mod, a run without any mod, the achievements' rule and the record of what the launcher installed.
//!
//! Where a mod is loaded from, per engine (game folder relative):
//! - the engine's own mods folders (`mods`): Larp `larp\mods`; Vodka `vodka\mods` (`LARP_MODS_DIR`)
//!   and `vodka\bin\mods`; VIctory Bogdy `bogdy\bin\mods`; Mandy `mandy\bin\mods`, `mandy\mods` and
//!   `%LOCALAPPDATA%\leonida\mods` (read only: not ours to change);
//! - VISE's folders beside the engine (`plugins`: `<engine>\bin\plugins\*.asi|*.dll`, `scripts`:
//!   `<engine>\bin\scripts\*.luau`; nothing else of those folders, which also hold engines' own scripts);
//! - a proxy beside the engine (`proxy`: `<engine>\bin\xinput1_4.dll` or `winmm.dll`), only when its
//!   content says it is a mods loader or a mod (never by its name alone: MFG Unlocker and Windows' own
//!   files go by the same names).
//! A file is turned off as `<name>.off` (the engine's loaders take `.dll`, `.asi` and `.luau` only;
//! VISE's own contract for its proxy is `xinput1_4.dll.off`) and put aside for one run as
//! `<name>.cta-aside`. Our own achievements file (`cta-succes.asi`) is never one of the player's mods.
//!
//! Messages (JSON), page → launcher:
//! - `{"cmd": "modsx"}` → `modsx_list`
//! - `{"cmd": "modsx_set", "id": "<mod id>", "on": true|false}` → `modsx_done`, then `modsx_list`
//! - `{"cmd": "launch", ..., "mods": "off"}`: that run only, without any mod (see [`aside`], [`run_env`]).
//!
//! Launcher → page:
//! ```text
//! {"type": "modsx_list", "running": bool,
//!  "mods": [{
//!     "id": "kerosene" | "file:<name lower-case>" | ...,   // catalogue id, loader id, or the file's name
//!     "name": "Kerosene",                                    // catalogue name, else the file's name
//!     "kind": "menu" | "experience" | "loader" | "unknown",
//!     "known": bool,                // in the launcher's table (verified catalogue values)
//!     "switchable": bool,           // false for loaders (they follow the mods) and files not ours to change
//!     "state": "on" | "off" | "mixed",
//!     "version": "v0.3.3" | null,   // from the launcher's record, when it installed it
//!     "keys": ["F4", "RB+left"],
//!     "engines": {"larp": {"on": bool, "by": "larp|vodka|bogdy|mandy|vicehook|vise|windows",
//!                          "needs": ["vicehook"|"vise"], "missing": ["vise"],
//!                          "files": [{"path": "larp\\mods\\Kerosene.asi", "size": 4617728, "on": bool,
//!                                     "place": "mods|plugins|scripts|proxy", "by": "...",
//!                                     "fixed": bool, "recorded": bool, "aside": bool}]}},
//!     "conflicts": [<conflict>]    // the ones naming this mod
//!  }],
//!  "conflicts": [{"kind": "key" | "engine_key" | "proxy" | "file", "engine": "vodka",
//!                 "ids": ["kerosene", "palmline"], "key": "RB+left" | null, "file": "xinput1_4.dll" | null}],
//!  "achievements": {"larp": {"on": bool, "code": "none|experience|own_menu|menu|unknown",
//!                            "reason": "<French sentence>", "by": ["kerosene"],
//!                            "without": {"on": bool, "code": "engine_keeps|our_file_off"}}}}
//!
//! {"type": "modsx_done", "report": {"id": "kerosene", "on": false,
//!   "renamed": [{"from": "larp\\mods\\Kerosene.asi", "to": "larp\\mods\\Kerosene.asi.off"}],
//!   "failed": [{"path": "...", "error": "..."}],
//!   "kept": [{"path": "vodka\\bin\\mods\\ViceHook.dll", "why": "homestead"}]},   // a shared loader kept for that mod
//!  "error": "Ferme le jeu avant de changer les mods." | "Mod inconnu" | null}
//! ```
//! `achievements.*.on` says what the mods as they are allow; whether the player asked for achievements
//! at all is the page's own setting. `without` is what "Lancer sans les mods" gives on that engine.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::backend::Settings;

pub const ENGINES: [&str; 5] = ["larp", "vodka", "bogdy", "mandy", "enginehook"];
/// A mod's file turned off.
pub(crate) const OFF: &str = ".off";
/// What a loader or a mod is refused with when the other loader is the one in use on that engine.
pub const ONE_LOADER: &str = "Kerosene et VISE ne vont pas ensemble sur un même moteur : coupe l'autre d'abord.";
/// A proxy put aside for one run.
const ASIDE: &str = ".cta-aside";
/// The names a proxy goes by beside an engine's program: Windows loads them with it.
pub const PROXIES: [&str; 2] = ["xinput1_4.dll", "winmm.dll"];
/// The owners a proxy turned off may carry in its name (`xinput1_4.dll.vise.off`), when `.off` is
/// already the other one's.
const OWNERS: [&str; 5] = ["vise", "vicehook", "vicky-love", "mandy-love", "love-swap"];
/// The settings' word for a run without any mod: put in the run's settings only, never saved.
pub const RUN_KEY: &str = "mods_run";

/// OPEN QUESTION for the owner: VIctory Bogdy's own menu (BogdyMenu) keeps the achievements, as he chose
/// on 2026-12-21, though the new rule says a menu turns them off. `false` applies the rule to it.
pub const BOGDY_MENU_KEEPS: bool = true;
/// OPEN QUESTION for the owner: Palmline on Mandy keeps the achievements (its launcher offers it; his
/// choice of 2026-12-21), though the new rule says a menu turns them off. `false` applies the rule to it.
pub const MANDY_PALMLINE_KEEPS: bool = true;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Menu,
    Experience,
    Loader,
    Unknown,
}

impl Kind {
    pub fn word(self) -> &'static str {
        match self {
            Kind::Menu => "menu",
            Kind::Experience => "experience",
            Kind::Loader => "loader",
            Kind::Unknown => "unknown",
        }
    }
}

/// A mod the launcher knows, from the research of 2026-12-21 (`catalogue.json`): only values the
/// sources wrote. `files` are the names the engines load it by (lower case), `needs` the loaders it
/// cannot go without, `keys` its keys as the catalogue gives them.
struct Known {
    id: &'static str,
    name: &'static str,
    kind: Kind,
    files: &'static [&'static str],
    needs: &'static [&'static str],
    keys: &'static [&'static str],
}

const KNOWN: &[Known] = &[
    Known { id: "kerosene", name: "Kerosene", kind: Kind::Menu, files: &["kerosene.asi"], needs: &["vicehook"], keys: &["F4", "RB+left"] },
    Known { id: "palmline", name: "Palmline", kind: Kind::Menu, files: &["palmline.dll"], needs: &[], keys: &["F8", "RB+left"] },
    Known { id: "spotify-radio", name: "GTA VI Spotify Radio", kind: Kind::Experience, files: &["vi_radio.asi"], needs: &[], keys: &[] },
    Known { id: "modmee", name: "Modmee Character Editor", kind: Kind::Experience, files: &["modmee.asi"], needs: &["vise"], keys: &["F5", "Insert"] },
    Known { id: "no-honor", name: "No Honor", kind: Kind::Experience, files: &["no_honor.luau"], needs: &["vise"], keys: &[] },
    Known { id: "vicky-love", name: "Vicky Love", kind: Kind::Experience, files: &["vicky-love.asi"], needs: &[], keys: &["="] },
    Known { id: "mandy-love", name: "Mandy Love", kind: Kind::Experience, files: &["mandy-love.asi"], needs: &[], keys: &["="] },
    // A `winmm.dll` of the two above whose exact file is not one of the published ones: which of them is not told.
    Known { id: "love-swap", name: "Vicky Love / Mandy Love", kind: Kind::Experience, files: &[], needs: &[], keys: &["="] },
    Known { id: "drivehud", name: "Evail's DriveHUD", kind: Kind::Experience, files: &["drivehud.dll"], needs: &[], keys: &["F3", "1"] },
    Known { id: "homestead", name: "Homestead", kind: Kind::Experience, files: &["homestead.dll"], needs: &[], keys: &["H"] },
    // The mod of the sessions (`online`), with the trainer's own menu in the game: a menu by the rule. F7 until the player changes it.
    Known { id: "menyoo-online", name: "Menyoo Online", kind: Kind::Menu, files: &["menyoodx12.dll"], needs: &[], keys: &["F7"] },
    // VISE's bundled trainer: a menu by the rule.
    Known { id: "vise-menu", name: "VISE Menu", kind: Kind::Menu, files: &["vise-menu.asi"], needs: &["vise"], keys: &["Insert", "F4", "RB+left"] },
    // Our own test menu (`trainer`): a menu by the rule. F12 until the player changes it.
    Known { id: "cta-trainer", name: "Menu de test CTA", kind: Kind::Menu, files: &["cta-trainer.asi"], needs: &[], keys: &["F12", "L3+R3"] },
    // VIctory Bogdy's own menu, in its package.
    Known { id: "bogdymenu", name: "BogdyMenu", kind: Kind::Menu, files: &["bogdymenu.asi"], needs: &["vicehook"], keys: &["F4", "Insert"] },
    Known { id: "vicehook", name: "ViceHook", kind: Kind::Loader, files: &["vicehook.dll"], needs: &[], keys: &[] },
    Known { id: "vise", name: "VISE", kind: Kind::Loader, files: &["vise-luau.asi", "vise-mnk.asi", "vise-textures.asi", "vise-vfs.asi"], needs: &[], keys: &[] },
];

/// The engines' own keys a mod's may fall on (research of 2026-12-21).
const ENGINE_KEYS: &[(&str, &[&str])] = &[("larp", &["F8", "F5"]), ("vodka", &["F8", "F5"]), ("mandy", &["F1", "F3", "F4", "1"]),
    ("enginehook", &["F6", "F7", "F8", "F9", "F10", "F11", "[", "]"])];

/// The exact `winmm.dll` files of Vicky Love and Mandy Love as their repositories hold them (size and
/// git blob SHA-1: no SHA-256 is published).
const LOVE_BLOBS: [(&str, u64, &str); 2] = [
    ("vicky-love", 418_816, "5583f778865e522696513a244e693865cfa81a78"),
    ("mandy-love", 418_304, "14701381ec7029b91a2b393afe35e3303cf6d8dd"),
];

fn known(id: &str) -> Option<&'static Known> {
    KNOWN.iter().find(|k| k.id == id)
}

fn known_by_file(name: &str) -> Option<&'static Known> {
    let lower = name.to_ascii_lowercase();
    KNOWN.iter().find(|k| k.files.contains(&lower.as_str()))
}

// --- What a proxy is ---

fn holds(b: &[u8], mark: &str) -> bool {
    let wide: Vec<u8> = mark.encode_utf16().flat_map(|c| c.to_le_bytes()).collect();
    [mark.as_bytes(), &wide[..]].iter().any(|m| b.windows(m.len()).any(|w| w == *m))
}

/// What a proxy file is, by its content: `vise` (its core's name, seen in the file of VISE 0.9.7),
/// `vicehook` (ViceHook's loader: its name, seen in two-byte letters in the real file), `vicky-love` /
/// `mandy-love` (the exact published file), `love-swap` (their ini's name, not seen in a real file yet).
/// `None` for anything else: a file of that name that is no mod is never touched.
pub fn loader_of(b: &[u8]) -> Option<&'static str> {
    let len = b.len() as u64;
    if let Some((id, _, _)) = LOVE_BLOBS.iter().find(|(_, size, sha)| *size == len && git_blob_sha1(b) == *sha) {
        return Some(id);
    }
    if holds(b, "vise_core") {
        Some("vise")
    } else if holds(b, "ViceHook") {
        Some("vicehook")
    } else if holds(b, "protagonist-swap") {
        Some("love-swap")
    } else {
        None
    }
}

/// The SHA-1 git gives a file's content (`blob <size>\0` then the bytes), in lower-case hexadecimal.
pub(crate) fn git_blob_sha1(b: &[u8]) -> String {
    let mut data = format!("blob {}\0", b.len()).into_bytes();
    data.extend_from_slice(b);
    sha1_hex(&data)
}

fn sha1_hex(data: &[u8]) -> String {
    let mut h: [u32; 5] = [0x6745_2301, 0xEFCD_AB89, 0x98BA_DCFE, 0x1032_5476, 0xC3D2_E1F0];
    let mut msg = data.to_vec();
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&((data.len() as u64).wrapping_mul(8)).to_be_bytes());
    for chunk in msg.chunks(64) {
        let mut w = [0u32; 80];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([chunk[4 * i], chunk[4 * i + 1], chunk[4 * i + 2], chunk[4 * i + 3]]);
        }
        for i in 16..80 {
            w[i] = (w[i - 3] ^ w[i - 8] ^ w[i - 14] ^ w[i - 16]).rotate_left(1);
        }
        let [mut a, mut b, mut c, mut d, mut e] = h;
        for (i, wi) in w.iter().enumerate() {
            let (f, k) = match i {
                0..=19 => ((b & c) | (!b & d), 0x5A82_7999),
                20..=39 => (b ^ c ^ d, 0x6ED9_EBA1),
                40..=59 => ((b & c) | (b & d) | (c & d), 0x8F1B_BCDC),
                _ => (b ^ c ^ d, 0xCA62_C1D6),
            };
            let t = a.rotate_left(5).wrapping_add(f).wrapping_add(e).wrapping_add(k).wrapping_add(*wi);
            (e, d, c, b, a) = (d, c, b.rotate_left(30), a, t);
        }
        for (x, y) in h.iter_mut().zip([a, b, c, d, e]) {
            *x = x.wrapping_add(y);
        }
    }
    h.iter().map(|x| format!("{x:08x}")).collect()
}

// --- Where mods are ---

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Place {
    Mods,
    Plugins,
    Scripts,
    Proxy,
    /// EngineHook's own mods: a folder or a zip each, game data only, in its data folder.
    Data,
}

impl Place {
    fn word(self) -> &'static str {
        match self {
            Place::Mods => "mods",
            Place::Plugins => "plugins",
            Place::Scripts => "scripts",
            Place::Proxy => "proxy",
            Place::Data => "data",
        }
    }
}

struct Dir {
    path: PathBuf,
    place: Place,
    fixed: bool,
}

/// The folder of an engine's program.
pub fn bin(root: &Path, engine: &str) -> PathBuf {
    root.join(engine).join("bin")
}

fn local_leonida() -> Option<PathBuf> {
    std::env::var_os("LOCALAPPDATA").map(|l| PathBuf::from(l).join("leonida").join("mods"))
}

/// Every folder an engine loads mods from, whether the engine is installed or not.
fn dirs(root: &Path, engine: &str, local: Option<&Path>) -> Vec<Dir> {
    let d = |path: PathBuf, place: Place| Dir { path, place, fixed: false };
    let b = bin(root, engine);
    let mut out = match engine {
        "larp" => vec![d(root.join("larp").join("mods"), Place::Mods)],
        "vodka" => vec![d(root.join("vodka").join("mods"), Place::Mods), d(b.join("mods"), Place::Mods)],
        "bogdy" => vec![d(b.join("mods"), Place::Mods)],
        "mandy" => vec![d(b.join("mods"), Place::Mods), d(root.join("mandy").join("mods"), Place::Mods)],
        // EngineHook: the programs loose in `mods` beside it (its data folder's mods are data only, never programs).
        "enginehook" => vec![d(b.join("mods"), Place::Mods)],
        _ => return Vec::new(),
    };
    if engine == "mandy" {
        if let Some(l) = local {
            out.push(Dir { path: l.to_path_buf(), place: Place::Mods, fixed: true });
        }
    }
    if engine == "enginehook" {
        out.push(d(crate::enginehook::mods_dir(root), Place::Data));
    }
    out.push(d(b.join("plugins"), Place::Plugins));
    out.push(d(b.join("scripts"), Place::Scripts));
    out.push(d(b, Place::Proxy));
    out
}

/// One file of a mod as found.
#[derive(Clone, Debug)]
struct Found {
    engine: &'static str,
    dir: PathBuf,
    place: Place,
    fixed: bool,
    /// The name the engine loads it by.
    name: String,
    /// The name it has now (`name`, `name.off` or `name.cta-aside`).
    file: String,
    on: bool,
    aside: bool,
    size: u64,
    /// For a proxy: what its content says it is.
    owner: Option<&'static str>,
}

impl Found {
    fn path(&self) -> PathBuf {
        self.dir.join(&self.file)
    }
}

/// The name a file is loaded by and whether it is on, if it is a file the place loads (or one turned off).
fn loaded_name(file: &str, place: Place) -> Option<(&str, bool)> {
    let (name, on) = match file.strip_suffix(OFF) {
        Some(n) => (n, false),
        None => (file, true),
    };
    let lower = name.to_ascii_lowercase();
    let ok = match place {
        Place::Mods | Place::Plugins => lower.ends_with(".dll") || lower.ends_with(".asi"),
        Place::Scripts => lower.ends_with(".luau"),
        Place::Proxy | Place::Data => false,
    };
    ok.then_some((name, on))
}

fn found_in(engine: &'static str, dir: &Dir) -> Vec<Found> {
    let mut out = Vec::new();
    if dir.place == Place::Proxy {
        for name in PROXIES {
            let mut names = vec![(name.to_string(), true, false), (format!("{name}{OFF}"), false, false), (format!("{name}{ASIDE}"), true, true)];
            names.extend(OWNERS.iter().map(|o| (format!("{name}.{o}{OFF}"), false, false)));
            for (file, on, aside) in names {
                let p = dir.path.join(&file);
                let Ok(b) = fs::read(&p) else { continue };
                if let Some(owner) = loader_of(&b) {
                    out.push(Found { engine, dir: dir.path.clone(), place: Place::Proxy, fixed: dir.fixed, name: name.to_string(), file, on, aside, size: b.len() as u64, owner: Some(owner) });
                }
            }
        }
        return out;
    }
    if dir.place == Place::Data {
        return data_found(engine, dir);
    }
    for e in fs::read_dir(&dir.path).into_iter().flatten().flatten() {
        let Ok(meta) = e.metadata() else { continue };
        if !meta.is_file() {
            continue;
        }
        let file = e.file_name().to_string_lossy().into_owned();
        let Some((name, on)) = loaded_name(&file, dir.place) else { continue };
        // Our own achievements file is no mod of the player's: neither listed nor counted.
        if name.eq_ignore_ascii_case(crate::succes::NAME) {
            continue;
        }
        // VIctory Bogdy's package brings its own ViceHook: never turned off by the launcher.
        let fixed = dir.fixed || (engine == "bogdy" && name.eq_ignore_ascii_case("vicehook.dll"));
        out.push(Found { engine, dir: dir.path.clone(), place: dir.place, fixed, name: name.to_string(), file, on, aside: false, size: meta.len(), owner: None });
    }
    out.sort_by_key(|f| f.file.to_lowercase());
    out
}

// --- EngineHook's own mods (its `docs/modding.md` and `crates/enginehook-mods`, read 2027-01-01) ---

/// What their ids begin with in the launcher's list.
pub const DATA: &str = "data:";
/// Its list of the mods' order and switches, in its mods folder.
const ORDER: &str = "load_order.json";
const ORDER_UNREADABLE: &str = "load_order.json illisible : rien n'a été changé.";
/// What it adds to a folder's or a zip's name to leave it out.
const PARKED: &str = ".disabled";
/// A zip is opened to read its `mod.json` up to this size; past it, it is named after its file.
const MOST_ZIP_READ: u64 = 64 << 20;

/// A name without its `.disabled` and `.zip` endings, as the engine takes them off.
fn data_stem(name: &str) -> &str {
    let lower = name.to_ascii_lowercase();
    for ending in [PARKED, ".zip"] {
        if lower.ends_with(ending) {
            return data_stem(&name[..name.len() - ending.len()]);
        }
    }
    name
}

/// The engine's id for a name: lower case, letters, digits, `.`, `_` and `-` kept, the rest one `-`, none at the ends.
fn data_norm(name: &str) -> String {
    let mut id = String::new();
    for c in name.trim().chars().map(|c| c.to_ascii_lowercase()) {
        let c = if c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, '.' | '_' | '-') { c } else { '-' };
        if !(c == '-' && id.ends_with('-')) {
            id.push(c);
        }
    }
    let id = id.trim_matches('-');
    if id.is_empty() { "mod".into() } else { id.into() }
}

/// A mod's `mod.json`: at the top of its folder or one folder down; in a zip, the one nearest the top.
fn data_manifest(at: &Path) -> Option<Value> {
    let named = |p: &Path| p.file_name().is_some_and(|n| n.to_string_lossy().eq_ignore_ascii_case("mod.json"));
    let text = if at.is_dir() {
        let inside = |d: &Path| fs::read_dir(d).into_iter().flatten().flatten().map(|e| e.path()).collect::<Vec<_>>();
        let top = inside(at);
        let file = top.iter().find(|p| p.is_file() && named(p)).cloned()
            .or_else(|| top.iter().filter(|p| p.is_dir()).flat_map(|d| inside(d)).find(|p| p.is_file() && named(p)))?;
        fs::read(file).ok()?
    } else {
        if fs::metadata(at).ok()?.len() > MOST_ZIP_READ {
            return None;
        }
        let z = fs::read(at).ok()?;
        let all = crate::modsreco::zip_entries(&z).ok()?;
        let e = all.iter().filter(|e| named(Path::new(&e.name))).min_by_key(|e| e.name.matches('/').count())?;
        crate::modsreco::zip_unpack(&z, e).ok()?
    };
    serde_json::from_slice::<Value>(text.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(&text)).ok().filter(Value::is_object)
}

/// The id the engine gives a mod: its `mod.json`'s, else its folder's or zip's name.
fn data_id(at: &Path) -> String {
    let file = at.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    match data_manifest(at).as_ref().and_then(|m| m["id"].as_str()) {
        Some(id) => data_norm(id),
        None => data_norm(data_stem(&file)),
    }
}

/// What its list says of each mod: on, off, or nothing (a plain name leaves the mod as it is). `None`: a list that cannot be read.
fn order_read(dir: &Path) -> Option<(Vec<Value>, BTreeMap<String, bool>)> {
    let Ok(raw) = fs::read(dir.join(ORDER)) else { return Some((Vec::new(), BTreeMap::new())) };
    let v: Value = serde_json::from_slice(raw.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(&raw)).ok()?;
    let order = v.get("order").and_then(Value::as_array).cloned().unwrap_or_default();
    let mut said = BTreeMap::new();
    for item in &order {
        if let (Some(id), Some(on)) = (item["id"].as_str(), item["enabled"].as_bool()) {
            said.entry(data_norm(id)).or_insert(on);
        }
    }
    Some((order, said))
}

/// Turns a mod on or off as the engine's own window does: its line of the list says so, which wins over the
/// folder's name and the mod's own word. The other lines stay as they are; a list that cannot be read is left alone.
fn order_set(dir: &Path, id: &str, on: bool) -> Result<(), String> {
    let (mut order, _) = order_read(dir).ok_or(ORDER_UNREADABLE)?;
    let line = json!({"id": id, "enabled": on});
    let is = |item: &Value| item.as_str().or_else(|| item["id"].as_str()).is_some_and(|i| data_norm(i) == id);
    match order.iter_mut().find(|i| is(i)) {
        Some(item) => *item = line,
        None => order.push(line),
    }
    let text = serde_json::to_string_pretty(&json!({"schema": "openrage-load-order/1", "order": order})).map_err(|e| e.to_string())?;
    let (to, tmp) = (dir.join(ORDER), dir.join(format!("{ORDER}.cta-new")));
    fs::write(&tmp, text).and_then(|()| fs::rename(&tmp, &to)).map_err(|e| format!("Mod non changé : {e}"))
}

fn folder_size(d: &Path, left: &mut u32) -> u64 {
    let mut n = 0;
    for e in fs::read_dir(d).into_iter().flatten().flatten() {
        if *left == 0 {
            break;
        }
        *left -= 1;
        let Ok(t) = e.file_type() else { continue };
        n += if t.is_dir() { folder_size(&e.path(), left) } else if t.is_file() { e.metadata().map_or(0, |m| m.len()) } else { 0 };
    }
    n
}

/// Its mods as it finds them: every folder and zip at the top of its mods folder, but the names beginning
/// with a dot, the links and `VISE`. On: what its list says, else neither `.disabled` nor off by its own `mod.json`.
fn data_found(engine: &'static str, dir: &Dir) -> Vec<Found> {
    let said = order_read(&dir.path).map(|(_, s)| s).unwrap_or_default();
    let mut out = Vec::new();
    for e in fs::read_dir(&dir.path).into_iter().flatten().flatten() {
        let (Ok(t), file) = (e.file_type(), e.file_name().to_string_lossy().into_owned()) else { continue };
        let lower = file.to_ascii_lowercase();
        if t.is_symlink() || file.starts_with('.') || lower == "vise" || !(t.is_dir() || lower.ends_with(".zip") || lower.ends_with(".zip.disabled")) {
            continue;
        }
        let at = e.path();
        let m = data_manifest(&at);
        let id = m.as_ref().and_then(|m| m["id"].as_str()).map_or_else(|| data_norm(data_stem(&file)), data_norm);
        let own = !lower.ends_with(PARKED) && m.as_ref().and_then(|m| m["enabled"].as_bool()).unwrap_or(true);
        let name = m.as_ref().and_then(|m| m["name"].as_str()).map(str::trim).filter(|n| !n.is_empty()).map_or_else(|| data_stem(&file).to_string(), str::to_string);
        let size = if t.is_dir() { folder_size(&at, &mut 20_000) } else { e.metadata().map_or(0, |m| m.len()) };
        out.push(Found { engine, dir: dir.path.clone(), place: Place::Data, fixed: false, name, on: said.get(&id).copied().unwrap_or(own), file, aside: false, size, owner: None });
    }
    out.sort_by_key(|f| f.file.to_lowercase());
    out
}

fn engine_word(e: &str) -> Option<&'static str> {
    ENGINES.iter().copied().find(|x| *x == e)
}

fn found_of(root: &Path, engine: &str, local: Option<&Path>) -> Vec<Found> {
    let Some(engine) = engine_word(engine) else { return Vec::new() };
    dirs(root, engine, local).iter().flat_map(|d| found_in(engine, d)).collect()
}

fn installed(root: &Path, engine: &str) -> bool {
    match engine {
        "larp" => crate::backend::larp_dir(root).is_some(),
        "vodka" => crate::vodka::dir(root).is_some(),
        "bogdy" => crate::bogdy::dir(root).is_some(),
        "mandy" => crate::mandy::dir(root).is_some(),
        "enginehook" => crate::enginehook::dir(root).is_some(),
        _ => false,
    }
}

/// A path as the page shows it: under the game folder, from it.
fn shown(root: &Path, p: &Path) -> String {
    p.strip_prefix(root).unwrap_or(p).to_string_lossy().replace('/', "\\")
}

/// A recorded path without what turns it off or puts it aside, in lower case.
fn path_key(p: &str) -> String {
    let l = p.replace('/', "\\").to_ascii_lowercase();
    let l = l.strip_suffix(ASIDE).unwrap_or(&l).to_string();
    let Some(l) = l.strip_suffix(OFF) else { return l };
    OWNERS.iter().filter(|_| l.contains(".dll.")).find_map(|o| l.strip_suffix(&format!(".{o}"))).unwrap_or(l).to_string()
}

/// The mod a file is: the launcher's record first (a recorded file is that mod whatever its name),
/// a proxy's content, the known names, else its own name.
fn id_of(root: &Path, f: &Found, rec: &BTreeMap<String, String>) -> String {
    // A loader is itself whoever brought it: the record says which mod it came with, not whose it is.
    if let Some(l) = ["vicehook", "vise"].into_iter().find(|l| is_loader_file(l, f)) {
        return l.to_string();
    }
    // One place, two files turned off (`.off`, `.vise.off`): each proxy is what it says it is.
    if let Some(owner) = f.owner {
        return owner.to_string();
    }
    if f.place == Place::Data {
        return format!("{DATA}{}", data_id(&f.dir.join(&f.file)));
    }
    if let Some(id) = rec.get(&path_key(&shown(root, &f.path()))) {
        return id.clone();
    }
    match known_by_file(&f.name) {
        Some(k) => k.id.to_string(),
        None => format!("file:{}", f.name.to_ascii_lowercase()),
    }
}

/// Recorded path (key form) → mod id, and per engine the paths two mods both recorded.
fn record_index(root: &Path) -> BTreeMap<String, String> {
    let mut m = BTreeMap::new();
    for (id, r) in read(root).mods {
        for files in r.engines.values() {
            for f in files {
                m.insert(path_key(&f.path), id.clone());
            }
        }
    }
    m
}

// --- The list ---

#[derive(Serialize, Clone, Debug)]
pub struct FileAt {
    pub path: String,
    pub size: u64,
    pub on: bool,
    pub place: &'static str,
    pub by: String,
    pub fixed: bool,
    pub recorded: bool,
    pub aside: bool,
}

#[derive(Serialize, Clone, Debug)]
pub struct EngineMod {
    pub on: bool,
    pub by: String,
    pub needs: Vec<String>,
    pub missing: Vec<String>,
    pub files: Vec<FileAt>,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Conflict {
    pub kind: &'static str,
    pub engine: String,
    pub ids: Vec<String>,
    pub key: Option<String>,
    pub file: Option<String>,
}

#[derive(Serialize, Clone, Debug)]
pub struct Mod {
    pub id: String,
    pub name: String,
    pub kind: &'static str,
    pub known: bool,
    pub switchable: bool,
    pub state: &'static str,
    pub version: Option<String>,
    pub keys: Vec<String>,
    pub engines: BTreeMap<String, EngineMod>,
    pub conflicts: Vec<Conflict>,
}

/// What loads a file: Windows for a proxy, VISE for its folders, ViceHook for an `.asi` beside an
/// active `ViceHook.dll`, the engine otherwise.
fn by_of(f: &Found, all: &[Found]) -> String {
    match f.place {
        Place::Proxy => "windows".into(),
        Place::Data => f.engine.into(),
        Place::Plugins | Place::Scripts => "vise".into(),
        Place::Mods => {
            let beside = all.iter().any(|g| g.dir == f.dir && g.on && g.name.eq_ignore_ascii_case("vicehook.dll"));
            if beside && f.name.to_ascii_lowercase().ends_with(".asi") && !f.name.eq_ignore_ascii_case("vicehook.dll") { "vicehook".into() } else { f.engine.into() }
        }
    }
}

/// The loaders a file needs where it is: its own (`needs`) and VISE for VISE's folders.
fn needs_of(id: &str, f: &Found) -> Vec<&'static str> {
    let mut n: Vec<&'static str> = known(id).map(|k| k.needs.to_vec()).unwrap_or_default();
    if matches!(f.place, Place::Plugins | Place::Scripts) && !n.contains(&"vise") && id != "vise" {
        n.push("vise");
    }
    n
}

/// Whether a loader is there and on for an engine's files.
fn loader_on(loader: &str, all: &[Found]) -> bool {
    match loader {
        "vise" => all.iter().any(|f| f.on && f.owner == Some("vise")),
        "vicehook" => all.iter().any(|f| f.on && (f.owner == Some("vicehook") || (f.place == Place::Mods && f.name.eq_ignore_ascii_case("vicehook.dll")))),
        _ => true,
    }
}

/// Every mod of the four engines, one entry per mod however many engines have it.
pub fn scan(root: &Path) -> Vec<Mod> {
    scan_with(root, local_leonida().as_deref())
}

fn scan_with(root: &Path, local: Option<&Path>) -> Vec<Mod> {
    let rec_index = record_index(root);
    let record = read(root);
    let mut by_id: BTreeMap<String, Vec<(Found, Vec<Found>)>> = BTreeMap::new();
    for engine in ENGINES.iter().filter(|e| installed(root, e)) {
        let all = found_of(root, engine, local);
        for f in &all {
            by_id.entry(id_of(root, f, &rec_index)).or_default().push((f.clone(), all.clone()));
        }
    }
    let mut mods: Vec<Mod> = by_id
        .into_iter()
        .map(|(id, files)| {
            let k = known(&id);
            let mut engines: BTreeMap<String, EngineMod> = BTreeMap::new();
            for (f, all) in &files {
                let path = shown(root, &f.path());
                let recorded = rec_index.get(&path_key(&path)) == Some(&id);
                let by = by_of(f, all);
                let e = engines.entry(f.engine.to_string()).or_insert_with(|| EngineMod { on: false, by: by.clone(), needs: Vec::new(), missing: Vec::new(), files: Vec::new() });
                e.on |= f.on;
                for n in needs_of(&id, f) {
                    if !e.needs.iter().any(|x| x == n) {
                        e.needs.push(n.into());
                        if !loader_on(n, all) {
                            e.missing.push(n.into());
                        }
                    }
                }
                e.files.push(FileAt { path, size: f.size, on: f.on, place: f.place.word(), by, fixed: f.fixed, recorded, aside: f.aside });
            }
            let kind = k.map_or(Kind::Unknown, |k| k.kind);
            let (any_on, any_off) = (engines.values().any(|e| e.on), engines.values().any(|e| !e.on));
            let state = match (any_on, any_off) {
                (true, false) => "on",
                (false, _) => "off",
                _ => "mixed",
            };
            let switchable = kind != Kind::Loader && files.iter().any(|(f, _)| !f.fixed);
            let name = k.map(|k| k.name.to_string()).unwrap_or_else(|| files[0].0.name.clone());
            Mod {
                version: record.mods.get(&id).and_then(|r| r.version.clone()),
                keys: k.map(|k| k.keys.iter().map(|s| s.to_string()).collect()).unwrap_or_default(),
                id,
                name,
                kind: kind.word(),
                known: k.is_some(),
                switchable,
                state,
                engines,
                conflicts: Vec::new(),
            }
        })
        .collect();
    // Our test menu is listed before it is anywhere: turning it on puts it on the engines (`trainer::put`).
    if let Some(k) = known(crate::trainer::ID).filter(|k| !mods.iter().any(|m| m.id == k.id)) {
        mods.push(Mod { id: k.id.into(), name: k.name.into(), kind: k.kind.word(), known: true, switchable: true, state: "off", version: None,
            keys: k.keys.iter().map(|s| s.to_string()).collect(), engines: BTreeMap::new(), conflicts: Vec::new() });
    }
    let all = conflicts(&mods, &record);
    for m in &mut mods {
        m.conflicts = all.iter().filter(|c| c.ids.contains(&m.id)).cloned().collect();
    }
    mods.sort_by(|a, b| (a.kind == "loader", a.name.to_lowercase()).cmp(&(b.kind == "loader", b.name.to_lowercase())));
    mods
}

/// What does not go together, as data for the page: nothing is blocked.
fn conflicts(mods: &[Mod], record: &Installed) -> Vec<Conflict> {
    let mut out = Vec::new();
    for engine in ENGINES {
        let here: Vec<&Mod> = mods.iter().filter(|m| m.kind != "loader" && m.engines.contains_key(engine)).collect();
        // Two mods on the same key.
        let mut keys: BTreeMap<&str, Vec<String>> = BTreeMap::new();
        for m in &here {
            for k in &m.keys {
                keys.entry(k.as_str()).or_default().push(m.id.clone());
            }
        }
        for (key, ids) in &keys {
            if ids.len() > 1 {
                out.push(Conflict { kind: "key", engine: engine.into(), ids: ids.clone(), key: Some(key.to_string()), file: None });
            }
            if ENGINE_KEYS.iter().any(|(e, ks)| *e == engine && ks.contains(key)) {
                out.push(Conflict { kind: "engine_key", engine: engine.into(), ids: ids.clone(), key: Some(key.to_string()), file: None });
            }
        }
        // One xinput1_4.dll beside the engine: VISE's and ViceHook's loader cannot both be it.
        let proxy_owner = mods.iter().find(|m| m.kind == "loader" && m.engines.get(engine).is_some_and(|e| e.files.iter().any(|f| f.place == "proxy" && f.path.to_ascii_lowercase().contains("xinput1_4.dll")))).map(|m| m.id.clone());
        let wants = |l: &str| -> Vec<String> { here.iter().filter(|m| m.engines[engine].needs.iter().any(|n| n == l)).map(|m| m.id.clone()).collect() };
        // Kerosene never runs beside VISE, whichever of the two holds the file now (the owner's rule).
        if proxy_owner.as_deref() == Some("vicehook") || here.iter().any(|m| m.id == "kerosene") {
            let vise = wants("vise");
            if !vise.is_empty() {
                let mut ids = vise;
                let vh = wants("vicehook");
                if vh.is_empty() {
                    ids.push("vicehook".into());
                }
                ids.extend(vh);
                out.push(Conflict { kind: "proxy", engine: engine.into(), ids, key: None, file: Some("xinput1_4.dll".into()) });
            }
        }
        // Two mods the launcher installed in the same file.
        let mut paths: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for (id, r) in &record.mods {
            for f in r.engines.get(engine).into_iter().flatten() {
                let ids = paths.entry(path_key(&f.path)).or_default();
                if !ids.contains(id) {
                    ids.push(id.clone());
                }
            }
        }
        for (p, ids) in paths {
            if ids.len() > 1 {
                out.push(Conflict { kind: "file", engine: engine.into(), ids, key: None, file: Some(p) });
            }
        }
    }
    out
}

// --- The achievements ---

/// Whether the achievements count with these mods loaded into `engine`, and why. The owner's rule:
/// they count with every mod but the menus; a mod the launcher does not know turns them off.
pub fn achievements_with(engine: &str, on: &[(String, Kind)]) -> (bool, String) {
    let v = verdict(engine, on);
    (v.on, v.reason)
}

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Verdict {
    pub on: bool,
    pub code: &'static str,
    pub reason: String,
    pub by: Vec<String>,
}

/// A menu the owner chose to keep the achievements with, on that engine.
fn own_menu_keeps(engine: &str, id: &str) -> bool {
    (engine == "bogdy" && id == "bogdymenu" && BOGDY_MENU_KEEPS) || (engine == "mandy" && id == "palmline" && MANDY_PALMLINE_KEEPS)
}

pub fn verdict(engine: &str, on: &[(String, Kind)]) -> Verdict {
    let name = |id: &str| known(id).map(|k| k.name.to_string()).unwrap_or_else(|| id.strip_prefix("file:").unwrap_or(id).to_string());
    let mods: Vec<&(String, Kind)> = on.iter().filter(|(_, k)| *k != Kind::Loader).collect();
    let menus: Vec<String> = mods.iter().filter(|(id, k)| *k == Kind::Menu && !own_menu_keeps(engine, id)).map(|(id, _)| id.clone()).collect();
    let unknown: Vec<String> = mods.iter().filter(|(_, k)| *k == Kind::Unknown).map(|(id, _)| id.clone()).collect();
    if !menus.is_empty() {
        let reason = format!("Menu de triche actif ({}) : les succès ne comptent pas.", menus.iter().map(|i| name(i)).collect::<Vec<_>>().join(", "));
        let mut by = menus;
        by.extend(unknown);
        return Verdict { on: false, code: "menu", reason, by };
    }
    if !unknown.is_empty() {
        let reason = format!("Mod inconnu ({}) : les succès ne comptent pas.", unknown.iter().map(|i| name(i)).collect::<Vec<_>>().join(", "));
        return Verdict { on: false, code: "unknown", reason, by: unknown };
    }
    let own: Vec<String> = mods.iter().filter(|(id, k)| *k == Kind::Menu && own_menu_keeps(engine, id)).map(|(id, _)| id.clone()).collect();
    if !own.is_empty() {
        let reason = format!("Le menu {} garde les succès sur ce moteur (choix du propriétaire).", own.iter().map(|i| name(i)).collect::<Vec<_>>().join(", "));
        return Verdict { on: true, code: "own_menu", reason, by: own };
    }
    if !mods.is_empty() {
        return Verdict { on: true, code: "experience", reason: "Seulement des mods d'expérience : les succès comptent.".into(), by: Vec::new() };
    }
    Verdict { on: true, code: "none", reason: "Aucun mod actif : les succès comptent.".into(), by: Vec::new() }
}

/// The mods an engine loads at its start: with `native_off` its own loader left out (its "no mods"
/// switch), with `proxies_off` every proxy beside it put aside ([`aside`]). A ViceHook proxy still
/// loads `bin\mods\ViceHook.dll` and the `.asi` beside it with the engine's loader off (Vodka's log).
pub fn loaded(root: &Path, engine: &str, native_off: bool, proxies_off: bool) -> Vec<(String, Kind)> {
    loaded_with(root, engine, native_off, proxies_off, local_leonida().as_deref())
}

fn loaded_with(root: &Path, engine: &str, native_off: bool, proxies_off: bool, local: Option<&Path>) -> Vec<(String, Kind)> {
    let all = found_of(root, engine, local);
    let rec = record_index(root);
    let vh_proxy = !proxies_off && all.iter().any(|f| f.on && f.owner == Some("vicehook"));
    let vise = !proxies_off && loader_on("vise", &all);
    let bin_mods = bin(root, engine).join("mods");
    // Kerosene's own guide puts the proxy in `larp\bin` for the ViceHook of `larp\mods`: it reads that folder too.
    let vh_in = |d: &Path| (d == bin_mods || (engine == "larp" && d == root.join("larp").join("mods"))) && all.iter().any(|f| f.on && f.dir == d && f.name.eq_ignore_ascii_case("vicehook.dll"));
    let mut out: Vec<(String, Kind)> = Vec::new();
    for f in all.iter().filter(|f| f.on) {
        let loads = match f.place {
            Place::Proxy => !proxies_off,
            Place::Data => !native_off,
            Place::Plugins | Place::Scripts => vise,
            Place::Mods => !native_off || (vh_proxy && vh_in(&f.dir) && f.name.to_ascii_lowercase().ends_with(".asi")),
        };
        if loads {
            let id = id_of(root, f, &rec);
            let kind = known(&id).map_or(Kind::Unknown, |k| k.kind);
            if !out.iter().any(|(i, _)| *i == id) {
                out.push((id, kind));
            }
        }
    }
    out
}

/// The verdict for an engine's run as it is about to start.
pub fn engine_verdict(root: &Path, engine: &str, native_off: bool, proxies_off: bool) -> Verdict {
    verdict(engine, &loaded(root, engine, native_off, proxies_off))
}

/// The mods a list of file names as the old Larp list gives them (`(name, on)`) loads: each name the
/// mod it is known as, an unknown one counted as unknown.
#[cfg(test)]
pub fn of_names(mods: &[(String, bool)]) -> Vec<(String, Kind)> {
    mods.iter()
        .filter(|m| m.1)
        .map(|(n, _)| match known_by_file(n) {
            Some(k) => (k.id.to_string(), k.kind),
            None => (format!("file:{}", n.to_ascii_lowercase()), Kind::Unknown),
        })
        .collect()
}

// --- One run without the mods ---

/// Whether this run is asked without any mod ("Lancer sans les mods").
pub fn run_off(s: &Settings) -> bool {
    s.display.get(RUN_KEY).map(String::as_str) == Some("off")
}

/// Each engine's own "no mods" switch. Larp and Vodka name `LARP_NO_MODS`; Mandy `LEONIDA_NO_MODS`
/// (`apps/leonida/src/mods.rs`); VIctory Bogdy's `BOGDY_NO_MODS` is only named in a comment of
/// `virage.rs`, never seen working (unverified).
pub fn no_mods_env(engine: &str) -> &'static [(&'static str, &'static str)] {
    match engine {
        "larp" | "vodka" => &[("LARP_NO_MODS", "1")],
        "bogdy" => &[("BOGDY_NO_MODS", "1")],
        "mandy" => &[("LEONIDA_NO_MODS", "1")],
        _ => &[],
    }
}

/// The variables a run of `engine` gets for the mods: the engine's switch when the run is asked without them.
pub fn run_env(engine: &str, s: &Settings) -> &'static [(&'static str, &'static str)] {
    if run_off(s) {
        no_mods_env(engine)
    } else {
        &[]
    }
}

/// What "Lancer sans les mods" leaves of the achievements on an engine: the engine's switch also stops
/// our achievements file (loaded by the same loader), so only an engine that keeps them itself
/// (our Larp build, LarpCity 1.4) keeps them for that run.
pub fn without(root: &Path, engine: &str) -> (bool, &'static str) {
    let w = (engine == "larp").then(|| crate::backend::engine_words(root));
    if w.is_some_and(|w| w.achievements || w.keeps) {
        (true, "engine_keeps")
    } else {
        (false, "our_file_off")
    }
}

/// The proxies of an engine's folder put aside for one run; put back when dropped.
pub struct Aside {
    bin: PathBuf,
    pub files: Vec<PathBuf>,
}

impl Drop for Aside {
    fn drop(&mut self) {
        back(&self.bin);
    }
}

/// Every proxy of `bin` that is a mods loader or a mod put aside under another name, so Windows takes
/// its own file: never another file of that name. `None` when none is there.
pub fn aside(bin: &Path) -> Option<Aside> {
    back(bin);
    let mut files = Vec::new();
    for name in PROXIES {
        let on = bin.join(name);
        let Ok(b) = fs::read(&on) else { continue };
        if loader_of(&b).is_none() {
            continue;
        }
        if fs::rename(&on, bin.join(format!("{name}{ASIDE}"))).is_ok() {
            files.push(on);
        }
    }
    (!files.is_empty()).then(|| Aside { bin: bin.to_path_buf(), files })
}

/// The proxies of `bin` put aside back under their names, unless a file is there by now (then the
/// one aside is the older: removed).
pub fn back(bin: &Path) {
    for name in PROXIES {
        let (on, aside) = (bin.join(name), bin.join(format!("{name}{ASIDE}")));
        if !aside.is_file() {
            continue;
        }
        if on.exists() {
            let _ = fs::remove_file(&aside);
        } else {
            let _ = fs::rename(&aside, &on);
        }
    }
}

/// Every engine's proxies back, at the launcher's start.
pub fn back_all(root: &Path) {
    for e in ENGINES {
        back(&bin(root, e));
    }
}

// --- One switch per mod ---

#[derive(Serialize, Default, Debug)]
pub struct Report {
    pub id: String,
    pub on: bool,
    pub renamed: Vec<Value>,
    pub failed: Vec<Value>,
    pub kept: Vec<Value>,
}

/// One file renamed on or off. A file turned off over an older one turned off replaces it, as the
/// old switch does; a proxy is never turned on over another file of its name.
fn switch(root: &Path, f: &Found, on: bool, report: &mut Report) {
    if f.on == on || f.aside {
        return;
    }
    if f.place == Place::Data {
        let list = f.dir.join(ORDER);
        match order_set(&f.dir, &data_id(&f.path()), on) {
            Ok(()) => report.renamed.push(json!({"from": shown(root, &f.path()), "to": shown(root, &list)})),
            Err(e) => report.failed.push(json!({"path": shown(root, &f.path()), "error": e})),
        }
        return;
    }
    let from = f.path();
    let mut to = f.dir.join(if on { f.name.clone() } else { format!("{}{OFF}", f.name) });
    if let (false, true, Some(owner)) = (on, to.exists(), f.owner) {
        to = f.dir.join(format!("{}.{owner}{OFF}", f.name));
    }
    if to.exists() {
        if on || f.place == Place::Proxy {
            report.failed.push(json!({"path": shown(root, &from), "error": format!("{} est déjà là", shown(root, &to))}));
            return;
        }
        let _ = fs::remove_file(&to);
    }
    match fs::rename(&from, &to) {
        Ok(()) => report.renamed.push(json!({"from": shown(root, &from), "to": shown(root, &to)})),
        Err(e) => report.failed.push(json!({"path": shown(root, &from), "error": format!("Mod non changé : {e}")})),
    }
}

/// Turns mod `id` on or off on every engine where it is, by renaming its files; the loaders it needs
/// follow (turned on with it, turned off with the last mod that needs them). Refused while a game runs.
pub fn set(root: &Path, id: &str, on: bool, running: bool) -> Result<Report, String> {
    set_with(root, id, on, running, local_leonida().as_deref())
}

/// [`set`] on one engine only: what makes room there for a mod being installed.
pub(crate) fn set_on(root: &Path, id: &str, on: bool, engine: &str) -> Result<Report, String> {
    set_where(root, id, on, false, None, Some(engine))
}

fn set_with(root: &Path, id: &str, on: bool, running: bool, local: Option<&Path>) -> Result<Report, String> {
    set_where(root, id, on, running, local, None)
}

fn set_where(root: &Path, id: &str, on: bool, running: bool, local: Option<&Path>, only: Option<&str>) -> Result<Report, String> {
    if running {
        return Err("Ferme le jeu avant de changer les mods.".into());
    }
    let m = scan_with(root, local).into_iter().find(|m| m.id == id).ok_or("Mod inconnu")?;
    if !m.switchable {
        return Err("Mod inconnu".into());
    }
    let rec = record_index(root);
    let mut report = Report { id: id.to_string(), on, ..Default::default() };
    for engine in ENGINES.iter().filter(|e| m.engines.contains_key(**e) && only.is_none_or(|o| o == **e)) {
        let all = found_of(root, engine, local);
        let mine: Vec<&Found> = all.iter().filter(|f| !f.fixed && id_of(root, f, &rec) == id).collect();
        let needs: BTreeSet<&str> = mine.iter().flat_map(|f| needs_of(id, f)).collect();
        // Kerosene and VISE never on together on one engine: the one in use is turned off first, by the player.
        if on && other_loader(id, &needs, &all) {
            report.failed.extend(mine.iter().filter(|f| !f.on).map(|f| json!({"path": shown(root, &f.path()), "error": ONE_LOADER})));
            continue;
        }
        for f in &mine {
            switch(root, f, on, &mut report);
        }
        // The shared loaders, after the mod's own files.
        let all = found_of(root, engine, local);
        for loader in needs {
            let files: Vec<&Found> = all.iter().filter(|f| !f.fixed && is_loader_file(loader, f)).collect();
            if on {
                for f in files {
                    switch(root, f, true, &mut report);
                }
                continue;
            }
            let users: Vec<String> = all.iter().filter(|f| f.on && !is_loader_file("vicehook", f) && !is_loader_file("vise", f)).filter_map(|f| {
                let other = id_of(root, f, &rec);
                let k = known(&other);
                let needed = needs_of(&other, f).contains(&loader)
                    // An `.asi` the launcher does not know beside ViceHook may be one of its plugins: it keeps it.
                    || (loader == "vicehook" && k.is_none() && f.place == Place::Mods && f.name.to_ascii_lowercase().ends_with(".asi"));
                (needed && other != id).then_some(other)
            }).collect();
            for f in files {
                if users.is_empty() {
                    switch(root, f, false, &mut report);
                } else if f.on {
                    report.kept.push(json!({"path": shown(root, &f.path()), "why": users.join(", ")}));
                }
            }
        }
    }
    Ok(report)
}

/// Whether turning on mod `id`, which needs these loaders, would put Kerosene and VISE together.
fn other_loader(id: &str, needs: &BTreeSet<&str>, all: &[Found]) -> bool {
    (id == "kerosene" && loader_on("vise", all)) || (needs.contains("vise") && kerosene_on(all))
}

/// Kerosene on, or the loader it comes with holding `xinput1_4.dll`.
fn kerosene_on(all: &[Found]) -> bool {
    all.iter().any(|f| f.on && (f.owner == Some("vicehook") || (f.place == Place::Mods && f.name.eq_ignore_ascii_case("kerosene.asi"))))
}

/// The two loaders that exclude each other as they are on an engine: (Kerosene's side on, VISE on).
pub(crate) fn loaders_on(root: &Path, engine: &str) -> (bool, bool) {
    let all = found_of(root, engine, None);
    (kerosene_on(&all), loader_on("vise", &all))
}

/// The mods on that load through VISE on an engine, by id, and VISE itself turned off when none is left.
pub(crate) fn vise_users(root: &Path, engine: &str, even_off: bool) -> Vec<String> {
    let rec = record_index(root);
    let ids: BTreeSet<String> = found_of(root, engine, None).iter().filter(|f| (f.on || even_off) && matches!(f.place, Place::Plugins | Place::Scripts)).map(|f| id_of(root, f, &rec)).filter(|i| i != "vise").collect();
    ids.into_iter().collect()
}

/// A loader's own files (`vise`, `vicehook`) turned on or off on one engine.
pub(crate) fn loader_set(root: &Path, engine: &str, loader: &str, on: bool) -> Report {
    let mut report = Report { id: loader.into(), on, ..Default::default() };
    for f in found_of(root, engine, None).iter().filter(|f| !f.fixed && is_loader_file(loader, f)) {
        switch(root, f, on, &mut report);
    }
    report
}

/// The files of the mods folders beside `ViceHook.dll` that may be its plugins, `but` one mod's.
pub(crate) fn vicehook_users(root: &Path, engine: &str, but: &str) -> Vec<String> {
    let rec = record_index(root);
    let ids: BTreeSet<String> = found_of(root, engine, None).iter().filter(|f| f.place == Place::Mods).filter_map(|f| {
        let id = id_of(root, f, &rec);
        let k = known(&id);
        let user = k.is_some_and(|k| k.needs.contains(&"vicehook")) || (k.is_none() && f.name.to_ascii_lowercase().ends_with(".asi"));
        (user && id != but).then_some(id)
    }).collect();
    ids.into_iter().collect()
}

/// A mod's name for the page.
pub(crate) fn name_of(id: &str) -> String {
    known(id).map(|k| k.name.to_string()).unwrap_or_else(|| id.strip_prefix("file:").unwrap_or(id).to_string())
}

/// Whether an engine is there.
pub(crate) fn has_engine(root: &Path, engine: &str) -> bool {
    installed(root, engine)
}

/// How mod `id` is on an engine now: `None` when it is not there, else whether it is on.
pub(crate) fn state_on(root: &Path, engine: &str, id: &str) -> Option<bool> {
    let rec = record_index(root);
    let mine: Vec<bool> = found_of(root, engine, None).iter().filter(|f| id_of(root, f, &rec) == id).map(|f| f.on).collect();
    (!mine.is_empty()).then(|| mine.contains(&true))
}

/// Where a file a mod is loaded by is now: under its name, or turned off, or put aside for a run. For
/// a proxy only the one of `owner`: two loaders may share its name.
pub(crate) fn current(p: &Path, owner: Option<&str>) -> Option<PathBuf> {
    let name = p.file_name()?.to_string_lossy().into_owned();
    let proxy = PROXIES.iter().any(|x| name.eq_ignore_ascii_case(x)) && owner.is_some();
    let mut names = vec![name.clone(), format!("{name}{OFF}"), format!("{name}{ASIDE}")];
    if proxy {
        names.extend(OWNERS.iter().map(|o| format!("{name}.{o}{OFF}")));
    }
    names.into_iter().map(|n| p.with_file_name(n)).find(|q| q.is_file() && (!proxy || fs::read(q).is_ok_and(|b| loader_of(&b) == owner)))
}

/// Whether a file is part of a loader: ViceHook's `ViceHook.dll` in a mods folder and its proxy, VISE's proxy.
fn is_loader_file(loader: &str, f: &Found) -> bool {
    match loader {
        "vicehook" => f.owner == Some("vicehook") || (f.place == Place::Mods && f.name.eq_ignore_ascii_case("vicehook.dll")),
        "vise" => f.owner == Some("vise"),
        _ => false,
    }
}

// --- The page's list ---

/// The `modsx_list` message.
pub fn list_json(root: &Path, running: bool) -> Value {
    let mods = scan(root);
    let mut seen: Vec<Conflict> = Vec::new();
    for c in mods.iter().flat_map(|m| m.conflicts.iter()) {
        if !seen.contains(c) {
            seen.push(c.clone());
        }
    }
    let mut ach = serde_json::Map::new();
    for e in ENGINES.iter().filter(|e| installed(root, e)) {
        let v = engine_verdict(root, e, false, false);
        let (w_on, w_code) = without(root, e);
        ach.insert(e.to_string(), json!({"on": v.on, "code": v.code, "reason": v.reason, "by": v.by, "without": {"on": w_on, "code": w_code}}));
    }
    json!({"type": "modsx_list", "running": running, "mods": mods, "conflicts": seen, "achievements": ach})
}

// --- The record of what the launcher installed ---

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct RecFile {
    /// Under the game folder (`larp\mods\vi_radio.asi`).
    pub path: String,
    pub sha256: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct Rec {
    #[serde(default)]
    pub version: Option<String>,
    #[serde(default)]
    pub engines: BTreeMap<String, Vec<RecFile>>,
    /// The version on each engine: one engine may have been left out of an update.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub versions: BTreeMap<String, String>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Installed {
    pub schema: u32,
    #[serde(default)]
    pub mods: BTreeMap<String, Rec>,
}

impl Default for Installed {
    fn default() -> Self {
        Installed { schema: 1, mods: BTreeMap::new() }
    }
}

pub fn record_file(root: &Path) -> PathBuf {
    root.join("logs").join("launcher").join("mods_installed.json")
}

/// What the launcher installed; an absent or unreadable record is an empty one.
pub fn read(root: &Path) -> Installed {
    fs::read(record_file(root)).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
}

fn write(root: &Path, all: &Installed) -> Result<(), String> {
    let path = record_file(root);
    let dir = path.parent().ok_or("Dossier introuvable")?;
    fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let tmp = path.with_extension("json.tmp");
    let text = serde_json::to_vec_pretty(all).map_err(|e| e.to_string())?;
    fs::write(&tmp, text).map_err(|e| format!("{}: {e}", tmp.display()))?;
    // A rename over the old file: a reader sees the old record or the new one, never half of one.
    fs::rename(&tmp, &path).map_err(|e| {
        let _ = fs::remove_file(&tmp);
        format!("{}: {e}", path.display())
    })
}

/// Notes that the launcher installed catalogue mod `id` (its `version`) on `engine`, as these files.
/// Only a mod of the launcher's table, an engine of the four and paths inside that engine's folder.
/// VISE is the one loader with an entry of its own: it is installed for the mods that need it.
pub fn record(root: &Path, id: &str, version: Option<&str>, engine: &str, files: Vec<RecFile>) -> Result<(), String> {
    let k = known(id).filter(|k| k.kind != Kind::Loader || k.id == "vise").ok_or("Mod inconnu")?;
    let engine = engine_word(engine).ok_or("Mod inconnu")?;
    for f in &files {
        let p = f.path.replace('/', "\\");
        let inside = p.to_ascii_lowercase().starts_with(&format!("{engine}\\")) && !p.split('\\').any(|s| s == ".." || s.is_empty()) && !p.contains(':');
        if !inside || f.sha256.len() != 64 || !f.sha256.bytes().all(|c| c.is_ascii_hexdigit()) {
            return Err(format!("Fichier refusé : {}", f.path));
        }
    }
    let mut all = read(root);
    let r = all.mods.entry(k.id.to_string()).or_default();
    if version.is_some() {
        r.version = version.map(str::to_string);
    }
    match version {
        Some(v) => r.versions.insert(engine.to_string(), v.to_string()),
        None => r.versions.remove(engine),
    };
    r.engines.insert(engine.to_string(), files.into_iter().map(|f| RecFile { path: f.path.replace('/', "\\"), sha256: f.sha256.to_ascii_lowercase() }).collect());
    write(root, &all)
}

/// Forgets mod `id` on `engine`, or everywhere with `None`.
pub fn forget(root: &Path, id: &str, engine: Option<&str>) -> Result<(), String> {
    let mut all = read(root);
    match engine {
        Some(e) => {
            if let Some(r) = all.mods.get_mut(id) {
                r.engines.remove(e);
                r.versions.remove(e);
                if r.engines.is_empty() {
                    all.mods.remove(id);
                }
            }
        }
        None => {
            all.mods.remove(id);
        }
    }
    write(root, &all)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("cta-modsx-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    fn put(root: &Path, rel: &str, b: &[u8]) {
        let p = root.join(rel);
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(p, b).unwrap();
    }

    fn wide(s: &str) -> Vec<u8> {
        s.encode_utf16().flat_map(|c| c.to_le_bytes()).collect()
    }

    /// The four engines installed, as their checks see them.
    fn engines(root: &Path) {
        for exe in ["larp\\bin\\larp.exe", "vodka\\bin\\vodka.exe", "bogdy\\bin\\victory-amd.exe", "mandy\\bin\\leonida.exe"] {
            put(root, exe, b"x");
        }
    }

    fn settings() -> Settings {
        Settings { profile: String::new(), framegen: false, safe: false, cpu_path: String::new(), console: "series-x".into(), overrides: Default::default(), display: Default::default() }
    }

    fn get<'a>(mods: &'a [Mod], id: &str) -> &'a Mod {
        mods.iter().find(|m| m.id == id).unwrap_or_else(|| panic!("{id} not listed: {:?}", mods.iter().map(|m| &m.id).collect::<Vec<_>>()))
    }

    #[test]
    fn sha1_and_git_blobs() {
        assert_eq!(sha1_hex(b"abc"), "a9993e364706816aba3e25717850c26c9cd0d89d");
        assert_eq!(sha1_hex(b""), "da39a3ee5e6b4b0d3255bfef95601890afd80709");
        assert_eq!(sha1_hex(&[b'a'; 1000]), "291e9a6c66994949b57ba5e650361e98fc36b1ba");
        assert_eq!(git_blob_sha1(b""), "e69de29bb2d1d6434b8b29ae775ad8c2e48c5391");
    }

    #[test]
    fn a_proxy_is_known_by_its_content_in_both_spellings_never_by_its_name() {
        assert_eq!(loader_of(&wide("..ViceHook loader: loads ViceHook.dll..")), Some("vicehook"));
        assert_eq!(loader_of(b"x ViceHook x"), Some("vicehook"));
        assert_eq!(loader_of(&wide("load vise_core.dll")), Some("vise"));
        assert_eq!(loader_of(b"vise_core.dll ViceHook bridge"), Some("vise"), "VISE's bridge names ViceHook too: VISE first");
        assert_eq!(loader_of(&wide("protagonist-swap.ini")), Some("love-swap"));
        for ordinary in [&b"XInputGetState XInputEnable"[..], b"timeGetTime PlaySoundW", b"MFGUnlocker", b""] {
            assert_eq!(loader_of(ordinary), None);
        }
        // An ordinary xinput1_4.dll / winmm.dll is neither listed nor put aside.
        let root = scratch("ordinary");
        engines(&root);
        put(&root, "vodka\\bin\\xinput1_4.dll", b"XInputGetState");
        put(&root, "mandy\\bin\\winmm.dll", b"MFG Unlocker timeGetTime");
        assert!(scan_with(&root, None).iter().all(|m| m.id == crate::trainer::ID));
        assert!(aside(&bin(&root, "vodka")).is_none() && aside(&bin(&root, "mandy")).is_none());
        assert!(root.join("vodka\\bin\\xinput1_4.dll").is_file() && root.join("mandy\\bin\\winmm.dll").is_file());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn one_entry_per_mod_across_the_engines_and_our_file_never_listed() {
        let root = scratch("group");
        engines(&root);
        // As on the owner's PC (2026-12-21), file names only.
        for f in ["larp\\mods\\Kerosene.asi", "larp\\mods\\ViceHook.dll", "larp\\mods\\palmline.dll.off", "larp\\mods\\HeavyWeight.asi.off", "larp\\mods\\cta-succes.asi", "larp\\mods\\ViceHook.log"] {
            put(&root, f, b"x");
        }
        put(&root, "larp\\mods\\Kerosene\\settings.json", b"x");
        for f in ["vodka\\mods\\palmline.dll", "vodka\\bin\\mods\\Kerosene.asi", "vodka\\bin\\mods\\ViceHook.dll", "vodka\\bin\\scripts\\get-runtimes.ps1"] {
            put(&root, f, b"x");
        }
        put(&root, "vodka\\bin\\xinput1_4.dll", &wide("ViceHook loader"));
        for f in ["bogdy\\bin\\mods\\BogdyMenu.asi", "bogdy\\bin\\mods\\ViceHook.dll", "bogdy\\bin\\mods\\cta-succes.asi", "bogdy\\bin\\scripts\\PLAY_AMD.ps1"] {
            put(&root, f, b"x");
        }
        for f in ["mandy\\bin\\mods\\palmline.dll", "mandy\\bin\\mods\\cta-succes.asi", "mandy\\bin\\mods\\launcher-mods.json", "mandy\\bin\\mods\\palmline\\palmline_core.dll"] {
            put(&root, f, b"x");
        }
        let mods = scan_with(&root, None);
        assert!(mods.iter().all(|m| !m.id.contains("cta-succes") && !m.id.contains("palmline_core") && !m.id.contains(".ps1") && !m.id.contains(".log")));
        let ids: Vec<&str> = mods.iter().map(|m| m.id.as_str()).collect();
        assert_eq!(ids, ["bogdymenu", "file:heavyweight.asi", "kerosene", "cta-trainer", "palmline", "vicehook"]);
        let pl = get(&mods, "palmline");
        assert_eq!((pl.state, pl.kind, pl.engines.keys().cloned().collect::<Vec<_>>()), ("mixed", "menu", vec!["larp".to_string(), "mandy".into(), "vodka".into()]));
        assert!(!pl.engines["larp"].on && pl.engines["vodka"].on && pl.engines["vodka"].files[0].path == "vodka\\mods\\palmline.dll");
        let k = get(&mods, "kerosene");
        assert_eq!((k.state, k.engines["larp"].by.as_str(), k.engines["vodka"].by.as_str()), ("on", "vicehook", "vicehook"));
        assert!(k.engines["vodka"].missing.is_empty() && k.switchable);
        let vh = get(&mods, "vicehook");
        assert!(!vh.switchable && vh.kind == "loader" && vh.engines["vodka"].files.iter().any(|f| f.place == "proxy" && f.by == "windows"));
        assert!(vh.engines["bogdy"].files.iter().all(|f| f.fixed));
        assert_eq!(get(&mods, "file:heavyweight.asi").state, "off");
        // The keys: Kerosene and Palmline share RB+left; Palmline's F8 is Larp's and Vodka's camera.
        assert!(k.conflicts.iter().any(|c| c.kind == "key" && c.key.as_deref() == Some("RB+left") && c.engine == "vodka"));
        assert!(pl.conflicts.iter().any(|c| c.kind == "engine_key" && c.key.as_deref() == Some("F8") && c.engine == "larp"));
        // Not installed: not listed.
        fs::remove_file(root.join("mandy\\bin\\leonida.exe")).unwrap();
        assert!(!get(&scan_with(&root, None), "palmline").engines.contains_key("mandy"));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn vise_mods_and_proxies_are_seen_and_conflict_with_vicehooks_loader() {
        let root = scratch("vise");
        engines(&root);
        put(&root, "vodka\\bin\\plugins\\Vicky-Love.asi", b"x");
        put(&root, "vodka\\bin\\scripts\\no_honor.luau", b"x");
        put(&root, "vodka\\bin\\xinput1_4.dll", &wide("ViceHook"));
        put(&root, "larp\\bin\\winmm.dll", b"..protagonist-swap.ini..");
        put(&root, "larp\\bin\\plugins\\readme.txt", b"x");
        let mods = scan_with(&root, None);
        assert_eq!(get(&mods, "love-swap").engines["larp"].files[0].place, "proxy");
        let nh = get(&mods, "no-honor");
        assert_eq!((nh.engines["vodka"].needs.clone(), nh.engines["vodka"].missing.clone(), nh.engines["vodka"].by.as_str()), (vec!["vise".to_string()], vec!["vise".to_string()], "vise"));
        let c = nh.conflicts.iter().find(|c| c.kind == "proxy").expect("one xinput1_4.dll");
        assert!(c.ids.contains(&"vicky-love".to_string()) && c.ids.contains(&"vicehook".to_string()) && c.file.as_deref() == Some("xinput1_4.dll"));
        // VISE in its place: no more conflict, nothing missing.
        put(&root, "vodka\\bin\\xinput1_4.dll", &wide("vise_core.dll"));
        let mods = scan_with(&root, None);
        assert!(get(&mods, "no-honor").conflicts.iter().all(|c| c.kind != "proxy") && get(&mods, "no-honor").engines["vodka"].missing.is_empty());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn one_switch_round_trip_keeps_a_shared_loader_while_another_mod_needs_it() {
        let root = scratch("switch");
        engines(&root);
        for f in ["vodka\\bin\\mods\\Kerosene.asi", "vodka\\bin\\mods\\ViceHook.dll", "vodka\\bin\\mods\\vi_radio.asi", "larp\\mods\\Kerosene.asi", "larp\\mods\\ViceHook.dll", "larp\\mods\\Trainer.asi"] {
            put(&root, f, b"x");
        }
        put(&root, "vodka\\bin\\xinput1_4.dll", &wide("ViceHook"));
        put(&root, "bogdy\\bin\\mods\\ViceHook.dll", b"x");
        put(&root, "bogdy\\bin\\mods\\BogdyMenu.asi", b"x");
        assert_eq!(set_with(&root, "kerosene", false, true, None).unwrap_err(), "Ferme le jeu avant de changer les mods.");
        assert_eq!(set_with(&root, "vicehook", false, false, None).unwrap_err(), "Mod inconnu");
        assert_eq!(set_with(&root, "nothing", false, false, None).unwrap_err(), "Mod inconnu");
        let r = set_with(&root, "kerosene", false, false, None).unwrap();
        // Vodka: the mod, ViceHook and its loader off (Spotify Radio does not need them).
        for f in ["vodka\\bin\\mods\\Kerosene.asi.off", "vodka\\bin\\mods\\ViceHook.dll.off", "vodka\\bin\\xinput1_4.dll.off", "larp\\mods\\Kerosene.asi.off"] {
            assert!(root.join(f).is_file(), "{f}: {r:?}");
        }
        // Larp: an unknown .asi beside ViceHook may be one of its plugins: ViceHook kept.
        assert!(root.join("larp\\mods\\ViceHook.dll").is_file() && r.kept.iter().any(|k| k["path"] == "larp\\mods\\ViceHook.dll" && k["why"] == "file:trainer.asi"));
        assert!(root.join("vodka\\bin\\mods\\vi_radio.asi").is_file() && r.failed.is_empty());
        assert_eq!(get(&scan_with(&root, None), "kerosene").state, "off");
        // Back on: the loaders with it.
        let r = set_with(&root, "kerosene", true, false, None).unwrap();
        for f in ["vodka\\bin\\mods\\Kerosene.asi", "vodka\\bin\\mods\\ViceHook.dll", "vodka\\bin\\xinput1_4.dll", "larp\\mods\\Kerosene.asi", "larp\\mods\\ViceHook.dll"] {
            assert!(root.join(f).is_file(), "{f}: {r:?}");
        }
        assert_eq!(get(&scan_with(&root, None), "kerosene").state, "on");
        // BogdyMenu off: Bogdy's own ViceHook is never touched.
        set_with(&root, "bogdymenu", false, false, None).unwrap();
        assert!(root.join("bogdy\\bin\\mods\\BogdyMenu.asi.off").is_file() && root.join("bogdy\\bin\\mods\\ViceHook.dll").is_file());
        // A proxy is never turned on over another file of its name.
        set_with(&root, "kerosene", false, false, None).unwrap();
        put(&root, "vodka\\bin\\xinput1_4.dll", b"XInputGetState");
        let r = set_with(&root, "kerosene", true, false, None).unwrap();
        assert!(r.failed.iter().any(|f| f["path"] == "vodka\\bin\\xinput1_4.dll.off") && fs::read(root.join("vodka\\bin\\xinput1_4.dll")).unwrap() == b"XInputGetState");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn proxies_aside_for_a_run_back_after_and_at_the_next_start() {
        let root = scratch("aside");
        let b = bin(&root, "mandy");
        put(&root, "mandy\\bin\\xinput1_4.dll", &wide("ViceHook"));
        put(&root, "mandy\\bin\\winmm.dll", b"protagonist-swap");
        {
            let a = aside(&b).expect("put aside");
            assert_eq!(a.files.len(), 2);
            assert!(!b.join("xinput1_4.dll").exists() && !b.join("winmm.dll").exists() && b.join("winmm.dll.cta-aside").is_file());
        }
        assert!(b.join("xinput1_4.dll").is_file() && b.join("winmm.dll").is_file() && !b.join("winmm.dll.cta-aside").exists(), "back when the run ends");
        // Left aside by a launcher closed meanwhile: back at its next start; a newer file put there meanwhile wins.
        fs::rename(b.join("winmm.dll"), b.join("winmm.dll.cta-aside")).unwrap();
        fs::write(b.join("xinput1_4.dll.cta-aside"), b"old").unwrap();
        back_all(&root);
        assert!(fs::read(b.join("winmm.dll")).unwrap() == b"protagonist-swap" && !b.join("winmm.dll.cta-aside").exists());
        assert!(holds(&fs::read(b.join("xinput1_4.dll")).unwrap(), "ViceHook") && !b.join("xinput1_4.dll.cta-aside").exists());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn a_run_without_mods_names_each_engines_switch() {
        let mut s = settings();
        for e in ENGINES {
            assert!(run_env(e, &s).is_empty());
        }
        s.display.insert(RUN_KEY.into(), "off".into());
        assert_eq!(run_env("larp", &s), &[("LARP_NO_MODS", "1")]);
        assert_eq!(run_env("vodka", &s), &[("LARP_NO_MODS", "1")]);
        assert_eq!(run_env("bogdy", &s), &[("BOGDY_NO_MODS", "1")]);
        assert_eq!(run_env("mandy", &s), &[("LEONIDA_NO_MODS", "1")]);
        assert!(run_env("other", &s).is_empty());
        // Larp: this run's word or the player's lasting setting.
        assert!(crate::backend::larp_mods_off(&s));
        s.display.remove(RUN_KEY);
        assert!(!crate::backend::larp_mods_off(&s));
        s.display.insert("larp_mods".into(), "off".into());
        assert!(crate::backend::larp_mods_off(&s) && run_env("larp", &s).is_empty());
    }

    #[test]
    fn enginehooks_own_mods_are_listed_and_switched_through_its_list() {
        let root = scratch("ehdata");
        engines(&root);
        put(&root, "enginehook\\bin\\enginehook.exe", b"x");
        assert!(installed(&root, "enginehook"));
        let mods = crate::enginehook::mods_dir(&root);
        put(&root, "enginehook\\data\\mods\\My Pack (v2)\\data\\common\\x.xml", b"1234");
        put(&root, "enginehook\\data\\mods\\named\\inner\\mod.json", br#"{"schema":"openrage-mod/1","id":"Example Values","name":"Example Values"}"#);
        put(&root, "enginehook\\data\\mods\\old.disabled\\data\\a", b"1");
        put(&root, "enginehook\\data\\mods\\shy\\mod.json", br#"{"enabled":false}"#);
        put(&root, "enginehook\\data\\mods\\Pack.zip.disabled", b"not a zip");
        // Never mods: its own folder, VISE, a loose program, a loose file.
        put(&root, "enginehook\\data\\mods\\.enginehook\\held-off", b"");
        put(&root, "enginehook\\data\\mods\\VISE\\x.asi", b"x");
        put(&root, "enginehook\\data\\mods\\loose.asi", b"x");
        put(&root, "enginehook\\data\\mods\\readme.txt", b"x");
        assert_eq!((data_norm(" My Pack (v2) "), data_norm("Été"), data_norm("()"), data_stem("Cool_Pack.zip.disabled")), ("my-pack-v2".into(), "t".into(), "mod".into(), "Cool_Pack"));
        let state = |root: &Path| scan_with(root, None).into_iter().filter(|m| m.id.starts_with(DATA)).map(|m| (m.id, m.name, m.state)).collect::<Vec<_>>();
        let s = |a: &str, b: &str, c: &'static str| (a.to_string(), b.to_string(), c);
        assert_eq!(state(&root), [s("data:example-values", "Example Values", "on"), s("data:my-pack-v2", "My Pack (v2)", "on"), s("data:old", "old", "off"),
            s("data:pack", "Pack", "off"), s("data:shy", "shy", "off")]);
        // Unknown to the launcher: the achievements do not count while one is in use; none is with the engine's mods off.
        assert!(!achievements_with("enginehook", &loaded_with(&root, "enginehook", false, false, None)).0);
        assert!(loaded_with(&root, "enginehook", true, false, None).is_empty());
        // Its list wins over the name and the mod's own word; the lines already there stay, in their order.
        fs::write(mods.join(ORDER), br#"{"schema":"openrage-load-order/1","order":["gone","Old",{"id":"my-pack-v2","enabled":false}]}"#).unwrap();
        assert_eq!(state(&root)[1].2, "off");
        for (id, on) in [("data:old", true), ("data:shy", true), ("data:example-values", false), ("data:my-pack-v2", true)] {
            let r = set_with(&root, id, on, false, None).unwrap();
            assert!(r.failed.is_empty(), "{id}: {:?}", r.failed);
        }
        assert_eq!(state(&root).iter().map(|m| m.2).collect::<Vec<_>>(), ["off", "on", "on", "off", "on"]);
        let list: Value = serde_json::from_slice(&fs::read(mods.join(ORDER)).unwrap()).unwrap();
        assert_eq!(list, json!({"schema": "openrage-load-order/1", "order": ["gone", {"id": "old", "enabled": true}, {"id": "my-pack-v2", "enabled": true},
            {"id": "shy", "enabled": true}, {"id": "example-values", "enabled": false}]}));
        assert!(mods.join("old.disabled").is_dir());
        // A list that cannot be read is left as it is, and said.
        fs::write(mods.join(ORDER), b"{ not json").unwrap();
        let r = set_with(&root, "data:shy", true, false, None).unwrap();
        assert!(r.failed.len() == 1 && r.failed[0]["error"] == ORDER_UNREADABLE && fs::read(mods.join(ORDER)).unwrap() == b"{ not json");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn the_achievements_rule() {
        let on = |v: &[(&str, Kind)]| v.iter().map(|(i, k)| (i.to_string(), *k)).collect::<Vec<_>>();
        assert_eq!(achievements_with("larp", &[]), (true, "Aucun mod actif : les succès comptent.".into()));
        assert_eq!(verdict("larp", &on(&[("vicehook", Kind::Loader)])).code, "none");
        assert_eq!(verdict("larp", &on(&[("spotify-radio", Kind::Experience), ("vicehook", Kind::Loader)])).code, "experience");
        let v = verdict("vodka", &on(&[("kerosene", Kind::Menu), ("spotify-radio", Kind::Experience)]));
        assert!(!v.on && v.code == "menu" && v.by == ["kerosene"] && v.reason.contains("Kerosene"));
        let v = verdict("larp", &on(&[("file:trainer.asi", Kind::Unknown)]));
        assert!(!v.on && v.code == "unknown" && v.reason.contains("Mod inconnu (trainer.asi)"));
        // The two cases the owner chose before the rule, each behind its own constant.
        assert_eq!(verdict("bogdy", &on(&[("bogdymenu", Kind::Menu)])).on, BOGDY_MENU_KEEPS);
        assert_eq!(verdict("mandy", &on(&[("palmline", Kind::Menu)])).on, MANDY_PALMLINE_KEEPS);
        assert_eq!(verdict("mandy", &on(&[("palmline", Kind::Menu)])).code, if MANDY_PALMLINE_KEEPS { "own_menu" } else { "menu" });
        // Only there: Palmline elsewhere, BogdyMenu elsewhere are menus.
        assert!(!verdict("vodka", &on(&[("palmline", Kind::Menu)])).on && !verdict("larp", &on(&[("bogdymenu", Kind::Menu)])).on);
        assert!(!verdict("mandy", &on(&[("palmline", Kind::Menu), ("file:x.asi", Kind::Unknown)])).on);
        // The old list of names: known ones by the table.
        assert!(achievements_with("larp", &of_names(&[("ViceHook.dll".into(), true), ("vi_radio.asi".into(), true), ("Kerosene.asi".into(), false)])).0);
        assert!(!achievements_with("larp", &of_names(&[("b.asi".into(), true)])).0);
    }

    #[test]
    fn what_an_engine_loads_with_its_switch_and_its_proxies() {
        let root = scratch("loaded");
        put(&root, "vodka\\bin\\mods\\Kerosene.asi", b"x");
        put(&root, "vodka\\bin\\mods\\ViceHook.dll", b"x");
        put(&root, "vodka\\mods\\drivehud.dll", b"x");
        // The engine's switch off: ViceHook's proxy still brings Kerosene in (Vodka's log of 2026-12-21).
        assert!(!engine_verdict(&root, "vodka", false, false).on);
        assert!(loaded_with(&root, "vodka", true, false, None).iter().all(|(i, _)| i != "drivehud"));
        assert!(engine_verdict(&root, "vodka", true, false).on, "no proxy: nothing loaded");
        put(&root, "vodka\\bin\\xinput1_4.dll", &wide("ViceHook"));
        assert!(!engine_verdict(&root, "vodka", true, false).on && engine_verdict(&root, "vodka", true, true).on);
        // Mandy: a file of %LOCALAPPDATA%\leonida\mods counts, and is not ours to switch.
        let local = root.join("local-leonida");
        put(&local, "menu.asi", b"x");
        assert!(!verdict("mandy", &loaded_with(&root, "mandy", false, false, Some(&local))).on);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn the_record_round_trip_written_whole_and_used_by_the_list() {
        let root = scratch("record");
        engines(&root);
        assert_eq!(read(&root), Installed::default());
        let sha = "4c50211473a668181ea306d74473db579556193f0b48757c3fa7138b2694030c";
        let file = |p: &str| RecFile { path: p.into(), sha256: sha.into() };
        assert!(record(&root, "not-a-mod", None, "larp", vec![]).is_err() && record(&root, "vicehook", None, "larp", vec![]).is_err());
        assert!(record(&root, "spotify-radio", None, "larp", vec![file("vodka\\mods\\x.asi")]).is_err(), "another engine's folder");
        assert!(record(&root, "spotify-radio", None, "larp", vec![file("larp\\..\\x.asi")]).is_err());
        assert!(record(&root, "spotify-radio", None, "larp", vec![RecFile { path: "larp\\mods\\x.asi".into(), sha256: "zz".into() }]).is_err());
        // Recorded under another name: that file is that mod.
        record(&root, "spotify-radio", Some("v0.3.3"), "larp", vec![file("larp/mods/radio-perso.asi")]).unwrap();
        record(&root, "spotify-radio", None, "vodka", vec![file("vodka\\bin\\mods\\vi_radio.asi")]).unwrap();
        let all = read(&root);
        assert_eq!(all.mods["spotify-radio"].version.as_deref(), Some("v0.3.3"));
        assert_eq!(all.mods["spotify-radio"].engines["larp"], vec![file("larp\\mods\\radio-perso.asi")]);
        assert!(!record_file(&root).with_extension("json.tmp").exists());
        put(&root, "larp\\mods\\radio-perso.asi.off", b"x");
        let mods = scan_with(&root, None);
        let m = get(&mods, "spotify-radio");
        assert!(m.engines["larp"].files[0].recorded && m.version.as_deref() == Some("v0.3.3") && m.kind == "experience");
        // A broken record is read as empty, and the next write replaces it.
        fs::write(record_file(&root), b"{ half").unwrap();
        assert_eq!(read(&root), Installed::default());
        record(&root, "homestead", None, "bogdy", vec![file("bogdy\\bin\\mods\\homestead.dll")]).unwrap();
        // Two mods recorded in the same file: a conflict.
        record(&root, "vicky-love", None, "larp", vec![file("larp\\bin\\winmm.dll")]).unwrap();
        record(&root, "mandy-love", None, "larp", vec![file("larp\\bin\\winmm.dll")]).unwrap();
        let c = conflicts(&[], &read(&root));
        assert!(c.iter().any(|c| c.kind == "file" && c.ids == ["mandy-love", "vicky-love"]));
        forget(&root, "vicky-love", Some("larp")).unwrap();
        forget(&root, "mandy-love", None).unwrap();
        assert_eq!(read(&root).mods.keys().cloned().collect::<Vec<_>>(), ["homestead"]);
        let _ = fs::remove_dir_all(&root);
    }
}
